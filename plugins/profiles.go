package plugins

import (
	"math"
	"slices"
	"sort"
)

func updateRating(v *Profile, opp, oppRD, score, weight float64) {
	const scale = 173.7178
	phi := v.RD / scale
	g := 1 / math.Sqrt(1+3*math.Pow(oppRD/scale, 2)/(math.Pi*math.Pi))
	expected := 1 / (1 + math.Exp(-g*(v.Rating-opp)/scale))
	variance := 1 / (1/(phi*phi+.0036) + g*g*expected*(1-expected))
	v.Rating = min(2500, max(400, v.Rating+scale*variance*g*(score-expected)*weight))
	v.RD = min(350, max(50, math.Sqrt(variance)*scale))
}
func botRating(v *Profile, score float64, day string) {
	if v.BotDay != day {
		v.BotDay = day
		v.BotDelta = 0
	}
	if math.Abs(v.BotDelta) >= 15 {
		return
	}
	old := v.Rating
	updateRating(v, 800, 120, score, .18)
	next := min(15, max(-15, v.BotDelta+v.Rating-old))
	v.Rating = old + next - v.BotDelta
	v.BotDelta = next
}
func ratings(f *frame) {
	if f.Kind == "round_end" {
		for _, p := range f.Players {
			s := f.people[p.ID]
			if s.rated {
				if v := f.profile(p); v != nil {
					v.RatedRounds++
					f.Dirty = true
				}
				s.rated = false
			}
		}
		return
	}
	if f.cmd("rank") {
		if v := f.profile(f.actor); v != nil {
			f.emit("rating", f.actor, args{"rating": math.Round(v.Rating), "deviation": math.Round(v.RD), "placement_remaining": max(0, 15-v.RatedRounds)})
		}
		return
	}
	if f.Kind != "player_death" || !opponents(f.actor, f.other) {
		return
	}
	a, b := f.profile(f.other), f.profile(f.actor)
	ar, ad, br, bd := 800., 120., 800., 120.
	if a != nil {
		ar, ad = a.Rating, a.RD
	}
	if b != nil {
		br, bd = b.Rating, b.RD
	}
	if a != nil && b != nil {
		updateRating(a, br, bd, 1, 1)
		updateRating(b, ar, ad, 0, 1)
	} else if a != nil && f.actor.Bot {
		botRating(a, 1, f.Day)
	} else if b != nil && f.other.Bot {
		botRating(b, 0, f.Day)
	} else {
		return
	}
	if a != nil {
		f.people[f.Other].rated = true
	}
	if b != nil {
		f.people[f.Actor].rated = true
	}
	f.Dirty = true
}
func unlocked(v *Profile) []string {
	list := []string{"none"}
	if v.Defuses >= 25 {
		list = append(list, "defuser")
	}
	if v.Rescues >= 25 {
		list = append(list, "rescuer")
	}
	weapons := []string{}
	for w := range v.Weapons {
		weapons = append(weapons, w)
	}
	sort.Strings(weapons)
	for _, w := range weapons {
		for i, t := range []int{100, 400, 1200} {
			if v.Weapons[w] >= t {
				list = append(list, w+"-"+[]string{"specialist", "expert", "master"}[i])
			}
		}
	}
	return list
}
func titles(f *frame) {
	p := f.actor
	if f.cmd("title") || f.cmd("titles") {
		v := f.profile(p)
		if v == nil {
			return
		}
		choices := unlocked(v)
		if f.Text != "" && slices.Contains(choices, f.Text) {
			v.Title = f.Text
			f.Dirty = true
			f.emit("set_title", p, args{"title": v.Title})
		} else {
			f.emit("title_menu", p, args{"choices": choices})
		}
		return
	}
	if f.Kind == "player_spawn" {
		if v := f.profile(p); v != nil && v.Title != "" {
			f.emit("set_title", p, args{"title": v.Title})
		}
		return
	}
	if f.humans() < 2 {
		return
	}
	switch f.Kind {
	case "player_death":
		if opponents(p, f.other) {
			if v := f.profile(f.other); v != nil {
				v.Kills++
				v.Weapons[weaponName(f.Weapon)]++
				f.Dirty = true
			}
		}
	case "bomb_defused":
		if v := f.profile(p); v != nil {
			v.Defuses++
			f.Dirty = true
		}
	case "hostage_rescued":
		if v := f.profile(p); v != nil {
			v.Rescues++
			f.Dirty = true
		}
	}
}
func connections(f *frame) {
	p := f.actor
	if !p.human() {
		return
	}
	switch f.Kind {
	case "connect":
		f.emit("joined", p, args{"name": p.Name})
		f.profile(p)
	case "disconnect":
		if v := f.profile(p); v != nil {
			v.Played += max(0, f.Time-f.people[p.ID].connected)
			f.Dirty = true
		}
		f.emit("left", p, args{"name": p.Name})
	}
}
