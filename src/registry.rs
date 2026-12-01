use super::*;
#[derive(Serialize)]
pub struct Module {
    #[serde(rename = "ID")]
    pub id: &'static str,
    #[serde(rename = "Legacy")]
    pub legacy: &'static str,
    #[serde(rename = "Default")]
    pub default: bool,
    #[serde(skip)]
    pub(crate) run: Handler,
}
type Handler = fn(&mut Engine, &Context, &mut Output);
pub static CATALOG: &[Module] = &[
    Module {
        id: "emo-afk",
        legacy: "dm-mix-afk",
        default: true,
        run: afk,
    },
    Module {
        id: "emo-announcements",
        legacy: "dm-mix-announce",
        default: true,
        run: announce,
    },
    Module {
        id: "emo-fairplay",
        legacy: "dm-mix-anticheat",
        default: true,
        run: fairplay,
    },
    Module {
        id: "emo-sniper-rounds",
        legacy: "dm-mix-awp",
        default: true,
        run: awp,
    },
    Module {
        id: "emo-bloodstrike",
        legacy: "dm-mix-bloodstrike",
        default: true,
        run: blood,
    },
    Module {
        id: "emo-bot-objectives",
        legacy: "dm-mix-bot-objectives",
        default: true,
        run: objectives,
    },
    Module {
        id: "emo-bot-personalities",
        legacy: "dm-mix-bots",
        default: true,
        run: bots,
    },
    Module {
        id: "emo-private-chat",
        legacy: "dm-mix-codex-chat",
        default: false,
        run: private_chat,
    },
    Module {
        id: "emo-connections",
        legacy: "dm-mix-connect",
        default: true,
        run: connections,
    },
    Module {
        id: "emo-deathmatch",
        legacy: "dm-mix-cssdm",
        default: true,
        run: deathmatch,
    },
    Module {
        id: "emo-community",
        legacy: "dm-mix-discord",
        default: true,
        run: community,
    },
    Module {
        id: "emo-hud",
        legacy: "dm-mix-hud",
        default: true,
        run: hud,
    },
    Module {
        id: "emo-round-keepers",
        legacy: "dm-mix-keep-bots",
        default: true,
        run: keepers,
    },
    Module {
        id: "emo-ratings",
        legacy: "dm-mix-rank",
        default: true,
        run: ratings,
    },
    Module {
        id: "emo-suppressors",
        legacy: "dm-mix-silencer",
        default: true,
        run: silencer,
    },
    Module {
        id: "emo-camp-watch",
        legacy: "dm-mix-sniper-camp",
        default: true,
        run: camp,
    },
    Module {
        id: "emo-teams",
        legacy: "dm-mix-team-bots",
        default: true,
        run: teams,
    },
    Module {
        id: "emo-titles",
        legacy: "dm-mix-titles",
        default: true,
        run: titles,
    },
    Module {
        id: "emo-dm-basics",
        legacy: "dm_basics",
        default: true,
        run: basics,
    },
    Module {
        id: "emo-loadouts",
        legacy: "dm_equipment",
        default: true,
        run: equipment,
    },
    Module {
        id: "emo-spawns",
        legacy: "dm_preset_spawns",
        default: true,
        run: spawns,
    },
    Module {
        id: "emo-spawn-shield",
        legacy: "dm_spawn_protection",
        default: true,
        run: shield,
    },
    Module {
        id: "emo-nav-guard",
        legacy: "emo-bot-nav-guard",
        default: false,
        run: nav_guard,
    },
    Module {
        id: "emo-party",
        legacy: "emo-discord-monitor",
        default: true,
        run: party,
    },
    Module {
        id: "emo-observer",
        legacy: "emo-observer",
        default: true,
        run: observer,
    },
    Module {
        id: "emo-rock-the-vote",
        legacy: "rockthevote",
        default: true,
        run: rtv,
    },
];
