use super::*;
pub(super) fn awp(g: &mut Engine, c: &Context, out: &mut Output) {
    if !g.level.awp() || g.level.ended {
        return;
    }
    let p = c.p;
    match c.kind.as_str() {
        "round_start" => out.all(
            "round_rules",
            json!({
                "mode": "sniper", "respawns": false, "equipment_menu": false
            }),
        ),
        "player_spawn" if p.active() && p.alive => {
            let primary = if sniper(&p.weapon) {
                p.weapon.as_str()
            } else {
                "awp"
            };
            out.emit(
                "sniper_loadout",
                p,
                json!({
                    "primary": primary, "knife": true, "nightvision": true
                }),
            );
        }
        "buy" if !sniper(&c.weapon) && c.weapon != "knife" => {
            out.emit("deny_purchase", p, Value::Null)
        }
        "command" if c.cmd("takeover") && p.human() && !p.alive && p.active() => {
            let target = c.o;
            if target.bot && !target.keeper && target.alive && p.team == target.team {
                out.emit(
                    "takeover",
                    p,
                    json!({
                        "bot": target.id, "bot_life": target.life, "round": g.level.round,
                        "transfer": "position,health,armor,inventory,ammo"
                    }),
                );
            }
        }
        _ => {}
    }
}
pub(super) fn blood(g: &mut Engine, c: &Context, out: &mut Output) {
    let l = &mut g.level;
    if !l.blood() || l.finished {
        return;
    }
    if c.kind == "map_start" {
        out.all(
            "round_rules",
            json!({"mode":"team_deathmatch","objectives":false}),
        );
        return;
    }
    if c.kind == "player_death" && c.p.opponents(c.o) {
        *l.kills.entry(c.o.team.clone()).or_default() += 1
    }
    if !matches!(c.kind.as_str(), "player_death" | "tick") {
        return;
    }
    let t = *l.kills.get("T").unwrap_or(&0);
    let ct = *l.kills.get("CT").unwrap_or(&0);
    if t.max(ct) >= 150 && !l.vote_open {
        l.vote_open = true;
        out.all("start_map_vote", Value::Null);
    }
    if t.max(ct) >= 300 || c.time - l.start >= 600. {
        l.finished = true;
        out.all(
            "end_match",
            json!({"winner":if t>ct{"T"}else if ct>t{"CT"}else{"draw"},"T":t,"CT":ct}),
        );
    }
}
pub(super) fn rtv(g: &mut Engine, c: &Context, out: &mut Output) {
    let l = &mut g.level;
    if c.kind == "vote_failed" {
        l.vote_open = false;
        l.vote_after = c.time + 240.;
        for s in l.people.values_mut() {
            s.voted = false
        }
        return;
    }
    if (!matches!(
        c.kind.as_str(),
        "player_team" | "roster_changed" | "disconnect"
    ) && !c.cmd("rtv"))
        || l.vote_open
        || c.time < l.vote_after
    {
        return;
    }
    if c.cmd("rtv") && c.p.human() && c.p.active() {
        l.people.get_mut(&c.actor).unwrap().voted = true
    }
    let (mut votes, mut eligible) = (0, 0);
    for p in &c.players {
        if c.kind == "disconnect" && p.id == c.actor {
            continue;
        }
        let s = l.people.get_mut(&p.id).unwrap();
        if !p.human() || !p.active() {
            s.voted = false;
            continue;
        }
        eligible += 1;
        votes += i64::from(s.voted);
    }
    let needed = (3 * eligible + 4) / 5;
    if eligible > 0 && votes >= needed {
        l.vote_open = true;
        out.all("start_map_vote", json!({"votes":votes,"needed":needed}));
    }
}
pub(super) fn camp(g: &mut Engine, c: &Context, out: &mut Output) {
    if c.kind != "tick" || g.level.awp() || g.level.ended {
        return;
    }
    for p in &c.players {
        let s = g.level.people.get_mut(&p.id).unwrap();
        if !p.alive
            || !p.active()
            || p.keeper
            || !sniper(&p.weapon)
            || distance(p.position, s.origin) > 300.
        {
            if s.camped {
                out.emit("beacon", p, json!({"on":false}));
            }
            s.camped = false;
            s.origin = p.position;
            s.camp_since = c.time;
        } else if !s.camped && c.time - s.camp_since >= 15. {
            s.camped = true;
            out.emit("beacon", p, json!({"on":true}));
        }
    }
}
pub(super) fn afk(g: &mut Engine, c: &Context, out: &mut Output) {
    if c.kind != "tick" {
        return;
    }
    let humans = c.players.iter().filter(|p| p.human()).count();
    for p in &c.players {
        if !p.human() || p.admin {
            continue;
        }
        let s = g.level.people.get_mut(&p.id).unwrap();
        if s.acted {
            continue;
        }
        let (limit, lead, kind) = if p.active() {
            (60., 10., "move_spectator")
        } else {
            if c.capacity <= 0 || (humans as f64) / (c.capacity as f64) < 0.95 {
                continue;
            }
            (90., 15., "kick_idle")
        };
        let idle = c.time - s.activity;
        if idle >= limit {
            s.acted = true;
            out.emit(kind, p, Value::Null);
        } else if idle >= limit - lead && !s.warned {
            s.warned = true;
            out.emit(
                "idle_warning",
                p,
                json!({"seconds":(limit-idle).ceil() as i64}),
            );
        }
    }
}
pub(super) fn fairplay(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if c.kind != "movement_sample" || !p.human() || p.admin || !p.alive {
        return;
    }
    let s = g.level.people.get_mut(&p.id).unwrap();
    let mut reason = None;
    s.fast = if c.speed > 480. { s.fast + 1 } else { 0 };
    if s.fast == 12 {
        reason = Some("repeated_speed")
    }
    s.invalid = if c.text == "invalid_angles" {
        s.invalid + 1
    } else {
        0
    };
    if s.invalid == 1 {
        reason = Some("invalid_angles")
    }
    if c.text == "jump_landing" {
        s.hops += 1;
        if s.hops == 18 {
            reason = Some("repeated_perfect_landings")
        }
    } else if c.text == "missed_jump" {
        s.hops = 0
    }
    if c.text == "hit" && c.yaw_delta.abs() > 38. {
        s.snaps += 1;
        if s.snaps == 4 {
            reason = Some("repeated_aim_snap")
        }
    }
    if c.text == "offscreen_hit" && !c.visible {
        s.offscreen += 1;
        if s.offscreen == 3 {
            reason = Some("repeated_offscreen_hits")
        }
    }
    if c.text == "cvar_mismatch" {
        reason = Some("client_setting_mismatch")
    }
    if let Some(reason) = reason {
        out.emit("review", p, json!({"reason":reason}));
    }
}
