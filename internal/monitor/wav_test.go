package monitor_test

import (
	"math"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/soundtest"
)

const (
	hertz   = 1_023_000
	wavPlay = 0xea73
	wavStop = 0xea76
	einval  = 22
)

// recorder keeps the samples of a run.
type recorder struct {
	*sound.Renderer
	samples []int16
}

func (r *recorder) WriteSamples(s []int16) error {
	r.samples = append(r.samples, s...)
	return nil
}

func record(m *computer.Computer) *recorder {
	r := &recorder{}
	r.Renderer = sound.NewRenderer(hertz, m.CPU.Cycles, r)
	m.SetSound(r)
	return r
}

// pass lets cycles go by with no program running, and returns their sound.
func (r *recorder) pass(m *computer.Computer, cycles uint64) []int16 {
	r.Advance(m.CPU.Cycles)
	r.samples = nil
	m.CPU.Cycles += cycles
	r.Advance(m.CPU.Cycles)
	return r.samples
}

func top(samples []int16) int {
	v := 0
	for _, s := range samples {
		v = max(v, int(s), -int(s))
	}
	return v
}

func waves(samples []int16) int {
	n := 0
	for i := 1; i < len(samples); i++ {
		if samples[i-1] <= 0 && samples[i] > 0 {
			n++
		}
	}
	return n
}

// call runs a kernal entry and returns its cycles.
func call(t *testing.T, c *cpu.CPU, entry uint16) uint64 {
	t.Helper()
	start := c.Cycles
	if r := cpu.CallFromMemory(c, entry, cpu.RunOptions{Limit: 10_000_000}); r.Stop != "rts" {
		t.Fatalf("$%04X stopped: %s", entry, r.Stop)
	}
	return c.Cycles - start
}

const pathAt = 0x3000

func playPath(t *testing.T, m *computer.Computer, p string) uint64 {
	t.Helper()
	copy(m.CPU.Memory[pathAt:], p+"\x00")
	m.CPU.Memory[0x0e], m.CPU.Memory[0x0f] = pathAt&0xff, pathAt>>8
	return call(t, m.CPU, wavPlay)
}

func sampling(m *computer.Computer) bool {
	return cpu.Load(m.CPU, computer.SMPCtl)&sound.SampleBusy != 0
}

// freeHandles opens files until there is no handle left.
func freeHandles(t *testing.T, m *computer.Computer) int {
	t.Helper()
	c, n := m.CPU, 0
	copy(c.Memory[pathAt:], "/\x00")
	for ; n < 10; n++ {
		cpu.Store(c, computer.FilePath, pathAt&0xff)
		cpu.Store(c, computer.FilePath+1, pathAt>>8)
		cpu.Store(c, computer.FileMode, 0)
		cpu.Store(c, computer.FileCmd, computer.FOpen)
		if cpu.Load(c, computer.FileErr) != 0 {
			break
		}
	}
	cpu.Store(c, computer.FileCmd, computer.FCloseAll)
	return n
}

func TestWAVPlayFormats(t *testing.T) {
	for name, w := range map[string]soundtest.WAV{
		"16-bit 44100":        {},
		"16-bit stereo 44100": {Channels: 2},
		"8-bit 11025":         {Rate: 11025, Bits: 8},
		"8-bit stereo 22050":  {Rate: 22050, Bits: 8, Channels: 2},
		"16-bit 4000":         {Rate: 4000},
		"odd chunk":           {Rate: 11025, Bits: 8, Before: soundtest.Chunk("LIST", []byte("INFO!"))},
		"even chunk":          {Rate: 11025, Bits: 8, Before: soundtest.Chunk("LIST", make([]byte, 254))},
		"long chunk":          {Rate: 11025, Bits: 8, Before: soundtest.Chunk("id3 ", make([]byte, 70001))},
	} {
		t.Run(name, func(t *testing.T) {
			rate := w.Rate
			if rate == 0 {
				rate = 44100
			}
			w = w.Tone(440, 1, rate) // a second
			s := newOS(t, map[string]string{"a.wav": string(w.Bytes())})
			r := record(s.m)
			s.m.CPU.S = 0xf0
			zero := slices.Clone(s.m.CPU.Memory[0x10:0x100])
			cycles := playPath(t, s.m, "a.wav")
			if s.m.CPU.C {
				t.Fatalf("refused with %d", s.m.CPU.A)
			}
			if w.Before == nil && cycles > 5000 {
				t.Errorf("took %d cycles", cycles)
			}
			if !slices.Equal(zero, s.m.CPU.Memory[0x10:0x100]) {
				t.Error("changed zero page")
			}
			if n := freeHandles(t, s.m); n != osfs.Handles {
				t.Errorf("%d handles are free", n)
			}
			got := r.pass(s.m, hertz*99/100)
			if n := waves(got); n < 434 || n > 437 {
				t.Errorf("%d waves in 0.99 s", n)
			}
			if p := top(got); p < 31000 {
				t.Errorf("peak %d", p)
			}
			if !sampling(s.m) {
				t.Error("over early")
			}
			r.pass(s.m, hertz*2/100)
			if quiet := r.pass(s.m, hertz/10); sampling(s.m) || top(quiet) != 0 {
				t.Errorf("goes on, peak %d", top(quiet))
			}
		})
	}
}

func TestWAVPlayRefuses(t *testing.T) {
	plain := soundtest.WAV{}.Tone(440, 1, 100)
	with := func(change func(*soundtest.WAV)) string {
		w := plain
		change(&w)
		return string(w.Bytes())
	}
	whole := string(plain.Bytes())
	files := map[string]string{
		"text":      "just some notes, long enough to be a header\n",
		"empty":     "",
		"24-bit":    with(func(w *soundtest.WAV) { w.Bits = 24 }),
		"12-bit":    with(func(w *soundtest.WAV) { w.Bits = 12 }),
		"float":     with(func(w *soundtest.WAV) { w.Format, w.Bits = 3, 32 }),
		"3channels": with(func(w *soundtest.WAV) { w.Channels = 3 }),
		"48000":     with(func(w *soundtest.WAV) { w.Rate = 48000 }),
		"44101":     with(func(w *soundtest.WAV) { w.Rate = 44101 }),
		"3999":      with(func(w *soundtest.WAV) { w.Rate = 3999 }),
		"109636":    with(func(w *soundtest.WAV) { w.Rate = 65536 + 44100 }),
		"nodata":    whole[:36],
		"nofmt":     whole[:12] + whole[36:],
		"notwave":   whole[:8] + "AVI " + whole[12:],
		"cut":       whole[:30],
		"tiny":      mp3Body(t, "mono44100.mp3")[:11],
		"11025.mp3": mp3Body(t, "mono11025.mp3"),
		"layer2":    mp3Body(t, "layer2.mp3"),
		"mp3inwav":  string(soundtest.WAV{Format: 0x55, Data: []byte(mp3Body(t, "mono44100.mp3"))}.Bytes()),
	}
	s := newOS(t, files)
	if err := os.Mkdir(filepath.Join(s.dir, "dir"), 0o755); err != nil {
		t.Fatal(err)
	}
	s.m.CPU.S = 0xf0
	for name, want := range map[string]byte{"none": 2, "dir": 21, "/dev/zero": einval} {
		files[name] = string(want)
	}
	for name, body := range files {
		want := byte(einval)
		if name == "none" || name == "dir" {
			want = body[0]
		}
		// What played before plays on.
		cpu.Store(s.m.CPU, computer.SMPCtl, sound.SampleRun|sound.SampleStereo)
		cpu.Store(s.m.CPU, computer.SMPPerH, 0x12)
		if playPath(t, s.m, name); !s.m.CPU.C || s.m.CPU.A != want {
			t.Errorf("%s: C=%v A=%d, want %d", name, s.m.CPU.C, s.m.CPU.A, want)
		}
		if ctl, per := cpu.Load(s.m.CPU, computer.SMPCtl), cpu.Load(s.m.CPU, computer.SMPPerH); ctl != 5 || per != 0x12 {
			t.Errorf("%s: control %02X, period %02X", name, ctl, per)
		}
		if n := freeHandles(t, s.m); n != osfs.Handles {
			t.Errorf("%s: %d handles are free", name, n)
		}
	}
}

func TestWAVPlayWithNoRoot(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if playPath(t, m, "a.wav"); !m.CPU.C || m.CPU.A != 38 {
		t.Fatalf("C=%v A=%d", m.CPU.C, m.CPU.A)
	}
}

// Rates within the limits give the period of the rate.
func TestWAVPlayPeriods(t *testing.T) {
	for _, rate := range []int{4000, 8000, 11025, 22050, 44100} {
		s := newOS(t, map[string]string{"a.wav": string(soundtest.WAV{Rate: rate, Bits: 8}.Tone(440, 1, 100).Bytes())})
		s.m.CPU.S = 0xf0
		playPath(t, s.m, "a.wav")
		got := float64(int(cpu.Load(s.m.CPU, computer.SMPPer)) | int(cpu.Load(s.m.CPU, computer.SMPPerH))<<8)
		if want := hertz * 256 / float64(rate); math.Abs(got/want-1) > 0.0002 {
			t.Errorf("%d Hz: period %.0f, want %.1f", rate, got, want)
		}
	}
}

func TestWAVPlayEndsWithTheData(t *testing.T) {
	loud := strings.Repeat("\xff", 500)
	for name, w := range map[string]soundtest.WAV{
		"a chunk after the data": {After: soundtest.Chunk("LIST", []byte(loud))},
		"a short file":           {Claim: 100_000},
		"an endless header":      {Claim: 0xffffffff - 1103},
	} {
		w.Rate, w.Bits, w.Data = 11025, 8, []byte(strings.Repeat("\xc0", 1103)) // 0.1 s
		s := newOS(t, map[string]string{"a.wav": string(w.Bytes())})
		r := record(s.m)
		s.m.CPU.S = 0xf0
		playPath(t, s.m, "a.wav")
		if got := r.pass(s.m, hertz/10-2000); top(got) != 16384 || got[len(got)-1] != 16384 {
			t.Errorf("%s: peak %d, last %d", name, top(got), got[len(got)-1])
		}
		r.pass(s.m, 3000)
		if got := r.pass(s.m, hertz/10); top(got) != 0 || sampling(s.m) {
			t.Errorf("%s: peak %d after the end", name, top(got))
		}
	}
}

func TestWAVStopAndReplace(t *testing.T) {
	long := string(soundtest.WAV{}.Tone(440, 1, 44100).Bytes())
	short := string(soundtest.WAV{Rate: 11025, Bits: 8}.Tone(1000, 0.5, 1103).Bytes())
	s := newOS(t, map[string]string{"long.wav": long, "short.wav": short})
	r := record(s.m)
	s.m.CPU.S = 0xf0
	call(t, s.m.CPU, wavStop) // nothing plays
	playPath(t, s.m, "long.wav")
	r.pass(s.m, hertz/10)
	playPath(t, s.m, "short.wav")
	if got := r.pass(s.m, hertz/10-3000); waves(got) < 95 || waves(got) > 101 || top(got) > 17000 {
		t.Fatalf("%d waves, peak %d", waves(got), top(got))
	}
	playPath(t, s.m, "long.wav")
	r.pass(s.m, hertz/10)
	for range 2 {
		call(t, s.m.CPU, wavStop)
		r.pass(s.m, 100)
		if got := r.pass(s.m, hertz/10); sampling(s.m) || top(got) != 0 {
			t.Fatalf("goes on at %d", top(got))
		}
	}
}

// A program that computes all the time does not disturb the file.
func TestWAVPlaysBesideABusyProgram(t *testing.T) {
	w := soundtest.WAV{Channels: 2}.Tone(440, 1, 44100)
	s := newOS(t, map[string]string{"a.wav": string(w.Bytes()), "bin/busy.asm": `.include "@INC@/kernal.asm"
* = $0A00
  LDA #<name
  STA TXTPTR
  LDA #>name
  STA TXTPTRH
  JSR KWAVPLAY
  LDY #4
outer:
  LDX #0
  STX $40
  STX $41
inner:
  INC $40
  BNE inner
  INC $41
  BNE inner
  DEY
  BNE outer
  RTS
name:
  .text "a.wav"
  .byte 0
`})
	r := record(s.m)
	s.enter("busy")
	r.Advance(s.m.CPU.Cycles)
	got := r.samples
	for len(got) > 0 && got[0] == 0 {
		got = got[1:]
	}
	if len(got) < 44100 {
		t.Fatalf("%d samples", len(got))
	}
	for at := 0; at+1000 < 44000; at += 1000 { // about ten waves each
		if n, p := waves(got[at:at+1000]), top(got[at:at+1000]); n < 9 || n > 11 || p < 32000 {
			t.Fatalf("a gap near sample %d: %d waves, peak %d", at, n, p)
		}
	}
}

// An animation runs the same with a file playing as without.
func TestAFileDoesNotDisturbAnAnimation(t *testing.T) {
	wav := string(soundtest.WAV{Channels: 2}.Tone(440, 1, 44100).Bytes())
	src := `.include "@INC@/kernal.asm"
* = $0A00
  LDA #<name
  STA TXTPTR
  LDA #>name
  STA TXTPTRH
  JSR KWAVPLAY
  LDA #$9A
  STA TMRPER
  LDA #$42
  STA TMRPERH
  LDA #TMRRUN
  STA TMRCTL
  LDA #50
  STA $40
frame:
  STA TMRHALT
  STA TMRSTAT
  LDA $40
  STA BITX
  LDA #0
  STA BITXH
  LDY $40
  LDA $40
  JSR KHPLOT
  DEC $40
  BNE frame
  RTS
name:
  .text "a.wav"
  .byte 0
`
	run := func(body string) (frames []uint64, page []byte, samples []int16) {
		s := newOS(t, map[string]string{"a.wav": body, "bin/anim.asm": src})
		r := record(s.m)
		onStore := s.m.CPU.OnStore
		s.m.CPU.OnStore = func(addr uint16, value byte) {
			if onStore != nil {
				onStore(addr, value)
			}
			if addr == computer.MMCmd && cpu.Load(s.m.CPU, computer.TMRCtl) != 0 {
				frames = append(frames, s.m.CPU.Cycles)
			}
		}
		s.enter("anim")
		r.Advance(s.m.CPU.Cycles)
		return frames, slices.Clone(s.m.Bank(2)[:]), r.samples
	}
	with, page, heard := run(wav)
	without, plain, _ := run("not a wav file")
	if len(with) < 50 || len(with) != len(without) {
		t.Fatalf("%d and %d frames", len(with), len(without))
	}
	for i := range with {
		if with[i]-with[0] != without[i]-without[0] {
			t.Fatalf("frame %d comes %d cycles in, not %d", i, with[i]-with[0], without[i]-without[0])
		}
	}
	if !slices.Equal(page, plain) {
		t.Fatal("the pictures differ")
	}
	if top(heard) < 32000 {
		t.Fatalf("the file is at %d", top(heard))
	}
	if _, _, again := run(wav); !slices.Equal(heard, again) {
		t.Fatal("two recordings differ")
	}
}

func mp3Body(t *testing.T, name string) string {
	t.Helper()
	b, err := os.ReadFile(filepath.Join("..", "sound", "testdata", name))
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func TestWAVPlayTakesMP3(t *testing.T) {
	for _, name := range []string{"mono16000.mp3", "mono22050.mp3", "stereo44100.mp3", "mono48000.mp3", "vbr44100.mp3", "tags44100.mp3"} {
		t.Run(name, func(t *testing.T) {
			// The name does not say what is in the file.
			s := newOS(t, map[string]string{"a.wav": mp3Body(t, name)})
			r := record(s.m)
			s.m.CPU.S = 0xf0
			zero := slices.Clone(s.m.CPU.Memory[0x0a:0x100])
			zero[4], zero[5] = pathAt&0xff, pathAt>>8 // as playPath sets them
			cycles := playPath(t, s.m, "a.wav")
			if s.m.CPU.C || cycles > 5000 {
				t.Fatalf("C=%v A=%d after %d cycles", s.m.CPU.C, s.m.CPU.A, cycles)
			}
			if !slices.Equal(zero, s.m.CPU.Memory[0x0a:0x100]) {
				t.Error("changed zero page")
			}
			if n := freeHandles(t, s.m); n != osfs.Handles {
				t.Errorf("%d handles are free", n)
			}
			r.pass(s.m, hertz/10)
			if got := r.pass(s.m, hertz*8/10); waves(got) < 798 || waves(got) > 802 {
				t.Errorf("%d waves in 0.8 s", waves(got))
			}
			if !sampling(s.m) {
				t.Error("over early")
			}
			r.pass(s.m, hertz/4)
			if quiet := r.pass(s.m, hertz/10); sampling(s.m) || top(quiet) != 0 {
				t.Errorf("goes on, peak %d", top(quiet))
			}
		})
	}
}
