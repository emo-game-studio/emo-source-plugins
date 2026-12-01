package plugins

import (
	"fmt"
	"testing"
)

// Use an idle HUD tick so allocations from the shared event path are visible.
func BenchmarkIdleHUD(b *testing.B) {
	for _, size := range []int{5, 32} {
		b.Run(fmt.Sprintf("roster-%d", size), func(b *testing.B) {
			g, err := New(Config{Only: []string{"emo-hud"}})
			if err != nil {
				b.Fatal(err)
			}
			e := Event{Kind: "map_start", Map: "de_dust2", Seq: 1}
			for i := 0; i < size; i++ {
				e.Players = append(e.Players, Player{ID: i + 1, Life: 1, Alive: true, Team: "CT"})
			}
			if _, err := g.Handle(e); err != nil {
				b.Fatal(err)
			}
			e.Kind = "tick"
			b.ReportAllocs()
			b.ResetTimer()
			for i := 0; i < b.N; i++ {
				e.Seq++
				if _, err := g.Handle(e); err != nil {
					b.Fatal(err)
				}
			}
		})
	}
}
