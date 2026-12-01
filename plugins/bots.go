package plugins

import (
	"math"
	"sort"
)

type args = map[string]any

func sniper(s string) bool {
	switch s {
	case "awp", "scout", "g3sg1", "sg550":
		return true
	}
	return false
}

func objectives(f *frame) {
	if f.ended || !f.planted {
		return
	}
	if f.Kind != "player_spawn" && f.Kind != "player_death" && f.Kind != "bomb_planted" {
		return
	}
	var lead Player
	closest := math.Inf(1)
	for _, p := range f.Players {
		if !p.Bot || p.Keeper || !p.Alive || p.Team != "CT" {
			continue
		}
		if p.Defusing || p.Task == "approach_c4" || p.Task == "at_c4" {
			lead = p
			break
		}
		d := p.Position.Distance(f.bombAt)
		if d < closest || (d == closest && p.ID < lead.ID) {
			lead = p
			closest = d
		}
	}
	for _, p := range f.Players {
		if !p.Bot || !p.active() || p.Keeper || !p.Alive || p.Defusing {
			continue
		}
		task := "guard_c4"
		if p.ID == lead.ID {
			task = "approach_c4"
		} else if p.Team == "CT" {
			task = "cover_defuser"
		}
		if p.Task != task && !(p.Task == "at_c4" && p.ID == lead.ID) {
			f.emit("bot_task", p, args{"task": task, "round": f.round, "objective": f.bombAt})
		}
	}
}
func bots(f *frame) {
	p := f.actor
	if f.Kind == "bot_sight" && p.Bot && p.Alive && !p.Keeper {
		s := f.people[p.ID]
		if f.Visible && opponents(p, f.other) && f.other.Alive {
			if s.lastSeen != f.Other || f.Time-s.seenAt > 1.5 {
				s.acquired = f.Time
			}
			s.lastSeen = f.Other
			s.seenAt = f.Time
			s.seenPosition = f.other.Position
			if f.Time-s.acquired >= .28 {
				f.emit("focus", p, args{"target": f.Other, "visible": true})
			}
		} else if s.lastSeen != 0 {
			if f.Time-s.seenAt <= 1.5 {
				f.emit("look_at", p, args{"position": s.seenPosition, "retain_route": true})
			} else {
				s.lastSeen = 0
				f.emit("release_focus", p, nil)
			}
		}
		return
	}
	if f.Kind != "player_spawn" || !p.Bot || p.Keeper || !p.active() {
		return
	}
	// Assign style against a stable ID order, independently per team.
	ids := []int{}
	for _, o := range f.Players {
		if o.Bot && !o.Keeper && o.Team == p.Team {
			ids = append(ids, o.ID)
		}
	}
	sort.Ints(ids)
	i := sort.SearchInts(ids, p.ID)
	role := i % 3
	level := []int{0, 1, 1, 2}[i%4]
	scale := []float64{1.15, 1, .85}[level]
	f.emit("bot_profile", p, args{"style": []string{"assault", "balanced", "precision"}[role], "skill": level,
		"reaction_seconds": .28 * []float64{.85, 1, 1.15}[role] * scale, "spread_scale": []float64{1.15, 1, .85}[role] * scale,
		"damage_scale": .25, "forbid_snipers": !f.awp()})
}
func keepers(f *frame) {
	if f.Kind != "round_start" && f.Kind != "roster_changed" {
		return
	}
	for _, team := range []string{"T", "CT"} {
		desired := 1
		if f.awp() || f.blood() {
			desired = 0
		}
		count := 0
		for _, p := range f.Players {
			if p.Team == team && p.Keeper {
				count++
			}
		}
		if count != desired {
			f.emit("set_keeper_count", Player{}, args{"team": team, "count": desired, "hidden": true, "invulnerable": true})
		}
	}
}
func teams(f *frame) {
	if f.Kind != "roster_changed" && f.Kind != "round_start" {
		return
	}
	if f.Kind == "round_start" && f.Round > 0 && f.Round%5 == 0 {
		f.emit("swap_sides", Player{}, args{"round": f.Round})
	} else if f.Kind == "round_start" && f.Round-f.lastBalanceRound >= 3 {
		var ct, ts []Player
		for _, p := range f.Players {
			if !p.human() {
				continue
			}
			switch p.Team {
			case "CT":
				ct = append(ct, p)
			case "T":
				ts = append(ts, p)
			}
		}
		from, to, team := ct, ts, "T"
		if len(ts) > len(ct) {
			from, to, team = ts, ct, "CT"
		}
		if len(from)-len(to) > 1 {
			rating := func(p Player) float64 {
				if x := f.Profiles[p.Account]; x != nil {
					return x.Rating
				}
				return 1000
			}
			var a, b float64
			for _, p := range from {
				a += rating(p)
			}
			for _, p := range to {
				b += rating(p)
			}
			best := math.Inf(1)
			var chosen Player
			for _, p := range from {
				r := rating(p)
				gap := math.Abs((a-r)/float64(len(from)-1) - (b+r)/float64(len(to)+1))
				if gap < best {
					best = gap
					chosen = p
				}
			}
			f.emit("move_team", chosen, args{"team": team})
			f.lastBalanceRound = f.Round
		}
	}
	for _, team := range []string{"T", "CT"} {
		humans, combat := 0, 0
		for _, p := range f.Players {
			if p.Team != team || p.Keeper {
				continue
			}
			if p.Bot {
				combat++
			} else {
				humans++
			}
		}
		desired := max(0, f.Config.TeamSize-humans)
		if combat != desired {
			f.emit("set_combat_bot_count", Player{}, args{"team": team, "count": desired})
		}
	}
}
func navGuard(f *frame) {
	if f.Kind != "nav_step" || !f.actor.Bot || f.actor.Keeper || !f.actor.Alive {
		return
	}
	invalid := false
	for _, v := range f.Position {
		if math.IsNaN(v) || math.IsInf(v, 0) {
			invalid = true
		}
	}
	if invalid || f.Text == "invalid_target" || f.Text == "blocked" || f.Text == "invalid_area" {
		f.emit("replan", f.actor, args{"retain_task": true})
	}
}
