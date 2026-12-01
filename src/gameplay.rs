use super::*;
pub(super) fn deathmatch(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    let l = &mut g.level;
    if l.awp() || l.ended {
        return;
    }
    match c.kind.as_str() {
        "player_death" if p.active() && !p.keeper && !p.alive => {
            l.people.get_mut(&p.id).unwrap().due = c.time + 6.
        }
        "player_spawn" if p.active() && p.alive && !p.keeper => out.emit(
            "spawn_gear",
            p,
            json!({"defuser":p.team=="CT","grenades":["hegrenade","smokegrenade"]}),
        ),
        "pickup" if c.weapon == "flashbang" => out.emit("deny_pickup", p, Value::Null),
        "hostage_hurt" => out.all("cancel_damage", json!({"entity":c.entity})),
        "before_collision"
            if matches!(c.entity.as_str(), "teammate_projectile" | "hostage_player") =>
        {
            out.emit("ignore_collision", p, Value::Null)
        }
        "knife_deploy" if g.cfg.instant_knife && p.alive => out.emit("ready_knife", p, Value::Null),
        "entity_dropped" if matches!(c.entity.as_str(), "item_defuser" | "ragdoll") => {
            out.all("remove_event_entity", Value::Null)
        }
        "smoke_detonated" => out.emit(
            "team_smoke",
            p,
            json!({"team":p.team,"position":c.position}),
        ),
        "bomb_pickup" if p.bot && p.team == "T" => {
            let nearest = c
                .players
                .iter()
                .filter(|o| o.human() && o.alive && o.team == "T")
                .min_by(|a, b| {
                    distance(p.position, a.position).total_cmp(&distance(p.position, b.position))
                });
            if let Some(o) = nearest {
                out.emit(
                    "transfer_c4",
                    p,
                    json!({"recipient":o.id,"recipient_life":o.life}),
                )
            }
        }
        "tick" => {
            for o in &c.players {
                let s = l.people.get_mut(&o.id).unwrap();
                if o.keeper || !o.active() {
                    s.due = 0.;
                    continue;
                }
                if !o.alive && s.due > 0. && c.time >= s.due {
                    s.due = 0.;
                    out.emit("respawn", o, json!({"round":l.round}));
                }
                if o.alive
                    && o.hp > 0
                    && o.hp < 80
                    && c.time - s.hurt >= 8.
                    && c.time - s.healed >= 0.5
                {
                    s.healed = c.time;
                    out.emit("heal", o, json!({"amount":1,"cap":80}));
                }
            }
        }
        _ => {}
    }
}
pub(super) fn basics(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if g.level.awp() || g.level.ended {
        return;
    }
    if c.cmd("respawn") && p.human() && p.active() && !p.alive {
        g.level.people.get_mut(&p.id).unwrap().due = 0.;
        out.emit("respawn", p, json!({"round":g.level.round}));
    }
    if c.kind == "reload" && p.human() && p.alive {
        out.emit("refill_reserve", p, json!({"weapon":p.weapon}));
    }
}
const LOADOUTS: [&str; 6] = ["ak47", "m4a1", "aug", "galil", "mp5navy", "famas"];
pub(super) fn equipment(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if g.cfg.no_economy {
        match c.kind.as_str() {
            "map_start" => out.all(
                "economy_rules",
                json!({"purchases":false, "awards":false, "cash":0}),
            ),
            "buy" => {
                out.emit("deny_purchase", p, json!({"reason":"loadout_only"}));
                return;
            }
            "before_cash_award" => {
                out.emit("deny_cash_award", p, Value::Null);
                return;
            }
            _ => {}
        }
    }
    if g.level.awp() {
        return;
    }
    if c.cmd("guns") && p.human() {
        if c.text.is_empty() {
            out.emit("loadout_menu", p, json!({"choices":LOADOUTS}));
            return;
        }
        let choice = weapon_name(&c.text);
        if !LOADOUTS.contains(&choice.as_str()) {
            return;
        }
        if let Some(v) = g.profile(p) {
            v.loadout = choice.clone();
            g.dirty = true
        }
        out.emit("loadout_selected", p, json!({"primary":choice}));
        return;
    }
    if c.kind == "player_spawn" && p.active() && p.alive && !p.keeper {
        let spawn_suppressed = g.cfg.spawn_suppressed;
        let choice = g
            .profile(p)
            .map(|v| v.loadout.as_str())
            .filter(|s| LOADOUTS.contains(s))
            .unwrap_or(if p.team == "T" { "ak47" } else { "m4a1" });
        let mut gear = json!({"primary":choice, "secondary":"usp", "armor":100});
        if spawn_suppressed {
            gear["suppressed_weapons"] = if choice == "m4a1" {
                json!(["m4a1", "usp"])
            } else {
                json!(["usp"])
            };
        }
        out.emit("equip", p, gear);
    }
}
pub(super) fn spawns(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if g.level.awp() {
        return;
    }
    let list = &mut g.level.spawns;
    if c.cmd("spawn_add") && p.admin && p.active() {
        list.push(Spawn {
            team: p.team.clone(),
            position: p.position,
        });
        return;
    }
    if c.cmd("spawn_clear") && p.admin {
        list.clear();
        return;
    }
    if c.kind != "choose_spawn" || !p.active() || p.keeper {
        return;
    }
    let mut best = -1.;
    let mut chosen = None;
    for i in 0..list.len() {
        let s = &list[(i + c.seq as usize % list.len()) % list.len()];
        if !s.team.is_empty() && s.team != p.team {
            continue;
        }
        let nearest = c
            .players
            .iter()
            .filter(|o| o.alive && o.active() && !o.keeper && o.id != c.actor)
            .map(|o| distance(s.position, o.position))
            .fold(f64::INFINITY, f64::min);
        if nearest > best {
            best = nearest;
            chosen = Some(s.position)
        }
    }
    if let Some(pos) = chosen {
        out.emit("select_spawn", p, json!({"position":pos}));
    }
}
pub(super) fn shield(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if g.level.awp() || g.level.ended {
        return;
    }
    if c.kind == "player_spawn" && p.alive && p.active() && !p.keeper {
        out.emit("protect", p, json!({"seconds":2,"life":p.life}));
    }
    if c.kind == "before_damage" && p.protected {
        out.emit("cancel_damage", p, Value::Null);
    }
}
pub(super) fn silencer(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    let Some(v) = g.profile(p) else { return };
    let toggle = c.cmd("silencer");
    if toggle {
        v.silencer_off = !v.silencer_off;
    }
    let on = !v.silencer_off;
    if toggle {
        g.dirty = true
    }
    if (toggle || matches!(c.kind.as_str(), "weapon_equip" | "player_spawn")) && p.alive {
        let w = weapon_name(&p.weapon);
        if matches!(w.as_str(), "m4a1" | "usp") {
            out.emit("set_suppressor", p, json!({"weapon":w,"on":on}));
        }
    }
}
