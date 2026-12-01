package main

import (
	"encoding/json"
	"errors"
	"fmt"
	"github.com/emo-game-studio/emo-source-plugins/plugins"
	"io"
	"net"
	"os"
	"time"
)

type snapshot struct {
	Round, Tick int
	FuseTick    int `json:"fuse_tick"`
	Task, Error string
	C4          plugins.Vec
	Bots        []struct {
		Entity, Life int
		Team, Task   string
		Alive        bool
		Position     plugins.Vec
	}
	Applied *bool
}

func request(c *net.UnixConn, event any) (snapshot, error) {
	var s snapshot
	data, err := json.Marshal(event)
	if err != nil {
		return s, err
	}
	if err = c.SetDeadline(time.Now().Add(2 * time.Second)); err != nil {
		return s, err
	}
	if _, err = c.Write(data); err != nil {
		return s, err
	}
	var buf [16384]byte
	n, err := c.Read(buf[:])
	if err != nil {
		return s, err
	}
	err = json.Unmarshal(buf[:n], &s)
	if s.Error != "" {
		return s, errors.New(s.Error)
	}
	return s, err
}

type bridge struct {
	g           *plugins.Engine
	previous    map[int]plugins.Player
	round, tick int
	phase       string
	seq         int64
}

func (b *bridge) update(s snapshot) ([]plugins.Action, error) {
	players := make([]plugins.Player, 0, len(s.Bots))
	seen := map[int]plugins.Player{}
	for _, bot := range s.Bots {
		p := plugins.Player{ID: bot.Entity, Life: bot.Life, Bot: true, Team: bot.Team, Position: bot.Position, Alive: bot.Alive, Task: bot.Task}
		players = append(players, p)
		seen[p.ID] = p
	}
	var actions []plugins.Action
	push := func(kind string, id int) error {
		b.seq++
		e := plugins.Event{Seq: b.seq, Time: float64(s.Tick) * .015, Kind: kind, Map: "de_dust2", Round: s.Round, Players: players, Actor: id}
		if kind == "bomb_planted" {
			e.Position = s.C4
			e.Seconds = float64(s.FuseTick-s.Tick) * .015
		}
		a, err := b.g.Handle(e)
		actions = append(actions, a...)
		return err
	}
	if b.previous == nil || s.Tick < b.tick || s.Round < b.round {
		if err := push("map_start", 0); err != nil {
			return nil, err
		}
		b.round = 0
		b.phase = ""
		b.previous = nil
	}
	if s.Round != b.round {
		if err := push("round_start", 0); err != nil {
			return nil, err
		}
		b.phase = ""
	}
	if s.Task != b.phase {
		kind := map[string]string{"bomb_planted": "bomb_planted", "round_over": "round_end"}[s.Task]
		if kind != "" {
			if err := push(kind, 0); err != nil {
				return nil, err
			}
		}
	}
	for _, p := range players {
		old, ok := b.previous[p.ID]
		if ok && old.Life == p.Life && old.Alive == p.Alive && s.Round == b.round {
			continue
		}
		kind := "player_death"
		if p.Alive {
			kind = "player_spawn"
		}
		if err := push(kind, p.ID); err != nil {
			return nil, err
		}
	}
	if err := push("tick", 0); err != nil {
		return nil, err
	}
	b.previous = seen
	b.round = s.Round
	b.tick = s.Tick
	b.phase = s.Task
	return actions, nil
}
func watch(g *plugins.Engine, out io.Writer) error {
	local := &net.UnixAddr{Name: fmt.Sprintf("@emo-source-%d-%d", os.Getpid(), time.Now().UnixNano()), Net: "unixgram"}
	c, err := net.DialUnix("unixgram", local, &net.UnixAddr{Name: "@css-arm64-bot-events", Net: "unixgram"})
	if err != nil {
		return err
	}
	defer c.Close()
	b := bridge{g: g}
	enc := json.NewEncoder(out)
	timer := time.NewTicker(100 * time.Millisecond)
	defer timer.Stop()
	for {
		s, err := request(c, map[string]string{"event": "status"})
		if err != nil {
			return err
		}
		actions, err := b.update(s)
		if err != nil {
			return err
		}
		for _, a := range actions {
			if a.Kind == "respawn" {
				ack, err := request(c, map[string]any{"event": "respawn", "entity": a.Player, "round": s.Round, "expected_life": a.Life})
				if err != nil {
					return err
				}
				if err = enc.Encode(map[string]any{"action": a, "applied": ack.Applied}); err != nil {
					return err
				}
			} else if a.Kind == "observation" || a.Kind == "c4_hud" {
				if err := enc.Encode(a); err != nil {
					return err
				}
			}
		}
		<-timer.C
	}
}
