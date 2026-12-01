// Package plugins implements the EMO Source gameplay plugins for an authoritative game host.
package plugins

import (
	"errors"
	"fmt"
	"math"
	"path"
	"slices"
	"strings"
	"time"
)

type Vec [3]float64

func (v Vec) Distance(w Vec) float64 { return math.Hypot(math.Hypot(v[0]-w[0], v[1]-w[1]), v[2]-w[2]) }

// ID identifies a connection, Life identifies a spawn, and Account is an optional opaque profile key.
type Player struct {
	ID, Life, HP, Armor, Clip, Reserve                    int
	Account, Team, Name, Weapon, Task                     string
	Alive, Bot, Keeper, Admin, Owner, Defusing, Protected bool
	Position                                              Vec
	Inventory                                             []string
}

func (p Player) active() bool { return p.Team == "T" || p.Team == "CT" }
func (p Player) human() bool  { return p.ID > 0 && !p.Bot }

type Spawn struct {
	Team     string
	Position Vec
}
type Event struct {
	Day                                              string // host calendar date used for the daily bot-rating budget
	Seq                                              int64
	Time                                             float64 // monotonic game seconds, including across maps unless map_start
	Kind, Map, Command, Text, Weapon, Entity, Winner string
	Round, Actor, Other, Damage, Capacity            int
	Players                                          []Player // complete post-event roster
	Position                                         Vec
	Spawns                                           []Spawn // map_start, or an administrative update
	Visible, Grounded                                bool
	Speed, YawDelta, Seconds                         float64
}
type Action struct {
	Plugin string         `json:"plugin"`
	Kind   string         `json:"kind"`
	Player int            `json:"player,omitempty"`
	Life   int            `json:"life,omitempty"`
	Args   map[string]any `json:"args,omitempty"`
}
type Config struct {
	InstantKnife            bool
	SessionProfiles         bool // unique per-connection account keys, release at disconnect
	Only, Disabled, Enabled []string
	TeamSize                int
	Invite                  string
}
type Profile struct {
	BotDelta                float64
	BotDay                  string
	RatedRounds             int
	Rating, RD, Played      float64
	Kills, Defuses, Rescues int
	Weapons                 map[string]int
	SilencerOff             bool
	Title, Loadout          string
}
type personal struct {
	offscreen                                         int
	account                                           string
	rated, marked                                     bool
	lastSeen                                          int
	seenAt, acquired, inboxUntil                      float64
	seenPosition                                      Vec
	partyAfter                                        float64
	life                                              int
	activity, hurt, healed, campSince, connected, due float64
	origin                                            Vec
	camped, warned, acted, voted                      bool
	invalid, fast, snaps, hops                        int
}
type Engine struct {
	lastBalanceRound                                   int
	Config                                             Config
	Profiles                                           map[string]*Profile
	Dirty                                              bool
	enabled                                            map[string]bool
	people                                             map[int]*personal
	bombAt                                             Vec
	seq                                                int64
	now, mapStart, nextTip, nextPromo, voteAfter, fuse float64
	round                                              int
	mapName                                            string
	ended, planted, voteOpen, matchFinished            bool
	kills                                              map[string]int
	spawns                                             []Spawn
	lastCountdown                                      int
	tip                                                int
}

func New(cfg Config) (*Engine, error) {
	if len(cfg.Only) > 0 && (len(cfg.Enabled) > 0 || len(cfg.Disabled) > 0) {
		return nil, errors.New("choose either Only or Enabled/Disabled")
	}
	if cfg.TeamSize == 0 {
		cfg.TeamSize = 9
	}
	if cfg.TeamSize < 1 || cfg.TeamSize > 32 {
		return nil, errors.New("team size must be 1..32")
	}
	g := &Engine{Config: cfg, Profiles: map[string]*Profile{}, enabled: map[string]bool{}}
	for _, m := range modules {
		g.enabled[m.ID] = m.Default
		if len(cfg.Only) > 0 {
			g.enabled[m.ID] = slices.Contains(cfg.Only, m.ID)
		}
	}
	for _, id := range append(append(slices.Clone(cfg.Enabled), cfg.Disabled...), cfg.Only...) {
		if _, ok := g.enabled[id]; !ok {
			return nil, fmt.Errorf("unknown plugin %q", id)
		}
	}
	for _, id := range cfg.Enabled {
		g.enabled[id] = true
	}
	for _, id := range cfg.Disabled {
		g.enabled[id] = false
	}
	g.resetMap("", 0)
	return g, nil
}
func (g *Engine) resetMap(name string, now float64) {
	g.mapName = strings.ToLower(path.Base(name))
	g.mapStart = now
	g.nextTip = now + 45
	g.nextPromo = now + 70
	g.voteAfter = now + 30
	g.voteOpen = false
	g.ended = false
	g.matchFinished = false
	g.planted = false
	g.lastBalanceRound = -3
	g.round = 0
	g.fuse = 0
	g.people = map[int]*personal{}
	g.kills = map[string]int{}
	g.spawns = nil
	g.tip = 0
}
func (g *Engine) awp() bool { return strings.HasPrefix(g.mapName, "awp") }
func (g *Engine) blood() bool {
	return strings.TrimSuffix(g.mapName, ".bsp") == "cs_bloodstrike_source"
}
func (g *Engine) profile(p Player) *Profile {
	if !p.human() || p.Account == "" {
		return nil
	}
	v := g.Profiles[p.Account]
	if v == nil {
		v = &Profile{Rating: 1000, RD: 350}
		g.Profiles[p.Account] = v
		g.Dirty = true
	}
	if v.Weapons == nil {
		v.Weapons = map[string]int{}
	}
	return v
}

type frame struct {
	*Engine
	Event
	actor, other Player
	module       string
	actions      []Action
}

func (f *frame) emit(kind string, p Player, args map[string]any) {
	f.actions = append(f.actions, Action{f.module, kind, p.ID, p.Life, args})
}
func (f *frame) tell(p Player, text string) { f.emit("message", p, map[string]any{"text": text}) }
func (f *frame) cmd(name string) bool {
	return f.Kind == "command" && f.Command == name && f.actor.ID > 0
}
func (f *frame) humans() int {
	n := 0
	for _, p := range f.Players {
		if p.human() && p.active() {
			n++
		}
	}
	return n
}
func (g *Engine) Handle(e Event) ([]Action, error) {
	if math.IsNaN(e.Time) || math.IsInf(e.Time, 0) || e.Seq <= g.seq || e.Kind == "" || e.Time < 0 || (e.Kind != "map_start" && e.Time < g.now) {
		return nil, errors.New("invalid sequence, time or event")
	}
	if g.seq == 0 && e.Kind != "map_start" {
		return nil, errors.New("first event must be map_start")
	}
	if e.Kind == "map_start" && e.Map == "" {
		return nil, errors.New("missing map")
	}
	if e.Kind != "map_start" && e.Kind != "round_start" && e.Round != 0 && e.Round != g.round {
		return nil, errors.New("stale round")
	}
	if e.Kind == "round_start" && e.Round <= g.round {
		return nil, errors.New("round did not advance")
	}
	roster := make(map[int]struct{}, len(e.Players))
	var actor, other Player
	for _, p := range e.Players {
		if _, exists := roster[p.ID]; p.ID < 1 || p.Life < 0 || exists {
			return nil, errors.New("invalid player identity")
		}
		roster[p.ID] = struct{}{}
		if p.ID == e.Actor {
			actor = p
		}
		if p.ID == e.Other {
			other = p
		}
	}
	if e.Actor != 0 && actor.ID == 0 {
		return nil, errors.New("actor missing from roster")
	}
	if e.Other != 0 && other.ID == 0 {
		return nil, errors.New("other missing from roster")
	}
	if e.Kind == "bomb_planted" && (math.IsNaN(e.Seconds) || e.Seconds <= 0 || e.Seconds > 600) {
		return nil, errors.New("invalid fuse")
	}
	if e.Kind != "map_start" {
		for _, p := range e.Players {
			if s := g.people[p.ID]; s != nil && p.Life < s.life {
				return nil, errors.New("stale life")
			}
		}
	}
	if e.Day == "" {
		e.Day = time.Now().UTC().Format("2006-01-02")
	}
	if e.Kind == "map_start" {
		if g.enabled["emo-connections"] {
			for _, s := range g.people {
				if v := g.Profiles[s.account]; v != nil {
					v.Played += max(0, g.now-s.connected)
					g.Dirty = true
				}
			}
		}
		g.resetMap(e.Map, e.Time)
		g.spawns = slices.Clone(e.Spawns)
	}
	if e.Kind == "round_start" {
		g.round = e.Round
		g.ended = false
		g.planted = false
		g.fuse = 0
		for _, s := range g.people {
			s.due = 0
		}
	}
	if e.Kind == "round_end" || e.Kind == "bomb_defused" || e.Kind == "bomb_exploded" {
		g.ended = true
		g.planted = false
		g.fuse = 0
		for _, s := range g.people {
			s.due = 0
		}
	}
	if e.Kind == "bomb_planted" && !g.ended && !g.planted {
		g.planted = true
		g.bombAt = e.Position
		g.lastCountdown = -1
		g.fuse = e.Time + e.Seconds
	}
	g.seq = e.Seq
	g.now = e.Time
	for _, p := range e.Players {
		s := g.people[p.ID]
		if s == nil {
			s = &personal{account: p.Account, connected: e.Time, activity: e.Time, campSince: e.Time, origin: p.Position}
			g.people[p.ID] = s
		}
		if s.life != p.Life || (e.Kind == "player_spawn" && e.Actor == p.ID) {
			s.life = p.Life
			s.activity = e.Time
			s.hurt = e.Time
			s.healed = e.Time
			s.origin = p.Position
			s.campSince = e.Time
			s.camped = false
			s.lastSeen = 0
			s.warned = false
			s.acted = false
			s.due = 0
			s.fast = 0
			s.hops = 0
			s.offscreen = 0
			s.invalid = 0
			s.snaps = 0
		}
	}
	f := frame{Engine: g, Event: e, actor: actor, other: other}
	if s := g.people[e.Actor]; s != nil {
		switch e.Kind {
		case "input", "player_team", "player_hurt":
			s.activity = e.Time
			s.warned = false
			s.acted = false
		}
		if e.Kind == "player_hurt" {
			s.hurt = e.Time
		}
	}
	for _, m := range modules {
		if g.enabled[m.ID] {
			f.module = m.ID
			m.run(&f)
		}
	}
	for id := range g.people {
		if _, present := roster[id]; !present || e.Kind == "disconnect" && id == e.Actor {
			delete(g.people, id)
		}
	}
	if g.Config.SessionProfiles && e.Kind == "disconnect" && actor.Account != "" {
		delete(g.Profiles, actor.Account)
		g.Dirty = true
	}
	return f.actions, nil
}
