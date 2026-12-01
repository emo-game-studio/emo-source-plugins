use super::*;
pub(super) fn objectives(g: &mut Engine, c: &Context, out: &mut Output) {
    let l = &g.level;
    if l.ended
        || !l.planted
        || !matches!(
            c.kind.as_str(),
            "player_spawn" | "player_death" | "bomb_planted"
        )
    {
        return;
    }
    let ct = || {
        c.players
            .iter()
            .filter(|p| p.bot && !p.keeper && p.alive && p.team == "CT")
    };
    let lead = ct()
        .find(|p| p.defusing || matches!(p.task.as_str(), "approach_c4" | "at_c4"))
        .or_else(|| {
            ct().min_by(|a, b| {
                distance(a.position, l.bomb)
                    .total_cmp(&distance(b.position, l.bomb))
                    .then(a.id.cmp(&b.id))
            })
        })
        .map(|p| p.id);
    for p in &c.players {
        if !p.bot || !p.active() || p.keeper || !p.alive || p.defusing {
            continue;
        }
        let task = if Some(p.id) == lead {
            if p.task == "at_c4" {
                continue;
            }
            "approach_c4"
        } else if p.team == "CT" {
            "cover_defuser"
        } else {
            "guard_c4"
        };
        if p.task != task {
            out.emit(
                "bot_task",
                p,
                json!({"task":task,"round":l.round,"objective":l.bomb}),
            );
        }
    }
}
pub(super) fn bots(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if c.kind == "bot_sight" && p.bot && p.alive && !p.keeper {
        let s = g.level.people.get_mut(&p.id).unwrap();
        if c.visible && p.opponents(c.o) && c.o.alive {
            if s.last_seen != c.other || c.time - s.seen_at > 1.5 {
                s.acquired = c.time
            }
            s.last_seen = c.other;
            s.seen_at = c.time;
            s.seen_position = c.o.position;
            if c.time - s.acquired >= 0.28 {
                out.emit("focus", p, json!({"target":c.other,"visible":true}));
            }
        } else if s.last_seen != 0 {
            if c.time - s.seen_at <= 1.5 {
                out.emit(
                    "look_at",
                    p,
                    json!({"position":s.seen_position,"retain_route":true}),
                );
            } else {
                s.last_seen = 0;
                out.emit("release_focus", p, Value::Null);
            }
        }
        return;
    }
    if c.kind != "player_spawn" || !p.bot || p.keeper || !p.active() {
        return;
    }
    let i = c
        .players
        .iter()
        .filter(|o| o.bot && !o.keeper && o.team == p.team && o.id < p.id)
        .count();
    let role = i % 3;
    let level = [0, 1, 1, 2][i % 4];
    let scale = [1.15, 1., 0.85][level];
    let style = ["assault", "balanced", "precision"][role];
    let reaction = 0.28 * [0.85, 1.0, 1.15][role] * scale;
    let spread = [1.15, 1.0, 0.85][role] * scale;
    out.emit(
        "bot_profile",
        p,
        json!({
            "style": style, "skill": level, "reaction_seconds": reaction,
            "spread_scale": spread, "damage_scale": 0.25, "forbid_snipers": !g.level.awp()
        }),
    );
}
pub(super) fn keepers(g: &mut Engine, c: &Context, out: &mut Output) {
    if !matches!(c.kind.as_str(), "round_start" | "roster_changed") {
        return;
    }
    let desired = usize::from(!g.level.awp() && !g.level.blood());
    for team in ["T", "CT"] {
        if c.players
            .iter()
            .filter(|p| p.team == team && p.keeper)
            .count()
            != desired
        {
            out.all(
                "set_keeper_count",
                json!({"team":team,"count":desired,"hidden":true,"invulnerable":true}),
            );
        }
    }
}
pub(super) fn teams(g: &mut Engine, c: &Context, out: &mut Output) {
    if !matches!(c.kind.as_str(), "round_start" | "roster_changed") {
        return;
    }
    if c.kind == "round_start" && c.round > 0 && c.round % 5 == 0 {
        out.all("swap_sides", json!({"round":c.round}));
    } else if c.kind == "round_start" && c.round - g.level.last_balance >= 3 {
        let ct: Vec<_> = c
            .players
            .iter()
            .filter(|p| p.human() && p.team == "CT")
            .collect();
        let ts: Vec<_> = c
            .players
            .iter()
            .filter(|p| p.human() && p.team == "T")
            .collect();
        let (from, to, team) = if ts.len() > ct.len() {
            (&ts, &ct, "CT")
        } else {
            (&ct, &ts, "T")
        };
        if from.len() > to.len() + 1 {
            let rating = |p: &Player| g.profiles.get(&p.account).map_or(1000., |v| v.rating);
            let a: f64 = from.iter().map(|p| rating(p)).sum();
            let b: f64 = to.iter().map(|p| rating(p)).sum();
            let gap = |p: &Player| {
                ((a - rating(p)) / (from.len() - 1) as f64
                    - (b + rating(p)) / (to.len() + 1) as f64)
                    .abs()
            };
            let chosen = from
                .iter()
                .min_by(|p, q| gap(p).total_cmp(&gap(q)))
                .unwrap();
            out.emit("move_team", chosen, json!({"team":team}));
            g.level.last_balance = c.round;
        }
    }
    for team in ["T", "CT"] {
        let mut humans = 0;
        let mut bots = 0;
        for p in &c.players {
            if p.team == team && !p.keeper {
                if p.bot { bots += 1 } else { humans += 1 }
            }
        }
        let count = (g.cfg.team_size - humans).max(0);
        if bots != count {
            out.all("set_combat_bot_count", json!({"team":team,"count":count}));
        }
    }
}
pub(super) fn nav_guard(_: &mut Engine, c: &Context, out: &mut Output) {
    if c.kind == "nav_step"
        && c.p.bot
        && !c.p.keeper
        && c.p.alive
        && (c.position.iter().any(|v| !v.is_finite())
            || matches!(
                c.text.as_str(),
                "invalid_target" | "blocked" | "invalid_area"
            ))
    {
        out.emit("replan", c.p, json!({"retain_task":true}));
    }
}
