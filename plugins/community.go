package plugins

import (
	"math"
	"strings"
)

func announce(f *frame) {
	tips := []string{"Use !guns to choose your next loadout.", "Use !rank to check your rating.", "Use !rtv to request a map vote."}
	if f.cmd("commands") {
		f.tell(f.actor, "!guns  !rank  !title  !rtv  !party  !silencer")
		return
	}
	if f.Kind == "tick" && f.Time >= f.nextTip {
		f.nextTip = f.Time + 90
		f.tell(Player{}, tips[f.tip%len(tips)])
		f.tip++
	}
}
func community(f *frame) {
	if f.Config.Invite == "" {
		return
	}
	if f.cmd("discord") {
		f.tell(f.actor, f.Config.Invite)
	}
	if f.Kind == "tick" && f.Time >= f.nextPromo {
		f.nextPromo = f.Time + 180
		f.tell(Player{}, f.Config.Invite)
	}
}
func hud(f *frame) {
	switch f.Kind {
	case "player_hurt":
		if f.other.human() {
			f.emit("damage_hud", f.other, args{"damage": f.Damage, "remaining_hp": f.actor.HP})
		}
	case "round_end":
		f.emit("round_hud", Player{}, args{"winner": f.Winner})
	case "bomb_begindefuse", "bomb_abortdefuse", "bomb_defused", "bomb_exploded", "hostage_rescued":
		f.emit("objective_hud", Player{}, args{"event": f.Kind})
	case "tick":
		if f.planted && f.fuse > f.Time {
			s := int(math.Ceil(f.fuse - f.Time))
			if s != f.lastCountdown {
				f.lastCountdown = s
				f.emit("c4_hud", Player{}, args{"seconds": s})
			}
		}
	}
}
func privateChat(f *frame) {
	if f.Kind == "owner_reply" {
		p := f.actor
		if p.human() && p.Owner {
			state := f.people[p.ID]
			if state.inboxUntil > f.Time && len(f.Text) <= 4096 {
				state.inboxUntil = 0
				f.emit("private_reply", p, args{"message": f.Text})
			}
		}
		return
	}
	if !f.cmd("private") && !f.cmd("codex") {
		return
	}
	f.emit("consume_command", f.actor, nil)
	if !f.actor.human() || !f.actor.Owner {
		return
	}
	msg := strings.TrimSpace(f.Text)
	s := f.people[f.Actor]
	if msg == "" || msg == "status" {
		f.emit("private_status", f.actor, args{"pending": s.inboxUntil > f.Time})
		return
	}
	if msg == "cancel" {
		s.inboxUntil = 0
		f.emit("cancel_owner_request", f.actor, nil)
		return
	}
	if msg != "" && len(msg) <= 1024 {
		s.inboxUntil = f.Time + 1800
		f.emit("owner_inbox", f.actor, args{"message": msg, "expires": f.Time + 1800})
	}
}
func party(f *frame) {
	if f.cmd("party") && f.actor.human() {
		s := f.people[f.Actor]
		if s.partyAfter <= f.Time {
			s.partyAfter = f.Time + 60
			f.emit("party_request", f.actor, args{"map": f.mapName, "humans": f.humans()})
		}
	}
	if f.cmd("snapshot") && f.actor.Admin {
		f.emit("server_snapshot", f.actor, args{"humans": f.humans(), "players": len(f.Players), "map": f.mapName, "round": f.round})
	}
}
func observer(f *frame) {
	switch f.Kind {
	case "round_start", "round_end", "player_spawn", "player_death", "bomb_planted", "bomb_defused", "bomb_exploded", "player_team", "disconnect":
		f.emit("observation", Player{}, args{"event": f.Kind, "round": f.round, "players": len(f.Players), "subject": f.Actor})
	}
}
