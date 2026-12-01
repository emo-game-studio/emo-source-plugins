// emo-source runs trusted local host events through the EMO Source plugin library.
package main

import (
	"bufio"
	"encoding/json"
	"errors"
	"flag"
	"fmt"
	"github.com/emo-game-studio/emo-source-plugins/plugins"
	"io"
	"os"
	"path/filepath"
)

func load(file string, dst any) error {
	data, err := os.ReadFile(file)
	if err != nil {
		return err
	}
	return json.Unmarshal(data, dst)
}
func save(file string, data any) error {
	tmp, err := os.CreateTemp(filepath.Dir(file), ".emo-profiles-*")
	if err != nil {
		return err
	}
	defer os.Remove(tmp.Name())
	if err = json.NewEncoder(tmp).Encode(data); err == nil {
		err = tmp.Sync()
	}
	closeErr := tmp.Close()
	if err != nil {
		return err
	}
	if closeErr != nil {
		return closeErr
	}
	return os.Rename(tmp.Name(), file)
}
func stream(in io.Reader, out io.Writer, g *plugins.Engine, file string) error {
	scan := bufio.NewScanner(in)
	scan.Buffer(make([]byte, 4096), 1024*1024)
	enc := json.NewEncoder(out)
	for scan.Scan() {
		var ev plugins.Event
		var actions []plugins.Action
		err := json.Unmarshal(scan.Bytes(), &ev)
		if err == nil {
			actions, err = g.Handle(ev)
		}
		if err != nil {
			if err = enc.Encode(map[string]any{"error": err.Error(), "seq": ev.Seq}); err != nil {
				return err
			}
			continue
		}
		if file != "" && g.Dirty {
			if err = save(file, g.Profiles); err != nil {
				return err
			}
			g.Dirty = false
		}
		if actions == nil {
			actions = []plugins.Action{}
		}
		if err = enc.Encode(map[string]any{"seq": ev.Seq, "actions": actions}); err != nil {
			return err
		}
	}
	return scan.Err()
}
func run() error {
	if len(os.Args) < 2 {
		return errors.New("expected catalog, run, or watch-bots")
	}
	if os.Args[1] == "catalog" {
		return json.NewEncoder(os.Stdout).Encode(plugins.Catalog())
	}
	fs := flag.NewFlagSet(os.Args[1], flag.ContinueOnError)
	conf := fs.String("config", "", "plugin configuration JSON")
	profiles := fs.String("profiles", "", "optional profile store, one writer per file")
	if err := fs.Parse(os.Args[2:]); err != nil {
		return err
	}
	var cfg plugins.Config
	if *conf != "" {
		if err := load(*conf, &cfg); err != nil {
			return err
		}
	}
	g, err := plugins.New(cfg)
	if err != nil {
		return err
	}
	switch os.Args[1] {
	case "watch-bots":
		return watch(g, os.Stdout)
	case "run":
		if *profiles != "" {
			err := load(*profiles, &g.Profiles)
			if err != nil && !os.IsNotExist(err) {
				return err
			}
			if g.Profiles == nil {
				return errors.New("invalid profiles file")
			}
		}
		return stream(os.Stdin, os.Stdout, g, *profiles)
	default:
		return errors.New("unknown command")
	}
}
func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
