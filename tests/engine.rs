use emo_source::{Config, Engine, Event, Player};
use serde_json::json;

fn event(value: serde_json::Value) -> Event {
    serde_json::from_value(value).unwrap()
}

#[test]
fn invalid_events_do_not_advance_the_sequence_or_mutate_the_round() {
    let mut engine = Engine::new(Config::default()).unwrap();
    let p = json!({"ID": 2, "Life": 4, "Bot": true, "Alive": true, "Team": "CT"});
    engine
        .handle(&event(json!({"Kind":"map_start","Map":"de_dust2","Seq":1})))
        .unwrap();
    engine
        .handle(&event(
            json!({"Kind":"round_start","Round":1,"Seq":2,"Players":[p]}),
        ))
        .unwrap();
    for (bad, message) in [
        (
            json!({"Seq":2,"Kind":"tick"}),
            "invalid sequence, time or event",
        ),
        (json!({"Seq":3,"Kind":"tick","Round":2}), "stale round"),
        (
            json!({"Seq":3,"Kind":"tick","Actor":1}),
            "actor missing from roster",
        ),
        (
            json!({"Seq":3,"Kind":"tick","Players":[p,p]}),
            "invalid player identity",
        ),
        (
            json!({"Seq":3,"Kind":"tick","Players":[{"ID":2,"Life":3}]}),
            "stale life",
        ),
        (
            json!({"Seq":3,"Kind":"bomb_planted","Seconds":0}),
            "invalid fuse",
        ),
    ] {
        assert_eq!(engine.handle(&event(bad)).unwrap_err(), message);
    }
    engine
        .handle(&event(
            json!({"Seq":3,"Kind":"tick","Round":1,"Players":[p]}),
        ))
        .unwrap();
}

#[test]
fn optional_modules_and_configuration_conflicts() {
    for cfg in [
        json!({"Only":["unknown"]}),
        json!({"TeamSize":40}),
        json!({"Only":["emo-hud"],"Disabled":["emo-afk"]}),
    ] {
        assert!(Engine::new(serde_json::from_value(cfg).unwrap()).is_err());
    }
    let mut engine = Engine::new(Config::default()).unwrap();
    engine
        .handle(&event(json!({"Seq":1,"Kind":"map_start","Map":"de_dust2"})))
        .unwrap();
    let mut nav = event(
        json!({"Seq":2,"Kind":"nav_step","Actor":1,"Players":[{"ID":1,"Bot":true,"Alive":true}]}),
    );
    nav.position[0] = f64::NAN;
    assert!(
        !engine
            .handle(&nav)
            .unwrap()
            .iter()
            .any(|a| a.kind == "replan")
    );
    let mut engine = Engine::new(Config {
        only: vec!["emo-nav-guard".into()],
        ..Config::default()
    })
    .unwrap();
    engine
        .handle(&event(json!({"Seq":1,"Kind":"map_start","Map":"de_dust2"})))
        .unwrap();
    assert_eq!(engine.handle(&nav).unwrap()[0].kind, "replan");
}

#[test]
fn bot_rating_budget_resets_on_a_new_day() {
    let mut engine = Engine::new(Config {
        only: vec!["emo-ratings".into()],
        ..Config::default()
    })
    .unwrap();
    engine
        .handle(&event(json!({"Seq":1,"Kind":"map_start","Map":"de_dust2"})))
        .unwrap();
    let mut kill = Event {
        kind: "player_death".into(),
        day: "day1".into(),
        actor: 2,
        other: 1,
        players: vec![
            Player {
                id: 1,
                team: "CT".into(),
                account: "fixture".into(),
                ..Player::default()
            },
            Player {
                id: 2,
                team: "T".into(),
                bot: true,
                ..Player::default()
            },
        ],
        ..Event::default()
    };
    for seq in 2..202 {
        kill.seq = seq;
        engine.handle(&kill).unwrap();
    }
    assert_eq!(engine.profiles["fixture"].rating, 1015.);
    kill.day = "day2".into();
    kill.seq += 1;
    engine.handle(&kill).unwrap();
    assert!(engine.profiles["fixture"].rating > 1015.);
}

#[test]
fn loadout_only_rules_and_spawn_attachments_are_opt_in() {
    for enabled in [false, true] {
        let mut g = Engine::new(Config {
            only: vec!["emo-loadouts".into()],
            no_economy: enabled,
            spawn_suppressed: enabled,
            ..Config::default()
        })
        .unwrap();
        let map = g
            .handle(&event(json!({"Seq":1,"Kind":"map_start","Map":"de_dust2"})))
            .unwrap();
        assert_eq!(
            map.iter().any(|a| a.kind == "economy_rules"
                && a.args["cash"] == 0
                && a.args["awards"] == false
                && a.args["purchases"] == false),
            enabled
        );
        let roster = json!([{"ID":1,"Life":2,"Alive":true,"Team":"CT","Account":"test"}]);
        for (seq, kind, denial) in [
            (2, "buy", "deny_purchase"),
            (3, "before_cash_award", "deny_cash_award"),
        ] {
            let actions = g
                .handle(&event(
                    json!({"Seq":seq,"Kind":kind,"Actor":1,"Players":roster}),
                ))
                .unwrap();
            assert_eq!(actions.iter().any(|a| a.kind == denial), enabled);
        }
        let spawn = event(json!({"Seq":4,"Kind":"player_spawn","Actor":1,"Players":roster}));
        let actions = g.handle(&spawn).unwrap();
        assert_eq!(actions.len(), 1);
        assert_eq!(actions[0].kind, "equip");
        assert_eq!(
            actions[0].args.get("suppressed_weapons"),
            enabled.then_some(json!(["m4a1", "usp"])).as_ref()
        );
        g.handle(&event(json!({"Seq":5,"Kind":"command","Actor":1,"Command":"guns","Text":"aug","Players":roster}))).unwrap();
        let actions = g.handle(&Event { seq: 6, ..spawn }).unwrap();
        assert_eq!(actions[0].args["primary"], "aug");
        assert_eq!(
            actions[0].args.get("suppressed_weapons"),
            enabled.then_some(json!(["usp"])).as_ref()
        );
    }
}
