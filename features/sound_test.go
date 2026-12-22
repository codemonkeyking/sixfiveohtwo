package features_test

import (
	"fmt"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
)

type change struct {
	cycle  uint64
	period uint16
}

type recorder []change

func (r *recorder) Tone(cycle uint64, period uint16) { *r = append(*r, change{cycle, period}) }

type note struct {
	hz, ms int
}

func (w *world) recordSound() {
	w.sound = &recorder{}
	w.machine.SetSound(w.sound)
}

// notes turns the tone changes into pitches and lengths at the default clock.
func (w *world) notes() []note {
	var out []note
	changes := *w.sound
	for i := 0; i+1 < len(changes); i++ {
		if p := int(changes[i].period); p != 0 {
			held := int(changes[i+1].cycle - changes[i].cycle)
			out = append(out, note{(clock.DefaultHz + p/2) / p, (held*1000 + clock.DefaultHz/2) / clock.DefaultHz})
		}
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

func (w *world) noteCount(n int) error {
	if got := w.notes(); len(got) != n {
		return fmt.Errorf("%d notes, want %d: %v", len(got), n, got)
	}
	c := *w.sound
	if c[len(c)-1].period != 0 {
		return fmt.Errorf("the tone was left on")
	}
	return nil
}
