package plugins

type Module struct {
	ID, Legacy string
	Default    bool
	run        func(*frame)
}

var modules = []Module{
	{"emo-afk", "dm-mix-afk", true, afk},
	{"emo-announcements", "dm-mix-announce", true, announce},
	{"emo-fairplay", "dm-mix-anticheat", true, fairplay},
	{"emo-sniper-rounds", "dm-mix-awp", true, awp},
	{"emo-bloodstrike", "dm-mix-bloodstrike", true, blood},
	{"emo-bot-objectives", "dm-mix-bot-objectives", true, objectives},
	{"emo-bot-personalities", "dm-mix-bots", true, bots},
	{"emo-private-chat", "dm-mix-codex-chat", false, privateChat},
	{"emo-connections", "dm-mix-connect", true, connections},
	{"emo-deathmatch", "dm-mix-cssdm", true, deathmatch},
	{"emo-community", "dm-mix-discord", true, community},
	{"emo-hud", "dm-mix-hud", true, hud},
	{"emo-round-keepers", "dm-mix-keep-bots", true, keepers},
	{"emo-ratings", "dm-mix-rank", true, ratings},
	{"emo-suppressors", "dm-mix-silencer", true, silencer},
	{"emo-camp-watch", "dm-mix-sniper-camp", true, camp},
	{"emo-teams", "dm-mix-team-bots", true, teams},
	{"emo-titles", "dm-mix-titles", true, titles},
	{"emo-dm-basics", "dm_basics", true, basics},
	{"emo-loadouts", "dm_equipment", true, equipment},
	{"emo-spawns", "dm_preset_spawns", true, spawns},
	{"emo-spawn-shield", "dm_spawn_protection", true, shield},
	{"emo-nav-guard", "emo-bot-nav-guard", false, navGuard},
	{"emo-party", "emo-discord-monitor", true, party},
	{"emo-observer", "emo-observer", true, observer},
	{"emo-rock-the-vote", "rockthevote", true, rtv},
}

func Catalog() []Module { return append([]Module(nil), modules...) }
