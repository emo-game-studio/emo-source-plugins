package main

import (
	"bytes"
	"encoding/json"
	"github.com/emo-game-studio/emo-source-plugins/plugins"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

func TestStreamStoreAndReopen(t *testing.T) {
	path := filepath.Join(t.TempDir(), "players.json")
	g, _ := plugins.New(plugins.Config{})
	roster := []plugins.Player{{ID: 1, Life: 1, Account: "fixture", Alive: true, Team: "CT", Weapon: "usp"}}
	var in, out bytes.Buffer
	enc := json.NewEncoder(&in)
	for i, k := range []string{"map_start", "connect", "command"} {
		enc.Encode(plugins.Event{Seq: int64(i + 1), Kind: k, Map: "de_test", Players: roster, Actor: 1, Command: "silencer"})
	}
	if err := stream(&in, &out, g, path); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out.String(), "set_suppressor") {
		t.Fatal(out.String())
	}
	g, _ = plugins.New(plugins.Config{})
	if err := load(path, &g.Profiles); err != nil {
		t.Fatal(err)
	}
	if !g.Profiles["fixture"].SilencerOff {
		t.Fatal("lost preference")
	}
	stat, _ := os.Stat(path)
	if stat.Mode().Perm() != 0600 {
		t.Fatal(stat.Mode())
	}
}
func TestWatcherRoundRestart(t *testing.T) {
	g, _ := plugins.New(plugins.Config{})
	b := bridge{g: g}
	var s snapshot
	if err := json.Unmarshal([]byte(`{"Round":3,"Tick":200,"Task":"search","Bots":[{"Entity":2,"Life":7,"Team":"T","Alive":false}]}`), &s); err != nil {
		t.Fatal(err)
	}
	if _, err := b.update(s); err != nil {
		t.Fatal(err)
	}
	s.Tick += 405
	a, err := b.update(s)
	if err != nil {
		t.Fatal(err)
	}
	got := false
	for _, v := range a {
		if v.Kind == "respawn" {
			got = v.Life == 7 && v.Player == 2
		}
	}
	if !got {
		t.Fatal(a)
	}
	s.Round = 1
	s.Tick = 1
	s.Bots[0].Life = 1
	s.Bots[0].Alive = true
	if _, err = b.update(s); err != nil {
		t.Fatal(err)
	}
}

func TestPlantedSnapshotWireNames(t *testing.T) {
	var s snapshot
	if err := json.Unmarshal([]byte(`{"round":1,"tick":100,"task":"bomb_planted","fuse_tick":2100,"c4":[10,20,30]}`), &s); err != nil {
		t.Fatal(err)
	}
	g, _ := plugins.New(plugins.Config{})
	b := bridge{g: g}
	actions, err := b.update(s)
	if err != nil {
		t.Fatal(err)
	}
	for _, a := range actions {
		if a.Kind == "c4_hud" && a.Args["seconds"] == 30 {
			return
		}
	}
	t.Fatal(actions)
}
