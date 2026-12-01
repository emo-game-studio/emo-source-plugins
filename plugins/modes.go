package plugins

import (
	"math"
	"strings"
)

func awp(f *frame) {
	if !f.awp() || f.ended {
		return
	}
	p := f.actor
	switch {
	case f.Kind == "round_start":
		f.emit("round_rules", Player{}, args{"mode": "sniper", "respawns": false, "equipment_menu": false})
	case f.Kind == "player_spawn" && p.active() && p.Alive:
		primary := p.Weapon
		if !sniper(primary) {
			primary = "awp"
		}
		f.emit("sniper_loadout", p, args{"primary": primary, "knife": true, "nightvision": true})
	case f.Kind == "buy" && !sniper(f.Weapon) && f.Weapon != "knife":
		f.emit("deny_purchase", p, nil)
	case f.cmd("takeover") && p.human() && !p.Alive && p.active():
		target := f.other
		if target.Bot && !target.Keeper && target.Alive && p.Team == target.Team {
			f.emit("takeover", p, args{"bot": target.ID, "bot_life": target.Life, "round": f.round, "transfer": "position,health,armor,inventory,ammo"})
		}
	}
}
func blood(f *frame) {
	if !f.blood() || f.matchFinished {
		return
	}
	if f.Kind == "map_start" {
		f.emit("round_rules", Player{}, args{"mode": "team_deathmatch", "objectives": false})
		return
	}
	if f.Kind == "player_death" && opponents(f.actor, f.other) {
		f.kills[f.other.Team]++
	}
	if f.Kind != "player_death" && f.Kind != "tick" {
		return
	}
	t, ct := f.kills["T"], f.kills["CT"]
	if max(t, ct) >= 150 && !f.voteOpen {
		f.voteOpen = true
		f.emit("start_map_vote", Player{}, nil)
	}
	if max(t, ct) >= 300 || f.Time-f.mapStart >= 600 {
		winner := "draw"
		if t > ct {
			winner = "T"
		} else if ct > t {
			winner = "CT"
		}
		f.matchFinished = true
		f.emit("end_match", Player{}, args{"winner": winner, "T": t, "CT": ct})
	}
}
func rtv(f *frame) {
	if f.Kind == "vote_failed" {
		f.voteOpen = false
		f.voteAfter = f.Time + 240
		for _, s := range f.people {
			s.voted = false
		}
		return
	}
	if f.Kind != "player_team" && f.Kind != "roster_changed" && f.Kind != "disconnect" && !f.cmd("rtv") {
		return
	}
	if f.voteOpen || f.Time < f.voteAfter {
		return
	}
	if f.cmd("rtv") && f.actor.human() && f.actor.active() {
		f.people[f.actor.ID].voted = true
	}
	votes, eligible := 0, 0
	for _, p := range f.Players {
		if f.Kind == "disconnect" && p.ID == f.Actor {
			continue
		}
		if !p.human() || !p.active() {
			f.people[p.ID].voted = false
			continue
		}
		eligible++
		if f.people[p.ID].voted {
			votes++
		}
	}
	needed := int(math.Ceil(.6 * float64(eligible)))
	if eligible > 0 && votes >= needed {
		f.voteOpen = true
		f.emit("start_map_vote", Player{}, args{"votes": votes, "needed": needed})
	}
}
func camp(f *frame) {
	if f.Kind != "tick" || f.awp() || f.ended {
		return
	}
	for _, p := range f.Players {
		s := f.people[p.ID]
		if !p.Alive || !p.active() || p.Keeper || !sniper(p.Weapon) || p.Position.Distance(s.origin) > 300 {
			if s.camped {
				f.emit("beacon", p, args{"on": false})
			}
			s.camped = false
			s.origin = p.Position
			s.campSince = f.Time
		} else if !s.camped && f.Time-s.campSince >= 15 {
			s.camped = true
			f.emit("beacon", p, args{"on": true})
		}
	}
}
func afk(f *frame) {
	if f.Kind != "tick" {
		return
	}
	humans := 0
	for _, p := range f.Players {
		if p.human() {
			humans++
		}
	}
	for _, p := range f.Players {
		if !p.human() || p.Admin {
			continue
		}
		s := f.people[p.ID]
		idle := f.Time - s.activity
		if s.acted {
			continue
		}
		limit, lead := 60., 10.
		kind := "move_spectator"
		if !p.active() {
			if f.Capacity <= 0 || float64(humans)/float64(f.Capacity) < .95 {
				continue
			}
			limit, lead, kind = 90, 15, "kick_idle"
		}
		if idle >= limit {
			s.acted = true
			f.emit(kind, p, nil)
		} else if idle >= limit-lead && !s.warned {
			s.warned = true
			f.emit("idle_warning", p, args{"seconds": int(math.Ceil(limit - idle))})
		}
	}
}
func fairplay(f *frame) {
	p := f.actor
	if f.Kind != "movement_sample" || !p.human() || p.Admin || !p.Alive {
		return
	}
	s := f.people[p.ID]
	reason := ""
	if f.Speed > 480 {
		s.fast++
	} else {
		s.fast = 0
	}
	if s.fast == 12 {
		reason = "repeated_speed"
	}
	if f.Text == "invalid_angles" {
		s.invalid++
		if s.invalid == 1 {
			reason = "invalid_angles"
		}
	} else {
		s.invalid = 0
	}
	if f.Text == "jump_landing" {
		s.hops++
		if s.hops == 18 {
			reason = "repeated_perfect_landings"
		}
	} else if f.Text == "missed_jump" {
		s.hops = 0
	}
	if f.Text == "hit" && math.Abs(f.YawDelta) > 38 {
		s.snaps++
		if s.snaps == 4 {
			reason = "repeated_aim_snap"
		}
	}
	if f.Text == "offscreen_hit" && !f.Visible {
		s.offscreen++
		if s.offscreen == 3 {
			reason = "repeated_offscreen_hits"
		}
	}
	if f.Text == "cvar_mismatch" {
		reason = "client_setting_mismatch"
	}
	if reason != "" {
		f.emit("review", p, args{"reason": reason})
	}
}
func opponents(a, b Player) bool {
	return a.active() && b.active() && a.Team != b.Team && !a.Keeper && !b.Keeper
}
func weaponName(s string) string { return strings.TrimPrefix(strings.ToLower(s), "weapon_") }
