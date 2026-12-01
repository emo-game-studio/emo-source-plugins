package plugins

import (
	"math"
	"testing"
)

type trial struct {
	t       *testing.T
	g       *Engine
	seq     int64
	players []Player
	now     float64
	round   int
}

func start(t *testing.T, name string) *trial {
	t.Helper()
	g, err := New(Config{Enabled: []string{"emo-private-chat", "emo-nav-guard"}, Invite: "community.example", TeamSize: 3})
	if err != nil {
		t.Fatal(err)
	}
	x := &trial{t: t, g: g, players: []Player{
		{ID: 1, Life: 1, Account: "guest-a", Name: "Alpha", Team: "CT", Alive: true, HP: 100, Owner: true, Admin: true, Weapon: "usp"},
		{ID: 2, Life: 1, Team: "T", Bot: true, Alive: true, HP: 100, Position: Vec{80, 0, 0}},
		{ID: 3, Life: 1, Team: "CT", Bot: true, Alive: true, HP: 100},
		{ID: 4, Life: 1, Account: "guest-b", Team: "T", Alive: true, HP: 100},
	}}
	x.send(Event{Kind: "map_start", Map: name, Spawns: []Spawn{{"CT", Vec{500, 0, 0}}}})
	x.round = 1
	x.send(Event{Kind: "round_start"})
	return x
}
func (x *trial) send(e Event) []Action {
	x.t.Helper()
	x.seq++
	e.Seq = x.seq
	e.Time = x.now
	e.Players = x.players
	e.Round = x.round
	a, err := x.g.Handle(e)
	if err != nil {
		x.t.Fatal(err)
	}
	return a
}
func find(a []Action, id, kind string) (Action, bool) {
	for _, v := range a {
		if v.Kind == kind && v.Plugin == id {
			return v, true
		}
	}
	return Action{}, false
}
func (x *trial) want(e Event, id, kind string) Action {
	x.t.Helper()
	all := x.send(e)
	v, ok := find(all, id, kind)
	if !ok {
		x.t.Fatalf("missing %s %s in %v", id, kind, all)
	}
	return v
}
func TestPluginContracts(t *testing.T) {
	cases := []struct {
		id, kind, level string
		event           Event
		set             func(*trial)
	}{
		{"emo-afk", "move_spectator", "", Event{Kind: "tick"}, func(x *trial) { x.now = 65 }},
		{"emo-announcements", "message", "", Event{Kind: "command", Actor: 1, Command: "commands"}, nil},
		{"emo-fairplay", "review", "", Event{Kind: "movement_sample", Actor: 4, Speed: 500}, func(x *trial) {
			for i := 0; i < 11; i++ {
				x.send(Event{Kind: "movement_sample", Actor: 4, Speed: 500})
			}
		}},
		{"emo-sniper-rounds", "takeover", "awp_test", Event{Kind: "command", Actor: 1, Other: 3, Command: "takeover"}, func(x *trial) { x.players[0].Alive = false }},
		{"emo-bloodstrike", "start_map_vote", "cs_bloodstrike_source", Event{Kind: "player_death", Actor: 2, Other: 1}, func(x *trial) { x.g.kills["CT"] = 149 }},
		{"emo-bot-objectives", "bot_task", "", Event{Kind: "bomb_planted", Seconds: 38}, nil},
		{"emo-bot-personalities", "bot_profile", "", Event{Kind: "player_spawn", Actor: 2}, nil},
		{"emo-private-chat", "owner_inbox", "", Event{Kind: "command", Actor: 1, Command: "private", Text: "hello"}, nil},
		{"emo-connections", "left", "", Event{Kind: "disconnect", Actor: 4}, func(x *trial) { x.now = 11 }},
		{"emo-deathmatch", "respawn", "", Event{Kind: "tick"}, func(x *trial) { x.players[1].Alive = false; x.send(Event{Kind: "player_death", Actor: 2}); x.now = 6 }},
		{"emo-community", "message", "", Event{Kind: "command", Command: "discord", Actor: 1}, nil},
		{"emo-hud", "damage_hud", "", Event{Kind: "player_hurt", Actor: 2, Other: 1, Damage: 17}, nil},
		{"emo-round-keepers", "set_keeper_count", "", Event{Kind: "roster_changed"}, nil},
		{"emo-ratings", "rating", "", Event{Kind: "command", Actor: 1, Command: "rank"}, func(x *trial) {
			x.send(Event{Kind: "player_death", Actor: 4, Other: 1})
			if x.g.Profiles["guest-a"].Rating <= 1000 {
				x.t.Fatal("rating did not rise")
			}
		}},
		{"emo-suppressors", "set_suppressor", "", Event{Kind: "command", Actor: 1, Command: "silencer"}, nil},
		{"emo-camp-watch", "beacon", "", Event{Kind: "tick"}, func(x *trial) { x.players[0].Weapon = "scout"; x.now = 16 }},
		{"emo-teams", "set_combat_bot_count", "", Event{Kind: "roster_changed"}, nil},
		{"emo-titles", "set_title", "", Event{Kind: "command", Actor: 1, Command: "title", Text: "usp-specialist"}, func(x *trial) {
			x.g.profile(x.players[0]).Weapons["usp"] = 99
			x.send(Event{Kind: "player_death", Actor: 4, Other: 1, Weapon: "usp"})
		}},
		{"emo-dm-basics", "refill_reserve", "", Event{Kind: "reload", Actor: 1}, nil},
		{"emo-loadouts", "equip", "", Event{Kind: "player_spawn", Actor: 1}, func(x *trial) { x.send(Event{Kind: "command", Command: "guns", Actor: 1, Text: "aug"}) }},
		{"emo-spawns", "select_spawn", "", Event{Kind: "choose_spawn", Actor: 1}, nil},
		{"emo-spawn-shield", "cancel_damage", "", Event{Kind: "before_damage", Actor: 1}, func(x *trial) { x.players[0].Protected = true }},
		{"emo-nav-guard", "replan", "", Event{Kind: "nav_step", Actor: 2, Text: "invalid_target"}, nil},
		{"emo-party", "party_request", "", Event{Kind: "command", Actor: 1, Command: "party"}, nil},
		{"emo-observer", "observation", "", Event{Kind: "player_team", Actor: 4}, nil},
		{"emo-rock-the-vote", "start_map_vote", "", Event{Kind: "command", Actor: 4, Command: "rtv"}, func(x *trial) { x.now = 31; x.send(Event{Kind: "command", Actor: 1, Command: "rtv"}) }},
	}
	seen := map[string]bool{}
	for _, c := range cases {
		seen[c.id] = true
		t.Run(c.id, func(t *testing.T) {
			level := c.level
			if level == "" {
				level = "de_dust2"
			}
			x := start(t, level)
			if c.set != nil {
				c.set(x)
			}
			a := x.want(c.event, c.id, c.kind)
			if c.id == "emo-loadouts" && a.Args["primary"] != "aug" {
				t.Fatal(a)
			}
			if c.id == "emo-suppressors" && a.Args["on"] != false {
				t.Fatal(a)
			}
			if c.id == "emo-connections" && x.g.Profiles["guest-b"].Played != 11 {
				t.Fatal(a)
			}
		})
	}
	for _, m := range Catalog() {
		if !seen[m.ID] {
			t.Errorf("missing scenario for %s", m.ID)
		}
	}
	if len(seen) != len(Catalog()) {
		t.Fatal("catalog mismatch")
	}
}
func TestRoundAndLifeIsolation(t *testing.T) {
	x := start(t, "de_dust2")
	x.players[2].Alive = false
	x.send(Event{Kind: "player_death", Actor: 3})
	x.send(Event{Kind: "round_end"})
	x.now = 8
	if _, ok := find(x.send(Event{Kind: "tick"}), "emo-deathmatch", "respawn"); ok {
		t.Fatal("respawn after round end")
	}
	x.round++
	x.send(Event{Kind: "round_start"})
	x.players[2].Life++
	x.players[2].Alive = true
	x.send(Event{Kind: "player_spawn", Actor: 3})
	e := Event{Seq: x.seq + 1, Time: x.now, Kind: "player_death", Round: x.round - 1, Players: x.players, Actor: 3}
	if _, err := x.g.Handle(e); err == nil {
		t.Fatal("old round accepted")
	}
	e.Round = x.round
	e.Seq = x.seq
	if _, err := x.g.Handle(e); err == nil {
		t.Fatal("duplicate accepted")
	}
	e.Seq++
	e.Players[2].Life--
	if _, err := x.g.Handle(e); err == nil {
		t.Fatal("old life accepted")
	}
}
func TestPrivateAndDisabled(t *testing.T) {
	x := start(t, "de_dust2")
	a := x.send(Event{Kind: "command", Command: "codex", Text: "private content", Actor: 4})
	if _, ok := find(a, "emo-private-chat", "owner_inbox"); ok {
		t.Fatal("non-owner request forwarded")
	}
	if _, ok := find(a, "emo-private-chat", "consume_command"); !ok {
		t.Fatal("private command could be broadcast")
	}
	g, _ := New(Config{})
	if g.enabled["emo-nav-guard"] || g.enabled["emo-private-chat"] {
		t.Fatal("optional plugins enabled by default")
	}
}
func TestCapAndNav(t *testing.T) {
	v := Profile{Rating: 1000, RD: 350}
	for i := 0; i < 200; i++ {
		botRating(&v, 1, "day1")
	}
	if v.Rating != 1015 {
		t.Fatal(v)
	}
	botRating(&v, 1, "day2")
	if v.Rating <= 1015 {
		t.Fatal("budget did not reset")
	}
	x := start(t, "de_dust2")
	x.want(Event{Kind: "nav_step", Actor: 2, Position: Vec{math.NaN(), 0, 0}}, "emo-nav-guard", "replan")
}

func TestLoadOneModule(t *testing.T) {
	g, err := New(Config{Only: []string{"emo-party"}})
	if err != nil {
		t.Fatal(err)
	}
	for id, on := range g.enabled {
		if on != (id == "emo-party") {
			t.Fatal(id, on)
		}
	}
	if _, err := New(Config{Only: []string{"missing"}}); err == nil {
		t.Fatal("unknown module accepted")
	}
}

func TestSessionProfileExpiresAtDisconnect(t *testing.T) {
	x := start(t, "de_dust2")
	x.g.Config.SessionProfiles = true
	x.send(Event{Kind: "command", Actor: 1, Command: "guns", Text: "aug"})
	x.round = 0
	x.send(Event{Kind: "map_start", Map: "cs_bloodstrike_source"})
	if x.g.Profiles["guest-a"].Loadout != "aug" {
		t.Fatal("preference lost across changelevel")
	}
	x.send(Event{Kind: "disconnect", Actor: 1})
	if _, ok := x.g.Profiles["guest-a"]; ok {
		t.Fatal("guest profile survived disconnect")
	}
}
