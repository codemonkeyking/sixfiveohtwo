package sound_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

const (
	run8    = sound.SampleRun
	run16   = sound.SampleRun | sound.Sample16
	cd      = sound.SampleRun | sound.Sample16 | sound.SampleStereo
	hundred = 100 * sound.PeriodOne // 100 cycles a sample
)

// at checks what is left at a cycle.
func at(t *testing.T, line *sound.Timeline, cycle uint64, left uint64, busy bool) {
	t.Helper()
	if l, b := line.Left(cycle), line.Busy(cycle); l != left || b != busy {
		t.Fatalf("cycle %d: %d bytes left, busy %v; want %d, %v", cycle, l, b, left, busy)
	}
}

func timeline(control byte, period uint16, bytes uint64) *sound.Timeline {
	l := &sound.Timeline{}
	l.Set(0, control, period)
	l.Add(0, bytes)
	return l
}

func TestTimelineTakesASampleEachPeriod(t *testing.T) {
	for name, c := range map[string]struct {
		control byte
		size    uint64
	}{
		"8-bit": {run8, 1}, "16-bit": {run16, 2}, "stereo": {run8 | sound.SampleStereo, 2}, "16-bit stereo": {cd, 4},
	} {
		t.Run(name, func(t *testing.T) {
			l := timeline(c.control, hundred, 10*c.size)
			at(t, l, 0, 10*c.size, true)
			at(t, l, 99, 10*c.size, true)
			at(t, l, 100, 9*c.size, true)
			at(t, l, 999, c.size, true)
			at(t, l, 1000, 0, false)
			at(t, l, 5000, 0, false)
		})
	}
}

func TestTimelineCountsPartsOfACycle(t *testing.T) {
	l := timeline(run8, 0x5cc8, 1000) // 92.78125 cycles
	at(t, l, 92_682, 2, true)
	at(t, l, 92_781, 1, true)
	at(t, l, 92_782, 0, false)
	// Looking often changes nothing.
	l = timeline(run8, 0x5cc8, 1000)
	for c := range uint64(92_782) {
		if !l.Busy(c) {
			t.Fatalf("over at %d", c)
		}
	}
	at(t, l, 92_782, 0, false)
}

func TestTimelineHolds(t *testing.T) {
	l := timeline(run8, hundred, 10)
	l.Set(250, 0, hundred)
	at(t, l, 9000, 8, true)
	l.Set(9000, run8, hundred)
	at(t, l, 9049, 8, true) // half of the third sample was heard
	at(t, l, 9050, 7, true)
	l.Set(9050, run8, 0)
	at(t, l, 20000, 7, true)
	l.Set(20000, run8, 10*sound.PeriodOne)
	at(t, l, 20070, 0, false)
}

func TestTimelineNewPeriodKeepsThePlaceInTheSample(t *testing.T) {
	l := timeline(run8, hundred, 10)
	l.Set(150, run8, 2*hundred)
	at(t, l, 299, 9, true)
	at(t, l, 300, 8, true)
	// A period shorter than what was heard ends the sample at once.
	l.Set(450, run8, hundred)
	at(t, l, 451, 7, true)
}

func TestTimelineLateBlockStartsWhenItComes(t *testing.T) {
	l := timeline(run8, hundred, 10)
	l.Add(11_037, 2)
	at(t, l, 11_136, 2, true)
	at(t, l, 11_137, 1, true)
	at(t, l, 11_237, 0, false)
}

func TestTimelineBlockInTimeLeavesNoGap(t *testing.T) {
	l := timeline(run8, hundred, 2)
	l.Add(199, 2)
	at(t, l, 399, 1, true)
	at(t, l, 400, 0, false)
}

func TestTimelineJoinsASplitSample(t *testing.T) {
	l := timeline(cd, hundred, 6)
	at(t, l, 99, 6, true)
	at(t, l, 100, 2, false) // half a sample waits for the rest
	l.Add(500, 2)
	at(t, l, 599, 4, true)
	at(t, l, 600, 0, false)
}

func TestTimelineFile(t *testing.T) {
	l := timeline(run8, hundred, 50)
	l.File(130, 7)
	if !l.Playing(130) {
		t.Fatal("no file")
	}
	at(t, l, 130, 0, true) // a file's bytes are not the program's
	at(t, l, 829, 0, true)
	at(t, l, 830, 0, false)
	if l.Playing(830) {
		t.Fatal("the file is not over")
	}
	l.Add(900, 1)
	at(t, l, 999, 1, true)
	// An odd byte at the end of a file is dropped with it.
	l = timeline(run16, hundred, 0)
	l.File(0, 5)
	at(t, l, 200, 0, false)
	l.Add(300, 2)
	at(t, l, 399, 2, true)
	l.Clear(399)
	at(t, l, 399, 0, false)
	// An empty file is over at once.
	l.File(400, 0)
	if at(t, l, 400, 0, false); l.Playing(400) {
		t.Fatal("an empty file plays")
	}
}

func TestTimelineBackwardsCyclePassesNoTime(t *testing.T) {
	l := timeline(run8, hundred, 10)
	at(t, l, 1_000_050, 0, false)
	l.Add(1_000_050, 10)
	at(t, l, 1_000_100, 10, true)
	at(t, l, 20, 10, true) // the monitor restored the operator's count
	at(t, l, 69, 10, true)
	at(t, l, 70, 9, true)
}
