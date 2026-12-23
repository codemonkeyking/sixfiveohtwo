package sound_test

import (
	"bytes"
	"crypto/sha256"
	"encoding/binary"
	"encoding/hex"
	"errors"
	"io"
	"math"
	"slices"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

const (
	rate11 = 0x5cc8 // sample periods of 11,025 and 44,100 Hz
	rate44 = 5938
)

// tone is n samples of a sine at freq Hz, in the given format. A stereo tone
// is on the left only.
func tone(control byte, freq float64, rate, n int, top float64) []byte {
	var out []byte
	put := func(v float64) {
		if control&sound.Sample16 != 0 {
			out = binary.LittleEndian.AppendUint16(out, uint16(int16(math.Round(v*32767))))
			return
		}
		out = append(out, byte(128+math.Round(v*127)))
	}
	for i := range n {
		put(top * math.Sin(2*math.Pi*freq*float64(i)/float64(rate)))
		if control&sound.SampleStereo != 0 {
			put(0)
		}
	}
	return out
}

// file is a host file that knows whether it was closed.
type file struct {
	io.Reader
	closed int
}

func (f *file) Close() error { f.closed++; return nil }

func newFile(data []byte) *file { return &file{Reader: bytes.NewReader(data)} }

func (s *synth) samples(control byte, period int) {
	s.word(sound.RegSamplePeriod, period)
	s.set(sound.RegSampleControl, control)
}

// playFile plays data for its whole length and returns the sound.
func playFile(s *synth, control byte, period int, data []byte, cycles int) []int16 {
	s.samples(control, period)
	s.File(s.now, newFile(data), int64(len(data)))
	return s.run(cycles)
}

func TestSampledToneKeepsItsPitchAndLevel(t *testing.T) {
	for name, c := range map[string]struct {
		control byte
		level   float64
	}{
		"8-bit":         {run8, 1},
		"16-bit":        {run16, 1},
		"8-bit stereo":  {run8 | sound.SampleStereo, 0.5}, // the other side is silent
		"16-bit stereo": {cd, 0.5},
	} {
		t.Run(name, func(t *testing.T) {
			got := playFile(newSynth(), c.control, rate44, tone(c.control, 440, 44100, 44100, 1), hz)
			if n := rises(got); n < 439 || n > 441 {
				t.Errorf("%d waves in a second", n)
			}
			if p := float64(peak(got)); !close2(p, 32767*c.level, 32767*c.level*0.02) {
				t.Errorf("peak %.0f", p)
			}
		})
	}
}

func TestBlocksSoundAsAFileDoes(t *testing.T) {
	data := tone(run16, 300, 11025, 4000, 0.8)
	want := playFile(newSynth(), run16, rate11, data, 400*ms)
	for _, size := range []int{256, 255} {
		s := newSynth()
		s.samples(run16, rate11)
		var got []int16
		rest := data
		for range 400 {
			if len(rest) > 0 {
				n := min(size, len(rest))
				s.Queue(s.now, rest[:n])
				rest = rest[n:]
			}
			got = append(got, s.run(ms)...)
		}
		if !slices.Equal(got, want) {
			t.Errorf("blocks of %d sound different", size)
		}
	}
}

// The sound reaches the queue as it was when it was stored.
func TestABlockIsCopied(t *testing.T) {
	s := newSynth()
	block := bytes.Repeat([]byte{0xff}, 100)
	s.Queue(0, block)
	clear(block)
	s.samples(run8, rate11)
	if got := s.run(5 * ms); got[len(got)-1] < 32000 {
		t.Fatalf("%d", got[len(got)-1])
	}
}

func TestLinesBetweenSamples(t *testing.T) {
	s := newSynth()
	// A sample lasts 100 samples of the output.
	data := binary.LittleEndian.AppendUint16(nil, 0)
	data = binary.LittleEndian.AppendUint16(data, 20000)
	period := 100 * hz * sound.PeriodOne / sound.Rate / 10 // a tenth, to fit 16 bits
	got := playFile(s, run16, period, data, 100*ms)
	for i, want := range map[int]float64{2: 5000, 5: 11000, 12: 20000, 18: 20000, 25: 0} {
		if !close2(float64(got[i]), want, 1300) {
			t.Errorf("sample %d is %d, want about %.0f", i, got[i], want)
		}
	}
}

func TestExactSilenceAfterTheEnd(t *testing.T) {
	s := newSynth()
	f := newFile(bytes.Repeat([]byte{0xf0}, 1103)) // 0.1 s that ends loud
	s.samples(run8, rate11)
	s.File(0, f, 1103)
	if got := s.run(99 * ms); got[len(got)-1] == 0 {
		t.Fatal("ends early")
	}
	s.run(2 * ms)
	if got := s.run(50 * ms); peak(got) != 0 {
		t.Fatalf("%d after the end", peak(got))
	}
	if f.closed != 1 {
		t.Fatalf("closed %d times", f.closed)
	}
}

func TestAFileThatFailsIsSilentForItsLength(t *testing.T) {
	s := newSynth()
	s.samples(run8, rate11)
	broken := io.MultiReader(bytes.NewReader(bytes.Repeat([]byte{0xf0}, 552)), &failing{})
	s.File(0, &file{Reader: broken}, 1103)
	if got := s.run(49 * ms); peak(got) == 0 {
		t.Fatal("nothing")
	}
	s.run(3 * ms)
	if got := s.run(20 * ms); peak(got) != 0 {
		t.Fatalf("%d", peak(got))
	}
}

type failing struct{}

func (*failing) Read([]byte) (int, error) { return 0, errors.New("gone") }

func TestLateBlockIsHeardWhole(t *testing.T) {
	loud := bytes.Repeat([]byte{0xff}, 110) // 10 ms
	s := newSynth()
	s.samples(run8, rate11)
	s.Queue(0, loud)
	s.run(20 * ms)
	s.Queue(s.now, loud)
	heard := 0
	for _, v := range s.run(30 * ms) {
		if v > 30000 {
			heard++
		}
	}
	if heard < 438 || heard > 443 {
		t.Fatalf("%d samples of 440", heard)
	}
}

func TestSamplesPause(t *testing.T) {
	data := tone(run16, 440, 44100, 4410, 1)
	want := playFile(newSynth(), run16, rate44, data, 100*ms)
	s := newSynth()
	got := playFile(s, run16, rate44, data, 50*ms)
	s.set(sound.RegSampleControl, sound.Sample16)
	if quiet := s.run(hz / 5); peak(quiet) != 0 { // 8820 samples exactly
		t.Fatal("sounds while held")
	}
	s.set(sound.RegSampleControl, run16)
	got = append(got, s.run(50*ms)...)
	if len(got) != len(want) {
		t.Fatalf("%d samples, want %d", len(got), len(want))
	}
	for i := range got {
		if !close2(float64(got[i]), float64(want[i]), 2200) { // half a sample's step
			t.Fatalf("sample %d is %d, want %d", i, got[i], want[i])
		}
	}
}

func TestSampleLevelVolumeAndClear(t *testing.T) {
	loud := func(set func(*synth)) int {
		s := newSynth()
		set(s)
		return peak(playFile(s, run16, rate44, tone(run16, 440, 44100, 44100, 1), 100*ms))
	}
	for name, c := range map[string]struct {
		reg   uint8
		value byte
		want  float64
	}{
		"level 0":  {sound.RegSampleVolume, 0, 0},
		"level 4":  {sound.RegSampleVolume, 4, 32767 * 4 / 15},
		"volume 3": {sound.RegVolume, 3, 32767 / 5},
	} {
		if got := loud(func(s *synth) { s.set(c.reg, c.value) }); !close2(float64(got), c.want, 200) {
			t.Errorf("%s: peak %d, want %.0f", name, got, c.want)
		}
	}
	for name, stop := range map[string]func(*synth){
		"clear": func(s *synth) { s.set(sound.RegSampleCommand, sound.SampleClear) },
		"reset": func(s *synth) { s.Reset(s.now) },
	} {
		s := newSynth()
		f := newFile(make([]byte, 44100))
		s.samples(run8, rate44)
		s.File(0, f, 44100)
		s.run(10 * ms)
		if stop(s); f.closed != 1 {
			t.Errorf("%s: closed %d times", name, f.closed)
		}
		s.run(1)
		if peak(s.run(10*ms)) != 0 {
			t.Errorf("%s: goes on", name)
		}
	}
}

func TestANewFileReplacesTheOld(t *testing.T) {
	s := newSynth()
	s.samples(run8, rate44)
	first := newFile(bytes.Repeat([]byte{0xff}, 44100))
	s.File(0, first, 44100)
	s.run(10 * ms)
	s.File(s.now, newFile(bytes.Repeat([]byte{0x80}, 44100)), 44100)
	s.run(1 * ms)
	if first.closed != 1 || peak(s.run(10*ms)) != 0 {
		t.Fatalf("closed %d times", first.closed)
	}
}

func TestSamplesRingInTheRoom(t *testing.T) {
	s := newSynth()
	s.set(sound.RegRoom, 0x8f)
	playFile(s, run16, rate44, tone(run16, 200, 44100, 4410, 0.5), 100*ms)
	s.run(5 * ms)
	if p := peak(s.run(50 * ms)); p < 300 {
		t.Fatalf("the room is at %d", p)
	}
}

func TestSamplesThroughTheFilter(t *testing.T) {
	const high = 3520.0
	level := func(filter byte) (sample, voice float64) {
		s := newSynth()
		s.set(sound.RegFilter, filter)
		s.word(sound.RegCutoff, a4) // three octaves below
		s.set(sound.RegSampleVolume, 4)
		s.play(0, 5000, sound.Triangle|sound.Gate)
		playFile(s, run16, rate44, tone(run16, high, 44100, 44100, 1), 200*ms)
		got := s.run(500 * ms)
		return amplitude(got, high), amplitude(got, hz/5000.0)
	}
	sample, voice := level(sound.LowPass)
	low, kept := level(sound.LowPass | sound.FilterSamples)
	if db := 20 * math.Log10(low/sample); db > -30 {
		t.Errorf("the sample lost %.1f dB", -db)
	}
	if !close2(kept, voice, voice*0.01) {
		t.Errorf("the voice went from %.0f to %.0f", voice, kept)
	}
	// Samples are heard past a filter that voices use.
	if !close2(sample, 32767.0*4/15, 700) {
		t.Errorf("past the filter %.0f", sample)
	}
}

func TestLoudSamplesAndVoicesAreLimited(t *testing.T) {
	s := newSynth()
	for v := range sound.Voices {
		s.play(v, a4, pulse)
	}
	got := playFile(s, run16, rate44, bytes.Repeat([]byte{0xff, 0x7f}, 44100), hz)
	got = got[len(got)/2 : len(got)*9/10]
	low, high := slices.Min(got), slices.Max(got)
	if high != math.MaxInt16 || low < 0 {
		t.Fatalf("from %d to %d", low, high)
	}
}

func TestSamplesWithNobodyListening(t *testing.T) {
	r := sound.NewRenderer(hz, 0)
	f := newFile(make([]byte, 10))
	r.File(0, f, 10)
	r.Queue(5, []byte{1})
	r.Reset(1 << 40)
	if f.closed != 1 {
		t.Fatalf("closed %d times", f.closed)
	}
}

// sampled plays samples in each way for a second beside a voice.
func sampled() []int16 {
	s := newSynth()
	s.set(sound.RegRoom, 0x34)
	s.set(sound.RegSampleVolume, 6)
	s.play(0, a4, sound.Triangle|sound.Gate)
	all := playFile(s, cd, rate44, tone(cd, 523, 44100, 13000, 0.9), 200*ms)
	s.set(sound.RegFilter, sound.FilterSamples|sound.BandPass)
	s.word(sound.RegCutoff, 1500)
	all = append(all, s.run(200*ms)...)
	s.samples(run8, rate11)
	s.Queue(s.now, tone(run8, 700, 11025, 3000, 0.7))
	return append(all, s.run(600*ms)...)
}

const sampledSum = "a8022e87a37b0e08273782e607222297c1aaf49c9d8c39187daa8f983cb4d845"

func TestSampledSoundIsTheSameOnEveryHost(t *testing.T) {
	data, err := binary.Append(nil, binary.LittleEndian, sampled())
	if err != nil {
		t.Fatal(err)
	}
	if sum := sha256.Sum256(data); hex.EncodeToString(sum[:]) != sampledSum {
		t.Fatalf("samples are %x", sum)
	}
}
