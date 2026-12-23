package rom_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/rom"
)

// romFree reports which bytes of $D000-$FFFF no image writes.
func romFree(t *testing.T) []bool {
	t.Helper()
	kernal, _ := rom.Kernal()
	monitor, _ := rom.Monitor()
	shell, _ := rom.Shell()
	ext, _ := rom.MonExt()
	free := make([]bool, 0x10000)
	for i := range free {
		free[i] = true
	}
	for _, src := range []string{kernal, monitor, shell, ext} {
		for addr, used := range usedBytes(t, src) {
			if used {
				free[addr] = false
			}
		}
	}
	return free
}

// freeIn counts the free bytes from lo up to hi, both included.
func freeIn(free []bool, lo, hi int) int {
	n := 0
	for a := lo; a <= hi; a++ {
		if free[a] {
			n++
		}
	}
	return n
}

// TestFreeROMDoesNotShrink pins the free ROM left after ADR 0110: the whole
// of $D000-$FFFF, and the two windows that are nearly full, the monitor
// extension's $D000-$D8FF and the shell's $D900-$E7FF.
func TestFreeROMDoesNotShrink(t *testing.T) {
	free := romFree(t)
	for _, w := range []struct {
		name   string
		lo, hi int
		min    int
	}{
		{"ROM", 0xd000, 0xffff, 867}, // 24 for the beep, ADR 0114; 471 for block copy and print, ADR 0116; 1449 for the shapes, ADR 0118; 385 for the sprites, ADR 0119; 518 for turning them, ADR 0120; 358 for WAVPLAY and 2 for a fix to UDIV, ADR 0122; 21 for MP3 files, ADR 0126
		{"monitor extension window", 0xd000, 0xd8ff, 144},
		{"shell window", 0xd900, 0xe7ff, 75},  // the kernal's shapes and block entries take $DFD0-$E7F6
		{"loader window", 0xe9c2, 0xedff, 87}, // WAVPLAY's helpers and entries end at $EA78, and the kernal's sprites and turning take $EA79-$EDFF
	} {
		got := freeIn(free, w.lo, w.hi)
		t.Logf("%s: %d free", w.name, got)
		if got < w.min {
			t.Errorf("%s: %d free, want at least %d", w.name, got, w.min)
		}
	}
}
