package soundtest_test

import (
	"slices"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/soundtest"
)

func TestEarHearsNotes(t *testing.T) {
	var e soundtest.Ear
	period := func(cycle uint64, slot uint8, p uint16) {
		e.Store(cycle, slot+sound.RegPeriod, byte(p))
		e.Store(cycle, slot+sound.RegPeriodH, byte(p>>8))
	}
	e.Store(0, sound.RegControl, sound.Pulse|sound.Gate) // no period yet
	if e.On[0] {
		t.Fatal("on without a period")
	}
	e.Store(1, sound.RegControl, 0)
	period(5, 0, 2325)
	e.Store(10, sound.RegControl, sound.Pulse|sound.Gate)
	e.Store(20, sound.RegControl, sound.Pulse|sound.Gate) // no edge
	period(25, 0x20, 500)
	e.Store(30, 0x20, sound.Noise|sound.Gate)
	e.Store(40, sound.RegControl, sound.Pulse)
	e.Store(46, sound.RegControl, sound.Pulse|sound.Gate) // the note again
	if !e.On[0] || e.On[1] || !e.On[2] {
		t.Fatalf("on %v", e.On)
	}
	e.Store(50, sound.RegControl, sound.Gate) // no waveform
	e.Reset(60)
	want := [3][]soundtest.Note{{{Start: 10, End: 40, Period: 2325}, {Start: 46, End: 50, Period: 2325}}, nil, {{Start: 30, End: 60, Period: 500}}}
	for i := range want {
		if !slices.Equal(e.Notes[i], want[i]) || e.On[i] {
			t.Fatalf("voice %d: %v on %v, want %v", i+1, e.Notes[i], e.On[i], want[i])
		}
	}
	// The registers were reset too, so a gate alone is no note.
	e.Store(70, sound.RegControl, sound.Pulse|sound.Gate)
	if e.On[0] {
		t.Fatal("the reset kept the period")
	}
}
