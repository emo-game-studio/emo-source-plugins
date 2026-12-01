//! Authoritative match plugins. Feed events serially into one Engine per server.
mod bots;
mod community;
mod embedded;
mod gameplay;
mod model;
mod modes;
mod profiles;
mod registry;
use bots::*;
use community::*;
use gameplay::*;
use model::Personal;
pub use model::{Config, Event, Player, Position, Profile, Spawn};
use modes::*;
use profiles::*;
pub use registry::CATALOG;
use serde::Serialize;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::ops::Deref;

impl Player {
    fn human(&self) -> bool {
        self.id > 0 && !self.bot
    }
    fn active(&self) -> bool {
        matches!(self.team.as_str(), "CT" | "T")
    }
    fn opponents(&self, other: &Player) -> bool {
        self.active() && other.active() && self.team != other.team && !self.keeper && !other.keeper
    }
}
fn distance(a: Position, b: Position) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1]).hypot(a[2] - b[2])
}
fn weapon_name(s: &str) -> String {
    let lower = s.to_lowercase();
    lower.strip_prefix("weapon_").unwrap_or(&lower).to_owned()
}
fn sniper(s: &str) -> bool {
    matches!(s, "awp" | "scout" | "g3sg1" | "sg550")
}
#[derive(Serialize, Debug)]
pub struct Action {
    pub plugin: &'static str,
    pub kind: &'static str,
    #[serde(skip_serializing_if = "zero")]
    pub player: i64,
    #[serde(skip_serializing_if = "zero")]
    pub life: i64,
    #[serde(skip_serializing_if = "Value::is_null")]
    pub args: Value,
}
fn zero(v: &i64) -> bool {
    *v == 0
}
struct Output {
    module: &'static str,
    actions: Vec<Action>,
}
impl Output {
    fn emit(&mut self, kind: &'static str, p: &Player, args: Value) {
        self.actions.push(Action {
            plugin: self.module,
            kind,
            player: p.id,
            life: p.life,
            args,
        });
    }
    fn all(&mut self, kind: &'static str, args: Value) {
        self.emit(kind, &Player::default(), args)
    }
}
struct Context<'a> {
    e: &'a Event,
    p: &'a Player,
    o: &'a Player,
}
impl Deref for Context<'_> {
    type Target = Event;
    fn deref(&self) -> &Event {
        self.e
    }
}
impl Context<'_> {
    fn cmd(&self, name: &str) -> bool {
        self.kind == "command" && self.command == name && self.p.id > 0
    }
    fn humans(&self) -> usize {
        self.players
            .iter()
            .filter(|p| p.human() && p.active())
            .count()
    }
}
#[derive(Default)]
struct Level {
    name: String,
    start: f64,
    next_tip: f64,
    next_promo: f64,
    vote_after: f64,
    fuse: f64,
    tip: usize,
    round: i64,
    last_balance: i64,
    last_countdown: i64,
    ended: bool,
    planted: bool,
    vote_open: bool,
    finished: bool,
    bomb: Position,
    kills: HashMap<String, i64>,
    spawns: Vec<Spawn>,
    people: HashMap<i64, Personal>,
}
impl Level {
    fn awp(&self) -> bool {
        self.name.starts_with("awp")
    }
    fn blood(&self) -> bool {
        self.name.trim_end_matches(".bsp") == "cs_bloodstrike_source"
    }
}
pub struct Engine {
    cfg: Config,
    enabled: Vec<&'static registry::Module>,
    level: Level,
    seq: i64,
    now: f64,
    pub profiles: HashMap<String, Profile>,
    pub dirty: bool,
}
impl Engine {
    pub fn new(mut cfg: Config) -> Result<Self, String> {
        if !cfg.only.is_empty() && (!cfg.enabled.is_empty() || !cfg.disabled.is_empty()) {
            return Err("choose either Only or Enabled/Disabled".into());
        }
        if cfg.team_size == 0 {
            cfg.team_size = 9;
        }
        if !(1..=32).contains(&cfg.team_size) {
            return Err("team size must be 1..32".into());
        }
        for name in cfg.only.iter().chain(&cfg.enabled).chain(&cfg.disabled) {
            if !CATALOG.iter().any(|m| m.id == name) {
                return Err(format!("unknown plugin {name:?}"));
            }
        }
        let contains = |list: &[String], id: &str| list.iter().any(|s| s == id);
        let enabled = CATALOG
            .iter()
            .filter(|m| {
                if cfg.only.is_empty() {
                    (m.default || contains(&cfg.enabled, m.id)) && !contains(&cfg.disabled, m.id)
                } else {
                    contains(&cfg.only, m.id)
                }
            })
            .collect();
        Ok(Self {
            cfg,
            enabled,
            level: Level::default(),
            seq: 0,
            now: 0.,
            profiles: HashMap::new(),
            dirty: false,
        })
    }
    fn profile(&mut self, p: &Player) -> Option<&mut Profile> {
        if !p.human() || p.account.is_empty() {
            return None;
        }
        let entry = self.profiles.entry(p.account.clone());
        Some(entry.or_insert_with(|| {
            self.dirty = true;
            Profile {
                rating: 1000.,
                rd: 350.,
                ..Profile::default()
            }
        }))
    }
    pub fn handle(&mut self, e: &Event) -> Result<Vec<Action>, String> {
        if !e.time.is_finite()
            || e.seq <= self.seq
            || e.kind.is_empty()
            || e.time < 0.
            || (e.kind != "map_start" && e.time < self.now)
        {
            return Err("invalid sequence, time or event".into());
        }
        let map = e.kind == "map_start";
        let round = e.kind == "round_start";
        if self.seq == 0 && !map {
            return Err("first event must be map_start".into());
        }
        if map && e.map.is_empty() {
            return Err("missing map".into());
        }
        if !map && !round && e.round != 0 && e.round != self.level.round {
            return Err("stale round".into());
        }
        if round && e.round <= self.level.round {
            return Err("round did not advance".into());
        }
        let mut ids = HashSet::with_capacity(e.players.len());
        let empty = Player::default();
        let (mut actor, mut other) = (&empty, &empty);
        for p in &e.players {
            if p.id < 1 || p.life < 0 || !ids.insert(p.id) {
                return Err("invalid player identity".into());
            }
            if p.id == e.actor {
                actor = p
            }
            if p.id == e.other {
                other = p
            }
        }
        if e.actor != 0 && actor.id == 0 {
            return Err("actor missing from roster".into());
        }
        if e.other != 0 && other.id == 0 {
            return Err("other missing from roster".into());
        }
        if e.kind == "bomb_planted"
            && (!e.seconds.is_finite() || e.seconds <= 0. || e.seconds > 600.)
        {
            return Err("invalid fuse".into());
        }
        if !map
            && e.players.iter().any(|p| {
                self.level
                    .people
                    .get(&p.id)
                    .is_some_and(|s| p.life < s.life)
            })
        {
            return Err("stale life".into());
        }
        if map {
            if self.enabled.iter().any(|m| m.id == "emo-connections") {
                for s in self.level.people.values() {
                    if let Some(v) = self.profiles.get_mut(&s.account) {
                        v.played += (self.now - s.connected).max(0.);
                        self.dirty = true;
                    }
                }
            }
            self.level = Level {
                name: e
                    .map
                    .trim_end_matches('/')
                    .rsplit('/')
                    .next()
                    .unwrap_or("")
                    .to_lowercase(),
                start: e.time,
                next_tip: e.time + 45.,
                next_promo: e.time + 70.,
                vote_after: e.time + 30.,
                last_balance: -3,
                spawns: e.spawns.clone(),
                ..Level::default()
            };
        }
        let g = &mut self.level;
        if round
            || matches!(
                e.kind.as_str(),
                "round_end" | "bomb_defused" | "bomb_exploded"
            )
        {
            g.ended = !round;
            g.planted = false;
            g.fuse = 0.;
            if round {
                g.round = e.round
            }
            for s in g.people.values_mut() {
                s.due = 0.;
            }
        }
        if e.kind == "bomb_planted" && !g.ended && !g.planted {
            g.planted = true;
            g.bomb = e.position;
            g.last_countdown = -1;
            g.fuse = e.time + e.seconds;
        }
        self.seq = e.seq;
        self.now = e.time;
        for p in &e.players {
            let s = g.people.entry(p.id).or_insert_with(|| Personal {
                account: p.account.clone(),
                connected: e.time,
                activity: e.time,
                camp_since: e.time,
                origin: p.position,
                ..Personal::default()
            });
            if s.life != p.life || (e.kind == "player_spawn" && e.actor == p.id) {
                s.life = p.life;
                s.activity = e.time;
                s.hurt = e.time;
                s.healed = e.time;
                s.origin = p.position;
                s.camp_since = e.time;
                s.camped = false;
                s.last_seen = 0;
                s.warned = false;
                s.acted = false;
                s.due = 0.;
                s.fast = 0;
                s.hops = 0;
                s.offscreen = 0;
                s.invalid = 0;
                s.snaps = 0;
            }
        }
        if let Some(s) = g.people.get_mut(&e.actor) {
            if matches!(e.kind.as_str(), "input" | "player_team" | "player_hurt") {
                s.activity = e.time;
                s.warned = false;
                s.acted = false;
            }
            if e.kind == "player_hurt" {
                s.hurt = e.time;
            }
        }
        let c = Context {
            e,
            p: actor,
            o: other,
        };
        let mut out = Output {
            module: "",
            actions: vec![],
        };
        for i in 0..self.enabled.len() {
            let m = self.enabled[i];
            out.module = m.id;
            (m.run)(self, &c, &mut out);
        }
        self.level
            .people
            .retain(|id, _| ids.contains(id) && !(e.kind == "disconnect" && *id == e.actor));
        if self.cfg.session_profiles && e.kind == "disconnect" && !actor.account.is_empty() {
            self.profiles.remove(&actor.account);
            self.dirty = true;
        }
        Ok(out.actions)
    }
}
