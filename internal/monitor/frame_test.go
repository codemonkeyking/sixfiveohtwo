package monitor_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
)

// A frame is reported where a window would repaint: at a BRK, a timer halt
// and a key wait, and not at a slice.
func TestFramesAreReportedWhereAWindowRepaints(t *testing.T) {
	files := map[string]string{
		"bin/brks.asm": "* = $A000\n  BRK\n  BRK\n  RTS\n",
		"bin/naps.asm": halts("3"),
		"bin/long.asm": "* = $A000\n  LDX #0\n  LDY #0\n  LDA #8\n  STA $3000\nlp:\n  INX\n  BNE lp\n  INY\n  BNE lp\n  DEC $3000\n  BNE lp\n  RTS\n",
	}
	count := func(name string) int {
		var frames []uint64
		startOS(t, files, name+"\n", monitor.WithCycleLimit(1<<40),
			monitor.WithFrame(func(c uint64) { frames = append(frames, c) }))
		for i := 1; i < len(frames); i++ {
			if frames[i] < frames[i-1] {
				t.Fatalf("%s: cycles go back: %v", name, frames)
			}
		}
		return len(frames)
	}
	// The limit cuts "long" into many slices; its frames are the key waits
	// for its name, Return and the end of input.
	for name, want := range map[string]int{"long": 6, "brks": 6 + 2, "naps": 6 + 3} {
		if got := count(name); got != want {
			t.Errorf("%s: %d frames, want %d", name, got, want)
		}
	}
}
