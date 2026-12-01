package plugins

import (
	"math"
	"slices"
)

func deathmatch(f *frame) {
	if f.awp() || f.ended {
		return
	}
	p := f.actor
	switch f.Kind {
	case "player_death":
		if p.active() && !p.Keeper && !p.Alive {
			f.people[p.ID].due = f.Time + 6
		}
	case "player_spawn":
		if p.active() && p.Alive && !p.Keeper {
			f.emit("spawn_gear", p, args{"defuser": p.Team == "CT", "grenades": []string{"hegrenade", "smokegrenade"}})
		}
	case "pickup":
		if f.Weapon == "flashbang" {
			f.emit("deny_pickup", p, nil)
		}
	case "hostage_hurt":
		f.emit("cancel_damage", Player{}, args{"entity": f.Entity})
	case "before_collision":
		if f.Entity == "teammate_projectile" || f.Entity == "hostage_player" {
			f.emit("ignore_collision", p, nil)
		}
	case "knife_deploy":
		if f.Config.InstantKnife && p.Alive {
			f.emit("ready_knife", p, nil)
		}
	case "entity_dropped":
		if f.Entity == "item_defuser" || f.Entity == "ragdoll" {
			f.emit("remove_event_entity", Player{}, nil)
		}
	case "smoke_detonated":
		f.emit("team_smoke", p, args{"team": p.Team, "position": f.Position})
	case "bomb_pickup":
		if p.Bot && p.Team == "T" {
			closest := math.Inf(1)
			var recipient Player
			for _, o := range f.Players {
				if o.human() && o.Alive && o.Team == "T" {
					d := o.Position.Distance(p.Position)
					if d < closest {
						closest = d
						recipient = o
					}
				}
			}
			if recipient.ID != 0 {
				f.emit("transfer_c4", p, args{"recipient": recipient.ID, "recipient_life": recipient.Life})
			}
		}
	case "tick":
		for _, o := range f.Players {
			s := f.people[o.ID]
			if o.Keeper || !o.active() {
				s.due = 0
				continue
			}
			if !o.Alive && s.due > 0 && f.Time >= s.due {
				s.due = 0
				f.emit("respawn", o, args{"round": f.round})
			}
			if o.Alive && o.HP > 0 && o.HP < 80 && f.Time-s.hurt >= 8 && f.Time-s.healed >= .5 {
				s.healed = f.Time
				f.emit("heal", o, args{"amount": 1, "cap": 80})
			}
		}
	}
}
func basics(f *frame) {
	if f.awp() || f.ended {
		return
	}
	p := f.actor
	if f.cmd("respawn") && p.human() && p.active() && !p.Alive {
		f.people[p.ID].due = 0
		f.emit("respawn", p, args{"round": f.round})
	}
	if f.Kind == "reload" && p.human() && p.Alive {
		f.emit("refill_reserve", p, args{"weapon": p.Weapon})
	}
}

var loadouts = []string{"ak47", "m4a1", "aug", "galil", "mp5navy", "famas"}

func equipment(f *frame) {
	if f.awp() {
		return
	}
	p := f.actor
	if f.cmd("guns") && p.human() {
		if f.Text == "" {
			f.emit("loadout_menu", p, args{"choices": slices.Clone(loadouts)})
			return
		}
		choice := weaponName(f.Text)
		if !slices.Contains(loadouts, choice) {
			return
		}
		if v := f.profile(p); v != nil {
			v.Loadout = choice
			f.Dirty = true
		}
		f.emit("loadout_selected", p, args{"primary": choice})
		return
	}
	if f.Kind == "player_spawn" && p.active() && p.Alive && !p.Keeper {
		choice := "m4a1"
		if p.Team == "T" {
			choice = "ak47"
		}
		if v := f.profile(p); v != nil && slices.Contains(loadouts, v.Loadout) {
			choice = v.Loadout
		}
		f.emit("equip", p, args{"primary": choice, "secondary": "usp", "armor": 100})
	}
}
func spawns(f *frame) {
	if f.awp() {
		return
	}
	if f.cmd("spawn_add") && f.actor.Admin && f.actor.active() {
		f.spawns = append(f.spawns, Spawn{f.actor.Team, f.actor.Position})
		return
	}
	if f.cmd("spawn_clear") && f.actor.Admin {
		f.spawns = nil
		return
	}
	if f.Kind != "choose_spawn" || !f.actor.active() || f.actor.Keeper {
		return
	}
	var chosen Vec
	best := -1.
	found := false
	// Rotate the starting candidate to avoid always choosing the first empty spawn.
	for i := range f.spawns {
		s := f.spawns[(i+int(f.Seq%int64(len(f.spawns))))%len(f.spawns)]
		if s.Team != "" && s.Team != f.actor.Team {
			continue
		}
		nearest := math.Inf(1)
		for _, o := range f.Players {
			if o.Alive && o.active() && !o.Keeper && o.ID != f.Actor {
				nearest = min(nearest, o.Position.Distance(s.Position))
			}
		}
		if nearest > best {
			best = nearest
			chosen = s.Position
			found = true
		}
	}
	if found {
		f.emit("select_spawn", f.actor, args{"position": chosen})
	}
}
func shield(f *frame) {
	if f.awp() || f.ended {
		return
	}
	p := f.actor
	if f.Kind == "player_spawn" && p.Alive && p.active() && !p.Keeper {
		f.emit("protect", p, args{"seconds": 2, "life": p.Life})
	}
	if f.Kind == "before_damage" && p.Protected {
		f.emit("cancel_damage", p, nil)
	}
}
func silencer(f *frame) {
	p := f.actor
	if !p.human() {
		return
	}
	v := f.profile(p)
	if v == nil {
		return
	}
	if f.cmd("silencer") {
		v.SilencerOff = !v.SilencerOff
		f.Dirty = true
	}
	if (f.Kind == "weapon_equip" || f.Kind == "player_spawn" || f.cmd("silencer")) && p.Alive {
		w := weaponName(p.Weapon)
		if w == "m4a1" || w == "usp" {
			f.emit("set_suppressor", p, args{"weapon": w, "on": !v.SilencerOff})
		}
	}
}
