use super::*;
pub(super) fn announce(g: &mut Engine, c: &Context, out: &mut Output) {
    const TIPS: [&str; 3] = [
        "Use !guns to choose your next loadout.",
        "Use !rank to check your rating.",
        "Use !rtv to request a map vote.",
    ];
    if c.cmd("commands") {
        out.emit(
            "message",
            c.p,
            json!({"text":"!guns  !rank  !title  !rtv  !party  !silencer"}),
        );
        return;
    }
    if c.kind == "tick" && c.time >= g.level.next_tip {
        g.level.next_tip = c.time + 90.;
        out.all("message", json!({"text":TIPS[g.level.tip%3]}));
        g.level.tip += 1
    }
}
pub(super) fn community(g: &mut Engine, c: &Context, out: &mut Output) {
    if g.cfg.invite.is_empty() {
        return;
    }
    if c.cmd("discord") {
        out.emit("message", c.p, json!({"text":g.cfg.invite}));
    }
    if c.kind == "tick" && c.time >= g.level.next_promo {
        g.level.next_promo = c.time + 180.;
        out.all("message", json!({"text":g.cfg.invite}));
    }
}
pub(super) fn hud(g: &mut Engine, c: &Context, out: &mut Output) {
    match c.kind.as_str() {
        "player_hurt" if c.o.human() => out.emit(
            "damage_hud",
            c.o,
            json!({"damage":c.damage,"remaining_hp":c.p.hp}),
        ),
        "round_end" => out.all("round_hud", json!({"winner":c.winner})),
        "bomb_begindefuse" | "bomb_abortdefuse" | "bomb_defused" | "bomb_exploded"
        | "hostage_rescued" => out.all("objective_hud", json!({"event":c.kind})),
        "tick" if g.level.planted && g.level.fuse > c.time => {
            let seconds = (g.level.fuse - c.time).ceil() as i64;
            if seconds != g.level.last_countdown {
                g.level.last_countdown = seconds;
                out.all("c4_hud", json!({"seconds":seconds}));
            }
        }
        _ => {}
    }
}
pub(super) fn private_chat(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if c.kind == "owner_reply" {
        if p.human() && p.owner {
            let s = g.level.people.get_mut(&p.id).unwrap();
            if s.inbox_until > c.time && c.text.len() <= 4096 {
                s.inbox_until = 0.;
                out.emit("private_reply", p, json!({"message":c.text}));
            }
        }
        return;
    }
    if !c.cmd("private") && !c.cmd("codex") {
        return;
    }
    out.emit("consume_command", p, Value::Null);
    if !p.human() || !p.owner {
        return;
    }
    let s = g.level.people.get_mut(&p.id).unwrap();
    match c.text.trim() {
        "" | "status" => out.emit("private_status", p, json!({"pending":s.inbox_until>c.time})),
        "cancel" => {
            s.inbox_until = 0.;
            out.emit("cancel_owner_request", p, Value::Null);
        }
        msg if msg.len() <= 1024 => {
            s.inbox_until = c.time + 1800.;
            out.emit(
                "owner_inbox",
                p,
                json!({"message":msg,"expires":s.inbox_until}),
            );
        }
        _ => {}
    }
}
pub(super) fn party(g: &mut Engine, c: &Context, out: &mut Output) {
    if c.cmd("party") && c.p.human() {
        let s = g.level.people.get_mut(&c.actor).unwrap();
        if s.party_after <= c.time {
            s.party_after = c.time + 60.;
            out.emit(
                "party_request",
                c.p,
                json!({"map":g.level.name,"humans":c.humans()}),
            );
        }
    }
    if c.cmd("snapshot") && c.p.admin {
        out.emit("server_snapshot",c.p,json!({"humans":c.humans(),"players":c.players.len(),"map":g.level.name,"round":g.level.round}));
    }
}
pub(super) fn observer(g: &mut Engine, c: &Context, out: &mut Output) {
    if matches!(
        c.kind.as_str(),
        "round_start"
            | "round_end"
            | "player_spawn"
            | "player_death"
            | "bomb_planted"
            | "bomb_defused"
            | "bomb_exploded"
            | "player_team"
            | "disconnect"
    ) {
        out.all("observation",json!({"event":c.kind,"round":g.level.round,"players":c.players.len(),"subject":c.actor}));
    }
}
