package monitor

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// The monitor puts the cycle count back after a GO. The cycles the GO used
// still count.
func TestCycleLimitCountsOnlyForward(t *testing.T) {
	c := cpu.New()
	c.Cycles = 1000
	h := &Host{CPU: c}
	WithCycleLimit(150)(h)
	for _, step := range []struct {
		cycles uint64
		over   bool
	}{{1000, false}, {1100, false}, {1050, false}, {1099, false}, {1100, true}} {
		c.Cycles = step.cycles
		h.countCycles()
		if h.overLimit() != step.over {
			t.Fatalf("at %d: over %v, elapsed %d", step.cycles, !step.over, h.elapsed)
		}
	}
	if h := (&Host{CPU: c}); h.overLimit() {
		t.Fatal("over without a limit")
	}
}
