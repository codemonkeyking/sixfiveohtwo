package sound_test

import (
	"errors"
	"slices"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

type buffer struct {
	samples []int16
	err     error
}

func (b *buffer) WriteSamples(s []int16) error {
	b.samples = append(b.samples, s...)
	return b.err
}

// A clock of one cycle per sample keeps positions easy to read.
func plain() (*sound.Renderer, *buffer) {
	b := &buffer{}
	return sound.NewRenderer(sound.Rate, 0, b), b
}

func TestSilenceFollowsCycles(t *testing.T) {
	b := &buffer{}
	r := sound.NewRenderer(1_023_000, 500, b)
	r.Advance(500 + 1_023_000)
	if len(b.samples) != sound.Rate {
		t.Fatalf("%d samples for one second", len(b.samples))
	}
	for _, s := range b.samples {
		if s != 0 {
			t.Fatal("noise in silence")
		}
	}
}

func TestSquareWaveIs440Hz(t *testing.T) {
	b := &buffer{}
	r := sound.NewRenderer(1_023_000, 0, b)
	r.Tone(0, 0, 2325)
	r.Advance(1_023_000)
	rises := 0
	for i, s := range b.samples {
		if s != sound.Amplitude && s != -sound.Amplitude {
			t.Fatalf("sample %d is %d", i, s)
		}
		if s > 0 && (i == 0 || b.samples[i-1] < 0) {
			rises++
		}
	}
	if len(b.samples) != sound.Rate || rises != 440 {
		t.Fatalf("%d samples, %d waves", len(b.samples), rises)
	}
}

func TestChangesMidStream(t *testing.T) {
	r, b := plain()
	r.Advance(3)
	r.Tone(3, 0, 4)
	r.Tone(9, 0, 0)
	r.Advance(11)
	const a = sound.Amplitude
	want := []int16{0, 0, 0, a, a, -a, -a, a, a, 0, 0}
	if len(b.samples) != len(want) {
		t.Fatalf("%v", b.samples)
	}
	for i := range want {
		if b.samples[i] != want[i] {
			t.Fatalf("%v, want %v", b.samples, want)
		}
	}
}

func TestSplitAdvancesLoseNothing(t *testing.T) {
	b := &buffer{}
	r := sound.NewRenderer(1_023_000, 0, b)
	for c := uint64(0); c <= 1_023_000; c += 1000 {
		r.Advance(c)
	}
	r.Advance(1_023_000)
	if len(b.samples) != sound.Rate {
		t.Fatalf("%d samples", len(b.samples))
	}
}

func TestBackwardsCycleMovesTheBase(t *testing.T) {
	r, b := plain()
	r.Advance(10)
	r.Advance(2) // the monitor restored the operator's count
	if len(b.samples) != 10 {
		t.Fatalf("%d after going back", len(b.samples))
	}
	r.Advance(5)
	if len(b.samples) != 13 {
		t.Fatalf("%d", len(b.samples))
	}
	r.Rebase(100)
	r.Advance(101)
	if len(b.samples) != 14 {
		t.Fatalf("%d after rebase", len(b.samples))
	}
}

func TestEveryOutputHearsAndFirstErrorIsKept(t *testing.T) {
	bad := &buffer{err: errors.New("full")}
	good := &buffer{}
	r := sound.NewRenderer(sound.Rate, 0, bad, good)
	r.Advance(10000)
	r.Advance(20000)
	if len(good.samples) != 20000 {
		t.Fatalf("%d", len(good.samples))
	}
	if r.Err() == nil || r.Err().Error() != "full" {
		t.Fatalf("%v", r.Err())
	}
}

func TestNoOutputCostsNothing(t *testing.T) {
	r := sound.NewRenderer(1_023_000, 0)
	r.Tone(0, 0, 100)
	r.Advance(1 << 62) // would never finish if samples were made
	if r.Err() != nil {
		t.Fatal(r.Err())
	}
}

func TestTwoVoicesAdd(t *testing.T) {
	play := func(one, two uint16) []int16 {
		b := &buffer{}
		r := sound.NewRenderer(1_023_000, 0, b)
		r.Tone(0, 0, one)
		r.Tone(777, 1, two)
		r.Advance(100_000)
		return b.samples
	}
	first, second, both := play(2325, 0), play(0, 1845), play(2325, 1845)
	for i := range both {
		if both[i] != first[i]+second[i] {
			t.Fatalf("sample %d is %d, want %d + %d", i, both[i], first[i], second[i])
		}
	}
}

func TestStoppingOneVoiceLeavesTheOther(t *testing.T) {
	r, b := plain()
	r.Tone(0, 0, 4)
	r.Tone(1, 1, 4)
	r.Tone(6, 0, 0)
	r.Advance(9)
	const a = sound.Amplitude
	if want := []int16{a, 2 * a, 0, -2 * a, 0, 2 * a, a, -a, -a}; !slices.Equal(b.samples, want) {
		t.Fatalf("%v, want %v", b.samples, want)
	}
}

func TestRebaseKeepsBothVoices(t *testing.T) {
	r, b := plain()
	r.Tone(5, 0, 4)
	r.Tone(6, 1, 4)
	b.samples = nil
	r.Rebase(2)
	r.Advance(6)
	const a = sound.Amplitude
	if want := []int16{2 * a, 2 * a, -2 * a, -2 * a}; !slices.Equal(b.samples, want) {
		t.Fatalf("%v, want %v", b.samples, want)
	}
}
