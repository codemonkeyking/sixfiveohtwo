package features_test

import (
	"fmt"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/soundtest"
)

type note struct {
	hz, ms int
}

func (w *world) recordSound() {
	w.sound = &soundtest.Ear{}
	w.machine.SetSound(w.sound)
}

// notes gives voice 1's notes as pitches and lengths at the default clock.
func (w *world) notes() []note {
	var out []note
	for _, n := range w.sound.Notes[0] {
		p, held := int(n.Period), int(n.End-n.Start)
		out = append(out, note{(clock.DefaultHz + p/2) / p, (held*1000 + clock.DefaultHz/2) / clock.DefaultHz})
	}
	return out
}

func (w *world) noteIs(n, hz, ms int) error {
	got := w.notes()
	if n > len(got) {
		return fmt.Errorf("only %d notes", len(got))
	}
	// A note is timed in whole timer ticks, give or take the code around it.
	if g := got[n-1]; g.hz != hz || g.ms < ms-2 || g.ms > ms+2 {
		return fmt.Errorf("note %d is %d Hz for %d ms, want %d Hz for %d ms", n, g.hz, g.ms, hz, ms)
	}
	return nil
}

func (w *world) bothVoicesPlayed() error {
	if n := w.sound.Notes; len(n[0]) == 0 || len(n[1]) == 0 || w.sound.On[0] || w.sound.On[1] {
		return fmt.Errorf("%d and %d notes, left on %v", len(n[0]), len(n[1]), w.sound.On)
	}
	return nil
}

func (w *world) noteCount(n int) error {
	if got := w.notes(); len(got) != n {
		return fmt.Errorf("%d notes, want %d: %v", len(got), n, got)
	}
	if w.sound.On[0] {
		return fmt.Errorf("the tone was left on")
	}
	return nil
}
