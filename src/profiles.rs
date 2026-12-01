use super::*;
fn update(v: &mut Profile, opp: f64, opp_rd: f64, score: f64, weight: f64) {
    let scale = 173.7178;
    let phi = v.rd / scale;
    let g = (1. + 3. * (opp_rd / scale).powi(2) / std::f64::consts::PI.powi(2))
        .sqrt()
        .recip();
    let expected = (1. + (-g * (v.rating - opp) / scale).exp()).recip();
    let variance = ((phi * phi + 0.0036).recip() + g * g * expected * (1. - expected)).recip();
    v.rating = (v.rating + scale * variance * g * (score - expected) * weight).clamp(400., 2500.);
    v.rd = (variance.sqrt() * scale).clamp(50., 350.);
}
fn bot_rating(v: &mut Profile, score: f64, day: &str) {
    if v.bot_day != day {
        v.bot_day = day.to_owned();
        v.bot_delta = 0.;
    }
    if v.bot_delta.abs() >= 15. {
        return;
    }
    let old = v.rating;
    update(v, 800., 120., score, 0.18);
    let next = (v.bot_delta + v.rating - old).clamp(-15., 15.);
    v.rating = old + next - v.bot_delta;
    v.bot_delta = next;
}
pub(super) fn ratings(g: &mut Engine, c: &Context, out: &mut Output) {
    if c.kind == "round_end" {
        for p in &c.players {
            if g.level.people[&p.id].rated {
                if let Some(v) = g.profile(p) {
                    v.rated_rounds += 1;
                    g.dirty = true
                }
                g.level.people.get_mut(&p.id).unwrap().rated = false;
            }
        }
        return;
    }
    if c.cmd("rank") {
        if let Some(v) = g.profile(c.p) {
            out.emit("rating",c.p,json!({"rating":v.rating.round(),"deviation":v.rd.round(),"placement_remaining":(15-v.rated_rounds).max(0)}));
        }
        return;
    }
    if c.kind != "player_death" || !c.p.opponents(c.o) {
        return;
    }
    let a = g.profile(c.o).map(|v| (v.rating, v.rd));
    let b = g.profile(c.p).map(|v| (v.rating, v.rd));
    match (a, b) {
        (Some((ar, ad)), Some((br, bd))) => {
            update(g.profiles.get_mut(&c.o.account).unwrap(), br, bd, 1., 1.);
            update(g.profiles.get_mut(&c.p.account).unwrap(), ar, ad, 0., 1.);
        }
        (Some(_), None) if c.p.bot => {
            bot_rating(g.profiles.get_mut(&c.o.account).unwrap(), 1., &day(c))
        }
        (None, Some(_)) if c.o.bot => {
            bot_rating(g.profiles.get_mut(&c.p.account).unwrap(), 0., &day(c))
        }
        _ => return,
    }
    if a.is_some() {
        g.level.people.get_mut(&c.other).unwrap().rated = true;
    }
    if b.is_some() {
        g.level.people.get_mut(&c.actor).unwrap().rated = true;
    }
    g.dirty = true
}
fn day(c: &Context) -> String {
    if c.day.is_empty() {
        time::OffsetDateTime::now_utc().date().to_string()
    } else {
        c.day.clone()
    }
}
fn unlocked(v: &Profile) -> Vec<String> {
    let mut list = vec!["none".to_owned()];
    if v.defuses >= 25 {
        list.push("defuser".into())
    }
    if v.rescues >= 25 {
        list.push("rescuer".into())
    }
    for (weapon, count) in &v.weapons {
        for (n, label) in [(100, "specialist"), (400, "expert"), (1200, "master")] {
            if *count >= n {
                list.push(format!("{weapon}-{label}"));
            }
        }
    }
    list
}
pub(super) fn titles(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if c.cmd("title") || c.cmd("titles") {
        if let Some(v) = g.profile(p) {
            let choices = unlocked(v);
            if !c.text.is_empty() && choices.contains(&c.text) {
                v.title = c.text.clone();
                g.dirty = true;
                out.emit("set_title", p, json!({"title":c.text}));
            } else {
                out.emit("title_menu", p, json!({"choices":choices}));
            }
        }
        return;
    }
    if c.kind == "player_spawn" {
        if let Some(v) = g.profile(p).filter(|v| !v.title.is_empty()) {
            out.emit("set_title", p, json!({"title":v.title}));
        }
        return;
    }
    if c.humans() < 2 {
        return;
    }
    match c.kind.as_str() {
        "player_death" if p.opponents(c.o) => {
            if let Some(v) = g.profile(c.o) {
                v.kills += 1;
                *v.weapons.entry(weapon_name(&c.weapon)).or_default() += 1;
                g.dirty = true;
            }
        }
        "bomb_defused" => {
            if let Some(v) = g.profile(p) {
                v.defuses += 1;
                g.dirty = true;
            }
        }
        "hostage_rescued" => {
            if let Some(v) = g.profile(p) {
                v.rescues += 1;
                g.dirty = true;
            }
        }
        _ => {}
    }
}
pub(super) fn connections(g: &mut Engine, c: &Context, out: &mut Output) {
    let p = c.p;
    if !p.human() {
        return;
    }
    match c.kind.as_str() {
        "connect" => {
            out.emit("joined", p, json!({"name":p.name}));
            g.profile(p);
        }
        "disconnect" => {
            let played = (c.time - g.level.people[&p.id].connected).max(0.);
            if let Some(v) = g.profile(p) {
                v.played += played;
                g.dirty = true
            }
            out.emit("left", p, json!({"name":p.name}));
        }
        _ => {}
    }
}
