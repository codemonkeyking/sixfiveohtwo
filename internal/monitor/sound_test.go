package monitor_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
)

// A slice renders sound but must not pace: programs that never stop run as
// fast as before.
func TestSliceAdvancesSoundWithoutPacing(t *testing.T) {
	hooks := &countHooks{breakAfter: 3}
	var slices []uint64
	s := newOS(t, map[string]string{"bin/spin.asm": "* = $A000\nspin:\n  JMP spin\n"},
		monitor.WithRunHooks(hooks), monitor.WithSoundAdvance(func(c uint64) { slices = append(slices, c) }))
	s.enter("spin")
	if len(slices) < 2 || slices[len(slices)-1] <= slices[0] {
		t.Fatalf("advances %v", slices)
	}
	if hooks.syncs != 0 {
		t.Fatalf("%d paces", hooks.syncs)
	}
}
