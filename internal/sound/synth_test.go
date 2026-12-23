package sound_test

import (
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"math"
	"slices"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

const (
	hz    = 1_023_000
	ms    = hz / 1000
	a4    = 2325 // period of 440 Hz
	full  = sound.Amplitude
	pulse = sound.Pulse | sound.Gate
)

// synth is a device that a test plays.
type synth struct {
	*sound.Renderer
	out *buffer
	now uint64
}

func newSynth() *synth { return newSynthAt(hz) }

func newSynthAt(rate int) *synth {
	b := &buffer{}
	return &synth{Renderer: sound.NewRenderer(rate, 0, b), out: b}
}

func (s *synth) set(reg uint8, value byte) { s.Store(s.now, reg, value) }

func (s *synth) word(reg uint8, value int) {
	s.set(reg, byte(value))
	s.set(reg+1, byte(value>>8))
}

func slot(voice int) uint8 { return uint8(voice * sound.VoiceStride) }

// play starts a voice.
func (s *synth) play(voice, period int, control byte) {
	s.word(slot(voice)+sound.RegPeriod, period)
	s.set(slot(voice)+sound.RegControl, control)
}

// run returns the samples of the next cycles.
func (s *synth) run(cycles int) []int16 {
	s.out.samples = nil
	s.now += uint64(cycles)
	s.Advance(s.now)
	return s.out.samples
}

// amplitude is how strong a frequency is in samples.
func amplitude(samples []int16, freq float64) float64 {
	var re, im float64
	for i, v := range samples {
		sin, cos := math.Sincos(2 * math.Pi * freq * float64(i) / sound.Rate)
		re += float64(v) * cos
		im += float64(v) * sin
	}
	return 2 * math.Hypot(re, im) / float64(len(samples))
}

func peak(samples []int16) int {
	top := 0
	for _, v := range samples {
		top = max(top, int(v), -int(v))
	}
	return top
}

func rises(samples []int16) int {
	n := 0
	for i := 1; i < len(samples); i++ {
		if samples[i-1] <= 0 && samples[i] > 0 {
			n++
		}
	}
	return n
}

func close2(got, want, slack float64) bool { return math.Abs(got-want) <= slack }

func TestAPeriodAndAControlStoreAreEnough(t *testing.T) {
	s := newSynth()
	s.play(0, a4, pulse)
	s.run(100 * ms)
	got := s.run(hz)
	if n := rises(got); n < 439 || n > 441 || !close2(float64(peak(got)), full, 40) {
		t.Fatalf("%d waves, peak %d", n, peak(got))
	}
	high := 0
	for _, v := range got {
		if v > 0 {
			high++
		}
	}
	if !close2(float64(high)/float64(len(got)), 0.5, 0.01) {
		t.Fatalf("high for %d of %d", high, len(got))
	}
}

// A slow wave shows its shape.
func TestWaveShapes(t *testing.T) {
	const period = 40000 // about 1724 samples
	wave := func(control byte) func(share float64) float64 {
		s := newSynth()
		s.set(sound.RegDuty, 0x40)
		s.play(0, period, control|sound.Test)
		s.run(20 * ms) // the envelope reaches the top while the wave is held
		s.set(sound.RegControl, control)
		got := s.run(period)
		return func(share float64) float64 { return float64(got[int(share*float64(len(got)))]) / full }
	}
	for name, c := range map[string]struct {
		control byte
		at      map[float64]float64
	}{
		"triangle": {sound.Triangle | sound.Gate, map[float64]float64{0.01: -0.96, 0.25: 0, 0.5: 1, 0.75: 0, 0.99: -0.96}},
		"sawtooth": {sound.Sawtooth | sound.Gate, map[float64]float64{0.01: -0.98, 0.25: -0.5, 0.5: 0, 0.99: 0.98}},
		"pulse":    {pulse, map[float64]float64{0.01: 1, 0.24: 1, 0.26: -1, 0.99: -1}},
		// Both together: the sawtooth while the pulse is high.
		"saw and pulse": {pulse | sound.Sawtooth, map[float64]float64{0.2: -0.6, 0.26: -1, 0.9: -1}},
		"none":          {sound.Gate, map[float64]float64{0.1: 0, 0.6: 0}},
	} {
		at := wave(c.control)
		for share, want := range c.at {
			if got := at(share); !close2(got, want, 0.02) {
				t.Errorf("%s at %.2f is %.3f, want %.3f", name, share, got, want)
			}
		}
	}
}

func TestNoiseIsLoudWideAndRepeats(t *testing.T) {
	record := func() []int16 {
		s := newSynth()
		s.play(0, 1000, sound.Noise|sound.Gate)
		s.run(20 * ms)
		return slices.Clone(s.run(hz))
	}
	got := record()
	if !slices.Equal(got, record()) {
		t.Fatal("not repeatable")
	}
	if peak(got) < full*3/4 {
		t.Fatalf("peak %d", peak(got))
	}
	// No one frequency stands out.
	for _, f := range []float64{500, 1023, 2046, 4092} {
		if a := amplitude(got, f); a > full/10 {
			t.Fatalf("%.0f Hz at %.0f", f, a)
		}
	}
	// 16 levels a wave: 62.5 cycles, 2.7 samples each.
	changes := 0
	for i := 1; i < len(got); i++ {
		if got[i] != got[i-1] {
			changes++
		}
	}
	if changes < 15000 {
		t.Fatalf("%d changes in a second", changes)
	}
}

func TestShortPeriodsAreSilent(t *testing.T) {
	for _, period := range []int{0, 1} {
		s := newSynth()
		s.play(0, period, pulse)
		if got := s.run(100 * ms); peak(got) != 0 {
			t.Fatalf("period %d sounds at %d", period, peak(got))
		}
	}
	s := newSynth()
	s.play(0, 2, sound.Noise|sound.Gate) // the fastest there is
	if s.run(100 * ms); s.Err() != nil {
		t.Fatal(s.Err())
	}
}

// A new period goes on from where the wave is.
func TestPeriodChangeKeepsTheWave(t *testing.T) {
	s := newSynth()
	s.play(0, 40000, sound.Triangle|sound.Gate)
	before := s.run(15_000)
	from := before[len(before)-1]
	s.word(sound.RegPeriod, 20000)
	after := s.run(5_000)
	if d := int(after[0]) - int(from); d < 0 || d > 60 {
		t.Fatalf("jumped from %d to %d", from, after[0])
	}
	// 15000/40000 of the wave, then 5000/20000: at 0.625 the triangle has
	// come down to a half of its height.
	if got := float64(after[len(after)-1]) / full; !close2(got, 0.5, 0.02) {
		t.Fatalf("ends at %.3f", got)
	}
}

// level holds a wave high, so that samples show the envelope alone: a pulse
// under the test bit stays at its start.
func level(s *synth, control byte) { s.play(0, a4, control|sound.Pulse|sound.Test) }

// until counts the cycles until the envelope passes the test.
func (s *synth) until(t *testing.T, limit int, ok func(int16) bool) int {
	t.Helper()
	from := s.now
	for s.now-from < uint64(limit) {
		if got := s.run(ms / 10); len(got) > 0 && ok(got[len(got)-1]) {
			return int(s.now - from)
		}
	}
	t.Fatalf("not within %d ms", limit/ms)
	return 0
}

var attackMS = [16]float64{2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800, 1000, 3000, 5000, 8000}

func TestEnvelopeTimes(t *testing.T) {
	top := func(v int16) bool { return int(v) >= full-10 }
	silent := func(v int16) bool { return v == 0 }
	for i, want := range attackMS {
		t.Run("", func(t *testing.T) {
			t.Parallel()
			near := func(what string, cycles int, want float64) {
				t.Helper()
				if got := float64(cycles) / ms; !close2(got, want, want*0.05+0.2) {
					t.Errorf("%s %d takes %.1f ms, want %.1f", what, i, got, want)
				}
			}
			s := newSynth()
			s.set(sound.RegAttack, byte(i<<4))
			s.set(sound.RegSustain, 0xf0|byte(i))
			level(s, sound.Gate)
			near("attack", s.until(t, int(want*2*ms), top), want)
			s.run(10 * ms) // it holds at full sustain
			level(s, 0)
			near("release", s.until(t, int(want*4*ms), silent), 3*want)

			s = newSynth()
			s.set(sound.RegAttack, byte(i))
			s.set(sound.RegSustain, 0)
			level(s, sound.Gate)
			s.run(2 * ms) // the attack
			near("decay", s.until(t, int(want*4*ms), silent), 3*want)
		})
	}
}

func TestSustainLevels(t *testing.T) {
	for i := range 16 {
		s := newSynth()
		s.set(sound.RegSustain, byte(i<<4))
		level(s, sound.Gate)
		s.run(50 * ms)
		got := s.run(50 * ms)
		if want := float64(i) / 15 * full; !close2(float64(got[0]), want, 5) || got[0] != got[len(got)-1] {
			t.Errorf("sustain %d is %d to %d, want %.0f", i, got[0], got[len(got)-1], want)
		}
	}
}

func TestReleaseHasNoJumpAndEndsSilent(t *testing.T) {
	s := newSynth()
	s.set(sound.RegSustain, 0xf8)
	level(s, sound.Gate)
	s.run(50 * ms)
	level(s, 0)
	got := s.run(400 * ms)
	for i := 1; i < len(got); i++ {
		if d := int(got[i-1]) - int(got[i]); d < 0 || d > full/200 {
			t.Fatalf("sample %d goes from %d to %d", i, got[i-1], got[i])
		}
	}
	if got[len(got)/8] < full/4 || got[len(got)-1] != 0 {
		t.Fatalf("%d after 50 ms, %d at the end", got[len(got)/8], got[len(got)-1])
	}
}

func TestRetriggerStartsFromTheLevelItHad(t *testing.T) {
	s := newSynth()
	s.set(sound.RegAttack, 0x40) // 38 ms up, 6 ms down
	s.set(sound.RegSustain, 0x80)
	level(s, sound.Gate)
	s.run(100 * ms)
	held := s.run(ms)[0]
	level(s, 0)
	s.now += 6
	s.set(sound.RegControl, sound.Pulse|sound.Test|sound.Gate)
	got := s.run(30 * ms)
	if low := slices.Min(got); int(low) < int(held)-40 {
		t.Fatalf("fell from %d to %d", held, low)
	}
	if !close2(float64(slices.Max(got)), full, 40) {
		t.Fatalf("attacked only to %d", slices.Max(got))
	}
}

func TestOnlyAGateEdgeStartsTheEnvelope(t *testing.T) {
	s := newSynth()
	s.set(sound.RegSustain, 0x80)
	level(s, sound.Gate)
	s.run(100 * ms)
	held := s.run(ms)[0]
	level(s, sound.Gate) // the same control again
	for i, v := range s.run(20 * ms) {
		if v != held {
			t.Fatalf("sample %d is %d, was %d", i, v, held)
		}
	}
}

func TestEnvelopeFollowsTheClock(t *testing.T) {
	time := func(rate int) int {
		s := newSynthAt(rate)
		s.set(sound.RegAttack, 0x80)
		level(s, sound.Gate)
		s.run(200 * ms)
		return slices.Index(s.out.samples, slices.Max(s.out.samples))
	}
	if one, two := time(hz), time(2*hz); !close2(float64(one)/float64(two), 2, 0.02) {
		t.Fatalf("%d samples, and %d at twice the clock", one, two)
	}
}

func TestSyncTakesTheSourcesPeriod(t *testing.T) {
	s := newSynth()
	s.word(sound.RegPeriod, 5115) // voice 1 is silent, at 200 Hz
	s.play(1, 1900, sound.Sawtooth|sound.Gate|sound.Sync)
	s.run(100 * ms)
	got := s.run(hz)
	if a, b := amplitude(got, 200), amplitude(got, hz/1900.0); a < full/20 || b > a/10 {
		t.Fatalf("200 Hz at %.0f, its own pitch at %.0f", a, b)
	}
}

func TestRingModulationMakesSumAndDifference(t *testing.T) {
	s := newSynth()
	s.word(slot(2)+sound.RegPeriod, 5115) // voice 3 is silent, at 200 Hz
	s.play(0, 1023, sound.Triangle|sound.Gate|sound.Ring)
	s.run(100 * ms)
	got := s.run(hz)
	low, own, high := amplitude(got, 800), amplitude(got, 1000), amplitude(got, 1200)
	if low < full/4 || high < full/4 || own > low/10 {
		t.Fatalf("800 Hz %.0f, 1000 Hz %.0f, 1200 Hz %.0f", low, own, high)
	}
}

func TestTheTestBitHoldsTheWave(t *testing.T) {
	s := newSynth()
	noise := func() []int16 {
		s.play(0, 1000, sound.Noise|sound.Gate|sound.Test)
		held := s.run(20 * ms)
		if tail := held[len(held)/2:]; slices.Min(tail) != slices.Max(tail) {
			t.Fatal("the noise ran on")
		}
		s.set(sound.RegControl, sound.Noise|sound.Gate)
		return slices.Clone(s.run(50 * ms)[2:])
	}
	first := noise()
	second := noise()
	n := min(len(first), len(second))
	same := 0
	for i := range n {
		if d := int(first[i]) - int(second[i]); d > -200 && d < 200 {
			same++
		}
	}
	// The stores fall at different points of a sample, so edges may differ.
	if same < n/3 || slices.Min(first) == slices.Max(first) {
		t.Fatalf("%d of %d samples repeat", same, n)
	}
}

// through measures a triangle of freq after the filter, against the same
// tone beside it.
func through(t *testing.T, freq, cutoff float64, mode, resonance byte) float64 {
	t.Helper()
	tone := func(filter byte) float64 {
		s := newSynth()
		s.word(sound.RegCutoff, int(math.Round(hz/cutoff)))
		s.set(sound.RegResonant, resonance)
		s.set(sound.RegFilter, filter)
		period := int(math.Round(hz / freq))
		s.play(0, period, sound.Triangle|sound.Gate)
		s.run(200 * ms)
		return amplitude(s.run(500*ms), hz/float64(period))
	}
	return 20 * math.Log10(tone(mode|1)/tone(0))
}

func TestFilterOutputs(t *testing.T) {
	const cutoff = 800.0
	for name, c := range map[string]struct {
		mode                byte
		below, above        float64 // dB three octaves away
		slackBelow, slackUp float64
	}{
		"low":  {sound.LowPass, 0, -36, 1, 3},
		"high": {sound.HighPass, -36, 0, 3, 1},
		"band": {sound.BandPass, -18, -18, 2, 2},
	} {
		if got := through(t, cutoff/8, cutoff, c.mode, 0); !close2(got, c.below, c.slackBelow) {
			t.Errorf("%s pass, three octaves below: %.1f dB", name, got)
		}
		if got := through(t, cutoff*8, cutoff, c.mode, 0); !close2(got, c.above, c.slackUp) {
			t.Errorf("%s pass, three octaves above: %.1f dB", name, got)
		}
		flat, sharp := through(t, cutoff, cutoff, c.mode, 0), through(t, cutoff, cutoff, c.mode, 15)
		if !close2(flat, -3, 0.5) || !close2(sharp-flat, 7.65, 0.5) {
			t.Errorf("%s pass at the cutoff: %.1f dB, %.1f with resonance", name, flat, sharp)
		}
	}
	if got := through(t, 400, 800, 0, 0); !math.IsInf(got, -1) {
		t.Errorf("no output chosen: %.1f dB", got)
	}
	if got := through(t, 400, 16000, sound.LowPass, 0); !close2(got, 0, 0.5) {
		t.Errorf("open filter: %.1f dB", got)
	}
}

func TestVoicesBesideTheFilterAreUntouched(t *testing.T) {
	record := func(filter byte, first bool) []int16 {
		s := newSynth()
		s.word(sound.RegCutoff, 5000)
		s.set(sound.RegFilter, filter)
		if first {
			s.play(0, a4, pulse)
		}
		s.play(1, 1845, pulse)
		return s.run(200 * ms)
	}
	// Voice 1 goes to a filter with no output.
	if !slices.Equal(record(1, true), record(0, false)) {
		t.Fatal("voice 2 changed")
	}
}

func TestFilterTailEndsInSilence(t *testing.T) {
	for _, period := range []int{100, a4, 65535} {
		s := newSynth()
		s.word(sound.RegCutoff, period)
		s.set(sound.RegResonant, 15)
		s.set(sound.RegFilter, 1|sound.LowPass|sound.BandPass|sound.HighPass)
		s.play(0, a4, pulse)
		s.run(200 * ms)
		s.set(sound.RegControl, sound.Pulse)
		s.run(1000 * ms)
		if got := s.run(100 * ms); peak(got) != 0 {
			t.Fatalf("cutoff period %d: still at %d after a second", period, peak(got))
		}
	}
}

func TestVoicesAdd(t *testing.T) {
	record := func(voices ...int) []int16 {
		s := newSynth()
		for _, v := range voices {
			s.play(v, []int{2325, 1845, 1552}[v], []byte{pulse, sound.Sawtooth | sound.Gate, sound.Triangle | sound.Gate}[v])
		}
		return s.run(300 * ms)
	}
	all, one, two, three := record(0, 1, 2), record(0), record(1), record(2)
	for i := range all {
		if d := int(all[i]) - int(one[i]) - int(two[i]) - int(three[i]); d < -3 || d > 3 {
			t.Fatalf("sample %d is %d, want %d + %d + %d", i, all[i], one[i], two[i], three[i])
		}
	}
	if peak(all) < full {
		t.Fatalf("peak %d", peak(all))
	}
}

func TestThreeFullVoicesDoNotClipAndTheFilterIsLimited(t *testing.T) {
	loudest := func(filter byte) int {
		s := newSynth()
		s.word(sound.RegCutoff, a4)
		s.set(sound.RegResonant, 15)
		s.set(sound.RegFilter, filter)
		for v := range 3 {
			s.play(v, a4, pulse)
		}
		got := s.run(200 * ms)
		for i := 1; i < len(got); i++ {
			// Wrapping would show as a jump across the whole range.
			if d := int(got[i]) - int(got[i-1]); filter != 0 && (d > 40000 || d < -40000) {
				t.Fatalf("wrapped at %d", i)
			}
		}
		return peak(got)
	}
	if got := loudest(0); !close2(float64(got), 3*full, 100) {
		t.Fatalf("three voices reach %d", got)
	}
	if got := loudest(7 | sound.LowPass); got < 32767 {
		t.Fatalf("the filter reaches only %d", got)
	}
}

func TestVolumeScalesAtOnce(t *testing.T) {
	record := func(volume byte) []int16 {
		s := newSynth()
		s.set(sound.RegVolume, 14)
		s.play(0, a4, sound.Triangle|sound.Gate)
		s.run(100 * ms)
		s.set(sound.RegVolume, volume)
		return s.run(50 * ms)[1:]
	}
	loud, half := record(14), record(7)
	for i := range loud {
		if d := int(loud[i]) - 2*int(half[i]); d < -2 || d > 2 {
			t.Fatalf("sample %d: %d and %d", i, loud[i], half[i])
		}
	}
	if peak(record(0)) != 0 {
		t.Fatal("volume 0 sounds")
	}
}

func TestMuteSilencesVoice3OnlyBesideTheFilter(t *testing.T) {
	record := func(filter byte) int {
		s := newSynth()
		s.set(sound.RegFilter, filter)
		s.play(2, a4, pulse)
		return peak(s.run(100 * ms))
	}
	if got := record(sound.Mute3); got != 0 {
		t.Fatalf("muted voice at %d", got)
	}
	if got := record(sound.Mute3 | sound.LowPass | 4); got < full/2 {
		t.Fatalf("filtered voice at %d", got)
	}
}

func TestResetSilencesAndForgets(t *testing.T) {
	s := newSynth()
	s.set(sound.RegVolume, 3)
	s.set(sound.RegFilter, 1|sound.LowPass)
	s.play(0, a4, pulse)
	s.run(50 * ms)
	s.Reset(s.now)
	if got := s.run(50 * ms); peak(got) != 0 {
		t.Fatalf("at %d after the reset", peak(got))
	}
	s.play(0, a4, pulse)
	fresh := newSynth()
	fresh.play(0, a4, pulse)
	a, b := s.run(100*ms), fresh.run(100*ms)
	if !close2(float64(peak(a)), float64(peak(b)), 5) || rises(a) != rises(b) {
		t.Fatalf("peak %d and %d", peak(a), peak(b))
	}
}

func TestRebaseGoesOnWithTheSound(t *testing.T) {
	s, plain := newSynth(), newSynth()
	for _, x := range []*synth{s, plain} {
		x.play(0, 40000, sound.Triangle|sound.Gate)
		x.run(10_230)
	}
	s.now = 0
	s.Rebase(0)
	a, b := s.run(10_230), plain.run(10_230)
	for i := range min(len(a), len(b)) {
		if d := int(a[i]) - int(b[i]); d < -60 || d > 60 {
			t.Fatalf("sample %d is %d, want %d", i, a[i], b[i])
		}
	}
	if peak(a) == 0 {
		t.Fatal("silent")
	}
}

func TestUnusedRegistersDoNothing(t *testing.T) {
	r := sound.PowerOn()
	for i := range r {
		if r[i]&^sound.Mask(uint8(i)) != 0 {
			t.Fatalf("register %02X powers on at %02X", i, r[i])
		}
	}
	s := newSynth()
	for _, reg := range []uint8{0x06, 0x0f, 0x26, 0x36, 0x3f, 0x50, 0xff} {
		s.set(reg, 0xff)
	}
	if peak(s.run(10*ms)) != 0 {
		t.Fatal("sounds")
	}
}

// everything uses every feature for a second.
func everything() []int16 {
	s := newSynth()
	s.word(sound.RegCutoff, 900)
	s.set(sound.RegResonant, 9)
	s.set(sound.RegRoom, 0x48)
	s.set(sound.RegFilter, 5|sound.LowPass|sound.BandPass)
	for v := range 3 {
		s.set(slot(v)+sound.RegAttack, 0x29)
		s.set(slot(v)+sound.RegSustain, 0x97)
	}
	s.play(0, a4, pulse|sound.Sync)
	s.play(1, 1845, sound.Triangle|sound.Ring|sound.Gate)
	s.play(2, 3100, sound.Noise|sound.Gate)
	var all []int16
	for i := range 50 {
		s.set(sound.RegDuty, byte(i*5))
		s.word(sound.RegCutoff, 400+40*i)
		if i == 25 {
			s.set(slot(2)+sound.RegControl, sound.Sawtooth)
			s.set(sound.RegControl, sound.Pulse)
			s.set(sound.RegVolume, 11)
		}
		all = append(all, s.run(20*ms)...)
	}
	return all
}

// Every host makes the same samples. A change to the synthesizer changes
// this; a new host must not.
const everythingSum = "50649d94bf7b6871e6e70e00c61601f8b1f6bc4f55d1c31515b710a5f3e76f14"

func TestSamplesAreTheSameOnEveryHost(t *testing.T) {
	data, err := binary.Append(nil, binary.LittleEndian, everything())
	if err != nil {
		t.Fatal(err)
	}
	if sum := sha256.Sum256(data); hex.EncodeToString(sum[:]) != everythingSum {
		t.Fatalf("samples are %x", sum)
	}
}

// BenchmarkSecond renders a second of three filtered voices.
func BenchmarkSecond(b *testing.B) {
	for b.Loop() {
		everything()
	}
}

// BenchmarkSampledSecond adds a file of the largest format to them.
func BenchmarkSampledSecond(b *testing.B) {
	data := tone(cd, 440, 44100, 44100, 1)
	for b.Loop() {
		s := newSynth()
		s.set(sound.RegFilter, 0x0f|sound.LowPass)
		s.set(sound.RegRoom, 0x48)
		for v := range sound.Voices {
			s.play(v, a4+v*300, pulse)
		}
		playFile(s, cd, rate44, data, hz)
	}
}

// A reset in the middle of a sample leaves nothing of the old sound.
func TestResetLeavesNoPartOfASample(t *testing.T) {
	for extra := range 23 {
		s := newSynth()
		s.play(0, a4, pulse)
		s.run(50*ms + extra)
		s.Reset(s.now)
		if got := s.run(10 * ms); peak(got) != 0 {
			t.Fatalf("%d cycles on: %d after the reset", extra, peak(got))
		}
	}
}

// room plays a 200 Hz tone for half a second in a room and stops it at once.
func room(setting byte) (direct, tail []int16) {
	s := newSynth()
	s.set(sound.RegRoom, setting)
	s.play(0, 5115, sound.Triangle|sound.Gate)
	direct = slices.Clone(s.run(500 * ms))
	s.set(sound.RegControl, 0)
	return direct, slices.Clone(s.run(14000 * ms))
}

// rms is the level of samples.
func rms(samples []int16) float64 {
	var sum float64
	for _, v := range samples {
		sum += float64(v) * float64(v)
	}
	return math.Sqrt(sum / float64(len(samples)))
}

func TestTheRoomRingsAsLongAsItSays(t *testing.T) {
	const tenth = sound.Rate / 10
	for length, want := range map[byte]float64{0x0: 0.3, 0x5: 0.9, 0x9: 2.1, 0xc: 4.2, 0xf: 8} {
		_, tail := room(length<<4 | 15)
		// Time a fall of 30 dB, clear of rounding at the end, and double it.
		start, fell := rms(tail[:tenth/2]), 0
		for from := 0; from+tenth/2 < len(tail); from += tenth / 20 {
			if rms(tail[from:from+tenth/2]) < start/31.6 {
				fell = from
				break
			}
		}
		if got := 2 * float64(fell) / sound.Rate; !close2(got, want, want/5+0.05) {
			t.Errorf("room %X rings for %.2f s, want %.1f", length, got, want)
		}
	}
}

func TestTheRoomTakesOverWithoutABreakAndEndsSilent(t *testing.T) {
	direct, tail := room(0xcf)
	if after := rms(tail[:sound.Rate/20]); after < rms(direct[len(direct)/2:])/10 {
		t.Fatalf("falls to %.0f at once", after)
	}
	for from := 0; from < sound.Rate; from += sound.Rate / 50 {
		if peak(tail[from:from+sound.Rate/50]) == 0 {
			t.Fatalf("silent at sample %d", from)
		}
	}
	if last := peak(tail[len(tail)-sound.Rate:]); last != 0 {
		t.Fatalf("still at %d after 13 s", last)
	}
}

func TestTheRoomLevelAddsToTheDirectSound(t *testing.T) {
	dry, silent := room(0xc0)
	none, _ := room(0)
	if !slices.Equal(dry, none) || peak(silent) != 0 {
		t.Fatal("level 0 sounds")
	}
	wet := func(level byte) []float64 {
		got, _ := room(0xc0 | level)
		out := make([]float64, len(got))
		for i := range got {
			out[i] = float64(got[i]) - float64(dry[i])
		}
		return out
	}
	five, fifteen := wet(5), wet(15)
	loud := 0.0
	for i := range five {
		loud = max(loud, fifteen[i])
		if !close2(3*five[i], fifteen[i], 4) {
			t.Fatalf("sample %d: %.0f at 5 and %.0f at 15", i, five[i], fifteen[i])
		}
	}
	if loud < full/10 {
		t.Fatalf("the room reaches only %.0f", loud)
	}
	// It is not heard before the sound has crossed it.
	for i, v := range fifteen[:sound.Rate/50] {
		if v != 0 {
			t.Fatalf("heard after %d samples", i)
		}
	}
}

func TestHighTonesFadeSooner(t *testing.T) {
	left := func(period int) float64 {
		s := newSynth()
		s.set(sound.RegRoom, 0xcf)
		s.play(0, period, sound.Triangle|sound.Gate)
		s.run(500 * ms)
		s.set(sound.RegControl, 0)
		start := rms(s.run(100 * ms))
		s.run(900 * ms)
		return rms(s.run(100*ms)) / start
	}
	if low, high := left(8000), left(250); high > low/3 {
		t.Fatalf("after a second %.3f of a low tone and %.3f of a high one", low, high)
	}
}
