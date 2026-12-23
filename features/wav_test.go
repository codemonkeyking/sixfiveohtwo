package features_test

import (
	"fmt"
	"math"
	"os"
	"path/filepath"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/soundtest"
)

// track is what a run sounds like.
type track struct {
	*sound.Renderer
	samples []int16
}

func (r *track) WriteSamples(s []int16) error {
	r.samples = append(r.samples, s...)
	return nil
}

func (w *world) toneFile(name string, hz, ms int) error {
	wav := soundtest.WAV{Rate: 22050}.Tone(float64(hz), 0.5, 22050*ms/1000)
	return os.WriteFile(filepath.Join(w.fileDir, name), wav.Bytes(), 0o644)
}

func (w *world) recordSamples() error {
	w.track = &track{}
	w.track.Renderer = sound.NewRenderer(clock.DefaultHz, w.machine.CPU.Cycles, w.track)
	w.machine.SetSound(w.track)
	return nil
}

func (w *world) recorded() []int16 {
	w.track.Advance(w.machine.CPU.Cycles)
	return w.track.samples
}

// heard checks that a frequency sounds for a time, in pieces of 10 ms.
func (w *world) heard(hz, ms int) error {
	const piece = sound.Rate / 100
	samples, n := w.recorded(), 0
	for ; len(samples) >= piece; samples = samples[piece:] {
		var re, im float64
		for i, v := range samples[:piece] {
			sin, cos := math.Sincos(2 * math.Pi * float64(hz) * float64(i) / sound.Rate)
			re, im = re+float64(v)*cos, im+float64(v)*sin
		}
		if 2*math.Hypot(re, im)/piece > 2000 {
			n++
		}
	}
	if got := n * 10; got < ms-20 || got > ms+20 {
		return fmt.Errorf("%d Hz is heard for %d ms, want %d", hz, got, ms)
	}
	return nil
}

func (w *world) stopped(ms int) error {
	samples := w.recorded()
	last := 0
	for i, v := range samples {
		if v != 0 {
			last = i
		}
	}
	if got := last * 1000 / sound.Rate; got > ms {
		return fmt.Errorf("sounds for %d ms", got)
	}
	return nil
}

// recording checks whether a .wav file plays.
func (w *world) recording(state string) error {
	if busy := cpu.Load(w.machine.CPU, computer.SMPCtl)&0x80 != 0; busy != (state == "playing") {
		return fmt.Errorf("a recording plays: %v", busy)
	}
	return nil
}
