package cc_test

import (
	"fmt"
	"math"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/soundtest"
)

const (
	hz         = 1_023_000
	jiffy      = 17050
	slack      = hz * 2 / 1000 // 2 ms
	breath     = 3 * jiffy     // how early a note may end before its repeat
	caller     = 0x0700        // where a program returns to
	closeFiles = 16            // SYSCLOSE, as the host sees it
)

// carol is a melody as note:sixteenths, and how many ticks a sixteenth takes.
type carol struct {
	title  string
	tempo  int
	melody string
}

var carols = []carol{
	{"Jingle Bells", 5, `
		B4:4 B4:4 B4:8  B4:4 B4:4 B4:8  B4:4 D5:4 G4:6 A4:2  B4:16
		C5:4 C5:4 C5:6 C5:2  C5:4 B4:4 B4:4 B4:2 B4:2  B4:4 A4:4 A4:4 B4:4  A4:8 D5:8
		B4:4 B4:4 B4:8  B4:4 B4:4 B4:8  B4:4 D5:4 G4:6 A4:2  B4:16
		C5:4 C5:4 C5:6 C5:2  C5:4 B4:4 B4:4 B4:2 B4:2  D5:4 D5:4 C5:4 A4:4  G4:16`},
	{"O Tannenbaum", 8, `
		C4:2 F4:3 F4:1 F4:6 G4:2  A4:3 A4:1 A4:6 A4:2  G4:2 A4:2 A#4:4 E4:4  G4:4 F4:4 R:2
		C4:2 F4:3 F4:1 F4:6 G4:2  A4:3 A4:1 A4:6 A4:2  G4:2 A4:2 A#4:4 E4:4  G4:4 F4:4 R:2
		C5:2 C5:3 A4:1 D5:6 C5:2  C5:3 A#4:1 A#4:6 A#4:2  A#4:3 G4:1 C5:6 A#4:2  A#4:3 A4:1 A4:4 R:2
		C4:2 F4:3 F4:1 F4:6 G4:2  A4:3 A4:1 A4:6 A4:2  G4:2 A4:2 A#4:4 E4:4  G4:4 F4:4 R:2`},
	{"Deck the Halls", 5, `
		C5:6 A#4:2 A4:4 G4:4  F4:4 G4:4 A4:4 F4:4  G4:2 A4:2 A#4:2 G4:2 A4:6 G4:2  F4:4 E4:4 F4:8
		C5:6 A#4:2 A4:4 G4:4  F4:4 G4:4 A4:4 F4:4  G4:2 A4:2 A#4:2 G4:2 A4:6 G4:2  F4:4 E4:4 F4:8
		G4:6 A4:2 A#4:4 G4:4  A4:6 A#4:2 C5:4 G4:4  A4:2 B4:2 C5:4 D5:2 E5:2 F5:4  E5:4 D5:4 C5:8
		C5:6 A#4:2 A4:4 G4:4  F4:4 G4:4 A4:4 F4:4  D5:2 D5:2 D5:2 D5:2 C5:6 A#4:2  A4:4 G4:4 F4:8`},
	{"We Wish You a Merry Christmas", 5, `
		D4:4 G4:4 G4:2 A4:2 G4:2 F#4:2  E4:4 E4:4 E4:4  A4:4 A4:2 B4:2 A4:2 G4:2  F#4:4 D4:4 D4:4
		B4:4 B4:2 C5:2 B4:2 A4:2  G4:4 E4:4 D4:2 D4:2  E4:4 A4:4 F#4:4  G4:8
		D4:4 G4:4 G4:4 G4:4  F#4:8 F#4:4  G4:4 F#4:4 E4:4  D4:8 A4:4
		B4:4 A4:4 G4:4  D5:4 D4:4 D4:2 D4:2  E4:4 A4:4 F#4:4  G4:8
		D4:4 G4:4 G4:2 A4:2 G4:2 F#4:2  E4:4 E4:4 E4:4  A4:4 A4:2 B4:2 A4:2 G4:2  F#4:4 D4:4 D4:4
		B4:4 B4:2 C5:2 B4:2 A4:2  G4:4 E4:4 D4:2 D4:2  E4:4 A4:4 F#4:4  G4:8`},
	{"Silent Night", 7, `
		G4:6 A4:2 G4:4  E4:12  G4:6 A4:2 G4:4  E4:12
		D5:8 D5:4  B4:12  C5:8 C5:4  G4:12
		A4:8 A4:4  C5:6 B4:2 A4:4  G4:6 A4:2 G4:4  E4:12
		A4:8 A4:4  C5:6 B4:2 A4:4  G4:6 A4:2 G4:4  E4:12
		D5:8 D5:4  F5:6 D5:2 B4:4  C5:12  E5:12
		C5:4 G4:4 E4:4  G4:6 F4:2 D4:4  C4:12`},
	{"O Come, All Ye Faithful", 7, `
		G4:4  G4:8 D4:4 G4:4  A4:8 D4:8  B4:4 A4:4 B4:4 C5:4  B4:8 A4:4 G4:4
		G4:8 F#4:4 E4:4  F#4:4 G4:4 A4:4 B4:4  F#4:8 E4:6 D4:2  D4:12 R:4
		D5:8 C5:4 B4:4  C5:8 B4:8  A4:4 B4:4 G4:4 A4:4  F#4:6 E4:2 D4:4 G4:4
		G4:4 F#4:4 G4:4 A4:4  G4:8 D4:4 B4:4  B4:4 A4:4 B4:4 C5:4  B4:8 A4:4 B4:4
		C5:4 B4:4 A4:4 G4:4  F#4:8 G4:4 C5:4  B4:8 A4:6 G4:2  G4:12`},
	{"Joy to the World", 9, `
		D5:4 C#5:3 B4:1  A4:6 G4:2  F#4:4 E4:4  D4:6 A4:2  B4:6 B4:2  C#5:6 C#5:2  D5:6 D5:2
		D5:2 C#5:2 B4:2 A4:2  A4:3 G4:1 F#4:2 D5:2  D5:2 C#5:2 B4:2 A4:2  A4:3 G4:1 F#4:2 F#4:2
		F#4:2 F#4:2 F#4:2 F#4:1 G4:1  A4:6 G4:1 F#4:1  E4:2 E4:2 E4:2 E4:1 F#4:1  G4:6 F#4:1 E4:1
		D4:2 D5:4 B4:2  A4:3 G4:1 F#4:2 G4:2  F#4:4 E4:4  D4:8`},
	{"Hark! The Herald Angels Sing", 6, `
		D4:4 G4:4 G4:6 F#4:2  G4:4 B4:4 B4:4 A4:4  D5:4 D5:4 D5:6 C5:2  B4:4 A4:4 B4:8
		D4:4 G4:4 G4:6 F#4:2  G4:4 B4:4 B4:4 A4:4  D5:4 A4:4 A4:6 F#4:2  F#4:4 E4:4 D4:8
		D5:4 D5:4 D5:4 G4:4  C5:4 B4:4 B4:4 A4:4  D5:4 D5:4 D5:4 G4:4  C5:4 B4:4 B4:4 A4:4
		E5:4 E5:4 E5:4 D5:4  C5:4 B4:4 C5:8  A4:4 B4:2 C5:2 D5:6 G4:2  G4:4 A4:4 B4:8
		E5:6 E5:2 E5:4 D5:4  C5:4 B4:4 C5:8  A4:4 B4:2 C5:2 D5:6 G4:2  G4:4 A4:4 G4:8`},
	{"The First Noel", 8, `
		F#4:2 E4:2  D4:6 E4:2 F#4:2 G4:2  A4:8 B4:2 C#5:2  D5:4 C#5:4 B4:4  A4:8 B4:2 C#5:2
		D5:4 C#5:4 B4:4  A4:4 B4:4 C#5:4  D5:4 A4:4 G4:4  F#4:8
		F#4:2 E4:2  D4:6 E4:2 F#4:2 G4:2  A4:8 B4:2 C#5:2  D5:4 C#5:4 B4:4  A4:8 B4:2 C#5:2
		D5:4 C#5:4 B4:4  A4:4 B4:4 C#5:4  D5:4 A4:4 G4:4  F#4:8
		F#4:2 E4:2  D4:6 E4:2 F#4:2 G4:2  A4:8 D5:2 C#5:2  B4:8 B4:4  A4:12
		D5:4 C#5:4 B4:4  A4:4 B4:4 C#5:4  D5:4 A4:4 G4:4  F#4:12`},
	{"God Rest Ye Merry, Gentlemen", 6, `
		E4:4  E4:4 B4:4 B4:4 A4:4  G4:4 F#4:4 E4:4 D4:4  E4:4 F#4:4 G4:4 A4:4  B4:12
		E4:4  E4:4 B4:4 B4:4 A4:4  G4:4 F#4:4 E4:4 D4:4  E4:4 F#4:4 G4:4 A4:4  B4:12
		B4:4  C5:4 A4:4 B4:4 C5:4  D5:4 E5:4 B4:4 A4:4  G4:4 E4:4 F#4:4 G4:4  A4:8
		G4:4 A4:4  B4:8 C5:4 B4:4  B4:4 A4:4 G4:4 F#4:4  E4:8 G4:2 F#4:2 E4:4  A4:8
		G4:4 A4:4  B4:4 C5:4 D5:4 E5:4  B4:4 A4:4 G4:4 F#4:4  E4:12`},
	{"Good King Wenceslas", 6, `
		G4:4 G4:4 G4:4 A4:4  G4:4 G4:4 D4:8  E4:4 D4:4 E4:4 F#4:4  G4:8 G4:8
		G4:4 G4:4 G4:4 A4:4  G4:4 G4:4 D4:8  E4:4 D4:4 E4:4 F#4:4  G4:8 G4:8
		D5:4 C5:4 B4:4 A4:4  B4:4 A4:4 G4:8  E4:4 D4:4 E4:4 F#4:4  G4:8 G4:8
		D4:4 D4:4 E4:4 F#4:4  G4:4 G4:4 A4:8  D5:4 C5:4 B4:4 A4:4  G4:8 C5:8  G4:16`},
	{"Angels We Have Heard on High", 6, `
		A4:4 A4:4 A4:4 C5:4  C5:6 A#4:2 A4:8  A4:4 G4:4 A4:4 C5:4  A4:6 G4:2 F4:8
		A4:4 A4:4 A4:4 C5:4  C5:6 A#4:2 A4:8  A4:4 G4:4 A4:4 C5:4  A4:6 G4:2 F4:8
		C5:8 D5:2 C5:2 A#4:2 A4:2  A#4:8 C5:2 A#4:2 A4:2 G4:2  A4:8 A#4:2 A4:2 G4:2 F4:2
		G4:6 C4:2 C4:8  F4:4 G4:4 A4:4 A#4:4  A4:8 G4:8
		C5:8 D5:2 C5:2 A#4:2 A4:2  A#4:8 C5:2 A#4:2 A4:2 G4:2  A4:8 A#4:2 A4:2 G4:2 F4:2
		G4:6 C4:2 C4:8  F4:4 G4:4 A4:4 A#4:4  A4:8 G4:8  F4:16`},
}

type written struct {
	hz    float64 // 0 is a rest
	ticks int
}

// score reads a carol's melody.
func (c carol) score(t *testing.T) []written {
	t.Helper()
	steps := map[string]int{"C": 0, "C#": 1, "D": 2, "D#": 3, "E": 4, "F": 5, "F#": 6, "G": 7, "G#": 8, "A": 9, "A#": 10, "B": 11}
	var out []written
	for _, f := range strings.Fields(c.melody) {
		name, length, _ := strings.Cut(f, ":")
		n, err := strconv.Atoi(length)
		if err != nil {
			t.Fatalf("%q", f)
		}
		w := written{ticks: n * c.tempo}
		if name != "R" {
			octave := int(name[len(name)-1] - '0')
			step, ok := steps[name[:len(name)-1]]
			if !ok {
				t.Fatalf("%q", f)
			}
			w.hz = 440 * math.Pow(2, float64(octave*12+step-(4*12+9))/12)
		}
		out = append(out, w)
	}
	return out
}

// ear hears the notes, and renders the sound when a test asks for it.
type ear struct {
	soundtest.Ear
	all, melody, bass *recording
}

func (e *ear) Store(cycle uint64, reg uint8, value byte) {
	e.Ear.Store(cycle, reg, value)
	e.all.store(cycle, reg, value)
	// The melody alone, without the room, shows what its pipes do. The bass
	// is alone too.
	v := reg / sound.VoiceStride
	if shared := v >= sound.Voices && reg != sound.RegRoom; shared || v == 0 {
		e.melody.store(cycle, reg, value)
	}
	if v >= sound.Voices || v == 2 {
		e.bass.store(cycle, reg, value)
	}
}

// recording is the samples a sound makes. A nil recording keeps none.
type recording struct {
	*sound.Renderer
	start   uint64
	samples []int16
}

func newRecording(start uint64) *recording {
	r := &recording{start: start}
	r.Renderer = sound.NewRenderer(hz, start, r)
	return r
}

func (r *recording) store(cycle uint64, reg uint8, value byte) {
	if r != nil {
		r.Store(cycle, reg, value)
	}
}

func (r *recording) WriteSamples(s []int16) error {
	r.samples = append(r.samples, s...)
	return nil
}

// peak is the loudest sample from one cycle to another.
func (r *recording) peak(from, to uint64) int {
	at := func(cycle uint64) int { return min(len(r.samples), int((cycle-r.start)*sound.Rate/hz)) }
	top := 0
	for _, v := range r.samples[at(from):at(to)] {
		top = max(top, int(v), -int(v))
	}
	return top
}

// show runs a C example by its frames.
type show struct {
	*computer.Computer
	ear    ear
	start  uint64
	result cpu.Result
}

var hosted = computer.HostedOptions{Halts: true}

// evening is when the shows run unless a test says otherwise. The songs'
// order comes from the time.
var evening = time.Date(2026, 12, 24, 18, 30, 0, 0, time.UTC)

func startShow(t *testing.T, name string) *show { return startShowAt(t, name, evening) }

// startShowAt calls each prepare before the program's first instruction.
func startShowAt(t *testing.T, name string, at time.Time, prepare ...func(*show)) *show {
	t.Helper()
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", name))
	if err != nil {
		t.Fatal(err)
	}
	image, err := toolchain(t).Compile(src)
	if err != nil {
		t.Fatal(err)
	}
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.SetNow(func() time.Time { return at })
	s := &show{Computer: m}
	m.SetSound(&s.ear)
	copy(m.CPU.Memory[0x0A00:], image[2:])
	m.CPU.PC = caller
	s.start = m.CPU.Cycles
	for _, f := range prepare {
		f(s)
	}
	s.result = computer.CallFromMemory(m.CPU, 0x0A00, hosted)
	return s
}

// frame runs to the next frame, or returns false when the program returned.
func (s *show) frame(t *testing.T) bool {
	t.Helper()
	for {
		if s.result.Stop == "pause" && s.CPU.Memory[computer.ReqByte] == closeFiles {
			// The shell host closes a program's files as it ends.
			s.CPU.Memory[computer.ReqByte] = 0
			s.result.Stop = "halt"
		}
		if s.result.Stop != "halt" && s.result.Stop != "brk" {
			if s.result.Stop != "rts" {
				t.Fatalf("stopped at $%04X: %s, request %d", s.CPU.PC, s.result.Stop, s.CPU.Memory[computer.ReqByte])
			}
			return false
		}
		s.result = computer.RunHosted(s.CPU, caller, hosted)
		if s.result.Stop == "brk" {
			return true
		}
	}
}

// ready runs a program that has not shown a frame yet to its first one.
func (s *show) ready(t *testing.T) {
	t.Helper()
	if s.result.Stop != "brk" && !s.frame(t) {
		t.Fatal("no frame")
	}
}

func near(got, want uint64) bool { return got+slack > want && got < want+slack }

// checkMelody compares a song that starts at note from with its score, and
// returns the notes it used and the cycles from its start to its end.
func checkMelody(t *testing.T, c carol, heard []soundtest.Note) (used int, length uint64) {
	t.Helper()
	var at uint64
	first := heard[0].Start
	for i, w := range c.score(t) {
		if w.hz != 0 {
			if used == len(heard) {
				t.Fatalf("%s: only %d notes", c.title, used)
			}
			n := heard[used]
			if f := hz / float64(n.Period); math.Abs(f/w.hz-1) > 0.01 {
				t.Fatalf("%s: note %d is %.1f Hz, want %.1f", c.title, i, f, w.hz)
			}
			if !near(n.Start-first, at) {
				t.Fatalf("%s: note %d starts at tick %.2f, want %d", c.title, i, float64(n.Start-first)/jiffy, at/jiffy)
			}
			// Starts are exact to 2 ms. A release fades, so its time matters
			// less, and a note may let go early when the next one repeats it.
			held, early := uint64(w.ticks)*jiffy, uint64(0)
			if used+1 < len(heard) && heard[used+1].Period == n.Period {
				early = breath
			}
			if got := n.End - n.Start; got > held+2*slack || got+2*slack+early < held {
				t.Fatalf("%s: note %d lasts %d cycles, want %d", c.title, i, n.End-n.Start, held)
			}
			used++
		}
		at += uint64(w.ticks) * jiffy
	}
	return used, at
}

// checkHarmony checks voice 2 against a song's melody and returns the notes
// it used.
func checkHarmony(t *testing.T, c carol, melody, harmony []soundtest.Note, length uint64) int {
	t.Helper()
	first, used := melody[0].Start, 0
	var together uint64
	for used < len(harmony) && harmony[used].Start < first+length-slack {
		h := harmony[used]
		for _, n := range melody {
			from, to := max(n.Start, h.Start), min(n.End, h.End)
			if n.Period != h.Period && from < to {
				together += to - from
			}
			// Notes on the same tick start together.
			d := max(n.Start, h.Start) - min(n.Start, h.Start)
			if d > slack && d < jiffy/2 {
				t.Fatalf("%s: parts are %d cycles apart", c.title, d)
			}
		}
		used++
	}
	if used == 0 || 2*together < length {
		t.Fatalf("%s: %d harmony notes sound with the melody for %d of %d cycles", c.title, used, together, length)
	}
	if last, end := harmony[used-1], melody[len(melody)-1]; !near(last.End, end.End) {
		t.Fatalf("%s: parts end %d cycles apart", c.title, int64(last.End)-int64(end.End))
	}
	return used
}

// nextCarol finds the carol whose melody starts the notes.
func nextCarol(t *testing.T, heard []soundtest.Note) carol {
	t.Helper()
	for _, c := range carols {
		i, same := 0, true
		for _, w := range c.score(t) {
			if w.hz == 0 {
				continue
			}
			if i == len(heard) || math.Abs(hz/float64(heard[i].Period)/w.hz-1) > 0.01 {
				same = false
				break
			}
			i++
		}
		if same {
			return c
		}
	}
	t.Fatalf("no carol starts with %v", heard[:min(8, len(heard))])
	return carol{}
}

// round checks one song after another until every carol has played once, and
// returns their titles and the notes that follow.
func round(t *testing.T, melody, harmony []soundtest.Note) (order []string, m, h []soundtest.Note) {
	t.Helper()
	for range carols {
		c := nextCarol(t, melody)
		if slices.Contains(order, c.title) {
			t.Fatalf("%s again after %q", c.title, order)
		}
		order = append(order, c.title)
		used, length := checkMelody(t, c, melody)
		played := checkHarmony(t, c, melody[:used], harmony, length)
		melody, harmony = melody[used:], harmony[played:]
	}
	return order, melody, harmony
}

func TestCarolsPlaysEverySongOnceInHarmony(t *testing.T) {
	if len(carols) != 12 {
		t.Fatalf("%d carols", len(carols))
	}
	s := startShow(t, "carols.c")
	var shown []string
	for s.frame(t) {
		text := string(s.Text()[0x0400:0x0b80])
		for _, c := range carols {
			if strings.Contains(text, c.title) && !slices.Contains(shown, c.title) {
				shown = append(shown, c.title)
			}
		}
	}
	if s.ear.On[0] || s.ear.On[1] || cpu.Load(s.CPU, computer.TMRCtl) != 0 {
		t.Fatal("sound or timer left on")
	}
	order, melody, harmony := round(t, s.ear.Notes[0], s.ear.Notes[1])
	if !slices.Equal(shown, order) {
		t.Fatalf("showed %q, played %q", shown, order)
	}
	if len(melody) != 0 || len(harmony) != 0 {
		t.Fatalf("%d and %d notes too many", len(melody), len(harmony))
	}
}

// Notes run into each other: each starts an attack of its own, and the sound
// never stops while one is held. The last one fades out before the end.
func TestCarolsNotesFadeInsteadOfStopping(t *testing.T) {
	s := startShowAt(t, "carols.c", evening, func(s *show) {
		s.ear.all, s.ear.melody = newRecording(s.start), newRecording(s.start)
	})
	for s.frame(t) {
		continue
	}
	s.ear.all.Advance(s.CPU.Cycles)
	s.ear.melody.Advance(s.CPU.Cycles)
	const window = jiffy / 4
	repeats := 0
	notes := s.ear.Notes[0]
	for i, n := range notes {
		for from := n.Start + window; from+window < n.End; from += window {
			if p := s.ear.melody.peak(from, from+window); p < sound.Amplitude/8 {
				t.Fatalf("note %d falls to %d", i, p)
			}
		}
		if i == 0 || notes[i-1].Period != n.Period || n.Start-notes[i-1].End > breath {
			continue
		}
		repeats++
		before := s.ear.melody.peak(n.Start-jiffy, n.Start-window)
		if after := s.ear.melody.peak(n.Start, n.Start+2*jiffy); after*10 < before*12 {
			t.Fatalf("note %d repeats at %d after %d, which is not heard", i, after, before)
		}
	}
	if repeats < 100 {
		t.Fatalf("only %d repeated notes", repeats)
	}
	end := s.CPU.Cycles
	if p := s.ear.all.peak(end-2*jiffy, end); p > sound.Amplitude/1000 {
		t.Fatalf("still at %d when the program returns", p)
	}
}

// The pedal keeps going under both parts, in tune with the harmony.
func TestCarolsHaveAPedalBass(t *testing.T) {
	s := startShow(t, "carols.c")
	for s.frame(t) {
		continue
	}
	melody, harmony, bass := s.ear.Notes[0], s.ear.Notes[1], s.ear.Notes[2]
	if s.ear.On[2] || len(bass) == 0 {
		t.Fatalf("%d bass notes, left on %v", len(bass), s.ear.On[2])
	}
	for range carols {
		c := nextCarol(t, melody)
		used, length := checkMelody(t, c, melody)
		start, end := melody[0].Start, melody[used-1].End
		var sounds, both, sweet uint64
		n := 0
		for ; n < len(bass) && bass[n].Start < start+length-slack; n++ {
			b := bass[n]
			if f := hz / float64(b.Period); f < 65 || f > 160 {
				t.Errorf("%s: bass note %d is %.1f Hz", c.title, n, f)
			}
			sounds += b.End - b.Start
			for _, m := range melody[:used] {
				if m.Start < b.End && b.Start < m.End && m.Period >= b.Period {
					t.Errorf("%s: bass note %d is above the melody", c.title, n)
				}
			}
			for _, h := range harmony {
				from, to := max(h.Start, b.Start), min(h.End, b.End)
				if from >= to {
					continue
				}
				if h.Period >= b.Period {
					t.Errorf("%s: bass note %d is above the harmony", c.title, n)
				}
				both += to - from
				step := int(math.Round(12*math.Log2(float64(b.Period)/float64(h.Period)))) % 12
				if slices.Contains([]int{0, 3, 4, 7, 8, 9}, step) {
					sweet += to - from
				}
			}
		}
		if n == 0 || 4*sounds < 3*(end-start) || 4*sweet < 3*both {
			t.Fatalf("%s: %d bass notes sound for %d of %d cycles, sweet for %d of %d", c.title, n, sounds, end-start, sweet, both)
		}
		if last := bass[n-1]; !near(last.End, end) {
			t.Errorf("%s: bass ends %d cycles off", c.title, int64(last.End)-int64(end))
		}
		for len(harmony) > 0 && harmony[0].Start < start+length-slack {
			harmony = harmony[1:]
		}
		melody, bass = melody[used:], bass[n:]
	}
	if len(bass) != 0 {
		t.Fatalf("%d bass notes too many", len(bass))
	}
}

func TestCarolsSoundLikeAnOrgan(t *testing.T) {
	s := startShowAt(t, "carols.c", evening, func(s *show) {
		s.ear.all, s.ear.melody = newRecording(s.start), newRecording(s.start)
	})
	for s.frame(t) {
		continue
	}
	s.ear.all.Advance(s.CPU.Cycles)
	s.ear.melody.Advance(s.CPU.Cycles)
	held := 0
	for i, n := range s.ear.Notes[0] {
		if n.End-n.Start < 35*jiffy {
			continue
		}
		held++
		early, late := s.ear.melody.peak(n.Start+15*jiffy, n.Start+18*jiffy), s.ear.melody.peak(n.End-3*jiffy, n.End)
		if late*5 < early*4 || late*4 > early*5 {
			t.Fatalf("held note %d goes from %d to %d", i, early, late)
		}
	}
	if held < 50 {
		t.Fatalf("only %d held notes", held)
	}
	last := s.ear.Notes[0][len(s.ear.Notes[0])-1].End
	if p := s.ear.all.peak(last+55*jiffy, last+60*jiffy); p == 0 {
		t.Fatal("the last chord fades in less than a second")
	}
}

func TestCarolsFillACathedral(t *testing.T) {
	s := startShowAt(t, "carols.c", evening, func(s *show) {
		s.ear.all, s.ear.bass = newRecording(s.start), newRecording(s.start)
	})
	for s.frame(t) {
		continue
	}
	s.ear.all.Advance(s.CPU.Cycles)
	s.ear.bass.Advance(s.CPU.Cycles)
	// The pipes have let go 1.5 s after the last note; the room rings on.
	notes := s.ear.Notes[0]
	last := notes[len(notes)-1].End
	if p := s.ear.all.peak(last+150*jiffy, last+156*jiffy); p < sound.Amplitude/100 {
		t.Fatalf("the room is at %d 2.5 s after the last note", p)
	}
	loudest := s.ear.all.peak(s.start, s.CPU.Cycles)
	t.Logf("the loudest sample is %d of %d", loudest, math.MaxInt16)
	if loudest >= math.MaxInt16 {
		t.Fatal("clips")
	}
	// The bass makes most of what is below 160 Hz.
	low := func(samples []int16) float64 {
		var a, b, sum float64
		const k = 2 * math.Pi * 160 / sound.Rate
		for _, v := range samples {
			a += k * (float64(v) - a)
			b += k * (a - b)
			sum += b * b
		}
		return sum
	}
	share := 100 * low(s.ear.bass.samples) / low(s.ear.all.samples)
	t.Logf("the bass is %.0f%% of the low sound", share)
	if share < 50 {
		t.Fatal("the bass is weak")
	}
}

// The order follows the clock, so runs a second apart differ.
func TestCarolsShufflesByTheTime(t *testing.T) {
	first := map[string]bool{}
	orders := map[string]bool{}
	for i := range 12 {
		s := startShowAt(t, "carols.c", evening.Add(time.Duration(i)*time.Second))
		for s.frame(t) {
			continue
		}
		order, _, _ := round(t, s.ear.Notes[0], s.ear.Notes[1])
		first[order[0]] = true
		orders[strings.Join(order, ";")] = true
	}
	if len(orders) != 12 || len(first) < 4 {
		t.Fatalf("%d orders with %d opening songs in 12 runs", len(orders), len(first))
	}
}

// quits presses a key in the middle of a note.
func quits(t *testing.T, name string) *show {
	t.Helper()
	s := startShow(t, name)
	s.ready(t)
	for !s.ear.On[0] || s.CPU.Cycles-s.ear.Notes[0][0].Start < 5*jiffy {
		if !s.frame(t) {
			t.Fatal("ended early")
		}
	}
	pressed := s.CPU.Cycles
	s.CPU.Memory[0x27] = 'x' | 0x80
	for s.frame(t) {
		if s.CPU.Cycles-pressed > 2*jiffy {
			t.Fatal("still running after two ticks")
		}
	}
	if s.CPU.Cycles-pressed > 2*jiffy {
		t.Fatalf("took %d cycles", s.CPU.Cycles-pressed)
	}
	if s.ear.On[0] || s.ear.On[1] {
		t.Fatal("sound left on")
	}
	if cpu.Load(s.CPU, computer.TMRCtl) != 0 || s.CPU.Memory[0x27] != 0 || s.CPU.Memory[0x28] != 0 {
		t.Fatalf("TMRCTL %02X KEYLAT %02X VIDMOD %02X", cpu.Load(s.CPU, computer.TMRCtl), s.CPU.Memory[0x27], s.CPU.Memory[0x28])
	}
	return s
}

func TestAKeyQuitsCarols(t *testing.T) { quits(t, "carols.c") }

// Palette slots xmas.c draws with.
const (
	slotSnow   = 17
	slotGreen  = 18
	slotEdge   = 19
	slotTrunk  = 20
	slotStar   = 21
	slotGift   = 22 // and the next two
	slotIron   = 28
	slotRed    = 29
	slotSmoke  = 30
	slotWood   = 31
	slotLight  = 32 // and the next three
	slotMeteor = 36 // head to tail, and the next three
	slotShine  = 40 // the Christmas star, outer glow to middle, and the next three
	slotSky    = 16
	slotWhite  = 26
	giftColors = 3
	lights     = 4
	shades     = 4
)

func isMeteor(v byte) bool { return v >= slotMeteor && v < slotMeteor+shades }

// rows returns the first and last row that holds a slot, and its middle
// column.
func (s *show) rows(t *testing.T, slot byte) (top, bottom, middle int) {
	t.Helper()
	page := s.Bank(computer.Hires1)[:320*200]
	top, left, right := -1, 320, -1
	for i, v := range page {
		if v != slot {
			continue
		}
		if top < 0 {
			top = i / 320
		}
		bottom = i / 320
		left, right = min(left, i%320), max(right, i%320)
	}
	if top < 0 {
		t.Fatalf("slot %d is not on the page", slot)
	}
	return top, bottom, (left + right) / 2
}

// blobs counts the separate areas of the light slots.
func (s *show) blobs() int {
	page := slices.Clone(s.Bank(computer.Hires1)[:320*200])
	isLight := func(v byte) bool { return v >= slotLight && v < slotLight+lights }
	n := 0
	for i := range page {
		if !isLight(page[i]) {
			continue
		}
		n++
		for todo := []int{i}; len(todo) > 0; {
			p := todo[len(todo)-1]
			todo = todo[:len(todo)-1]
			if p < 0 || p >= len(page) || !isLight(page[p]) {
				continue
			}
			page[p] = 0
			todo = append(todo, p-1, p+1, p-320, p+320)
		}
	}
	return n
}

func TestXmasDrawsTheTreeBeforeItsFirstFrame(t *testing.T) {
	s := startShow(t, "xmas.c")
	for s.result.Stop == "halt" {
		s.result = computer.RunHosted(s.CPU, caller, hosted)
	}
	if s.result.Stop != "brk" {
		t.Fatalf("stop %s", s.result.Stop)
	}
	took := s.CPU.Cycles - s.start
	t.Logf("first frame after %.2f s", float64(took)/hz)
	if took > 5*hz {
		t.Fatalf("%d cycles to the first frame", took)
	}
	if s.CPU.Memory[0x28] != 1 {
		t.Fatal("not in bitmap mode")
	}
	starTop, _, starMiddle := s.rows(t, slotStar)
	treeTop, treeBottom, treeMiddle := s.rows(t, slotGreen)
	trunkTop, _, _ := s.rows(t, slotTrunk)
	if starTop >= treeTop || starMiddle != 160 || treeMiddle != 160 || trunkTop <= treeBottom {
		t.Fatalf("star %d (col %d), tree %d-%d (col %d), trunk %d", starTop, starMiddle, treeTop, treeBottom, treeMiddle, trunkTop)
	}
	_, edgeBottom, _ := s.rows(t, slotEdge)
	for g := range giftColors {
		if top, _, _ := s.rows(t, byte(slotGift+g)); top <= max(treeBottom, edgeBottom) {
			t.Fatalf("gift %d starts at row %d, the tree ends at %d", g, top, max(treeBottom, edgeBottom))
		}
	}
	if n := s.blobs(); n < 12 {
		t.Fatalf("%d lights", n)
	}
	// A tier ends where the outline steps in.
	page, tiers, last := s.Bank(computer.Hires1), 1, 0
	for y := treeTop; y <= edgeBottom; y++ {
		width := 0
		for x := range 320 {
			if v := page[y*320+x]; v == slotGreen || v == slotEdge || v >= slotLight && v < slotLight+lights {
				width++
			}
		}
		if width < last-10 {
			tiers++
		}
		last = width
	}
	if tiers < 3 {
		t.Fatalf("%d tiers", tiers)
	}
}

// readLine reads a centered line of the hires font back from the page.
func (s *show) readLine(top, length int) string {
	page, bank := s.Bank(computer.Hires1), s.Text()
	sky := page[0]
	left := (320 - 8*length) / 2
	var out strings.Builder
	for i := range length {
		found := byte('?')
		for c := byte(' '); c < 0x7f; c++ {
			same := true
			for y := range 8 {
				var bits byte
				for x := range 8 {
					bits <<= 1
					if page[(top+y)*320+left+8*i+x] != sky {
						bits |= 1
					}
				}
				same = same && bits == bank[0xf800+8*(int(c)-32)+y]
			}
			if same {
				found = c
				break
			}
		}
		out.WriteByte(found)
	}
	return out.String()
}

// runs returns the first and last column of each stretch of slot in row y
// that is at least wide columns.
func (s *show) runs(y int, slot byte, wide int) (out [][2]int) {
	page := s.Bank(computer.Hires1)
	for x := 0; x < 320; x++ {
		from := x
		for x < 320 && page[y*320+x] == slot {
			x++
		}
		if x-from >= wide {
			out = append(out, [2]int{from, x - 1})
		}
	}
	return out
}

// The train runs left to right: locomotive, tender, three flatcars, caboose.
func TestXmasTrainCarriesTheGifts(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	page := s.Bank(computer.Hires1)
	_, treeBottom, _ := s.rows(t, slotEdge)
	deck, _, _ := s.rows(t, slotWood)
	if deck <= treeBottom {
		t.Fatalf("decks at row %d, tree ends at %d", deck, treeBottom)
	}
	cars := s.runs(deck, slotWood, 30)
	if len(cars) != 3 {
		t.Fatalf("%d flatcars: %v", len(cars), cars)
	}
	// Every gift stands on a car, and every car has one.
	loaded := [3]bool{}
	for i, v := range page[:320*200] {
		if v < slotGift || v >= slotGift+giftColors {
			continue
		}
		on := slices.IndexFunc(cars, func(c [2]int) bool { return i%320 >= c[0] && i%320 <= c[1] })
		if on < 0 || i/320 >= deck {
			t.Fatalf("gift at column %d, row %d is not on a car", i%320, i/320)
		}
		loaded[on] = true
	}
	if loaded != [3]bool{true, true, true} {
		t.Fatalf("loaded cars %v", loaded)
	}
	red := func(from, to int) (n int) {
		for y := treeBottom + 1; y < 200; y++ {
			for x := from; x < to; x++ {
				if page[y*320+x] == slotRed {
					n++
				}
			}
		}
		return n
	}
	if red(0, cars[0][0]) < 100 || red(cars[2][1]+1, 320) < 300 || red(cars[0][0], cars[2][1]) != 0 {
		t.Fatal("no red cab at the front or no red caboose at the back")
	}
	_, smokeBottom, smokeMiddle := s.rows(t, slotSmoke)
	ironTop, _, _ := s.rows(t, slotIron)
	if smokeBottom >= ironTop || smokeMiddle >= cars[0][0] {
		t.Fatalf("smoke ends at row %d, column %d", smokeBottom, smokeMiddle)
	}
}

func TestXmasGreetsAboveTheStar(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	star, _, _ := s.rows(t, slotStar)
	for _, line := range []struct {
		top  int
		text string
	}{{2, "Merry Christmas and Happy New Year,"}, {12, "Great Northern JJ"}} {
		if got := s.readLine(line.top, len(line.text)); got != line.text {
			t.Errorf("row %d reads %q, want %q", line.top, got, line.text)
		}
		if line.top+8 > star {
			t.Errorf("row %d runs into the star at row %d", line.top, star)
		}
	}
}

// The rows the train drives through. Nothing but smoke may change elsewhere.
const (
	bandTop    = 158
	bandBottom = 195
)

// differs describes the first pixel outside the train's rows that changed,
// other than where smoke is or was, or a shooting star is in the open sky.
func differs(before, after []byte) string {
	for i := range before {
		if y := i / 320; y >= bandTop && y <= bandBottom {
			continue
		}
		if isMeteor(after[i]) && (before[i] == slotSky || before[i] == slotWhite) {
			continue
		}
		if before[i] != after[i] && before[i] != slotSmoke && after[i] != slotSmoke {
			return fmt.Sprintf("column %d, row %d went from %d to %d", i%320, i/320, before[i], after[i])
		}
	}
	return ""
}

// The train leaves on the left, comes back on the right and passes its first
// place again, and nothing it or its smoke covered is left changed.
func TestXmasTrainDrivesRoundAndRound(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	screen := func() []byte { return s.Bank(computer.Hires1)[:320*200] }
	band := func() []byte { return screen()[bandTop*320 : (bandBottom+1)*320] }
	first, station := slices.Clone(screen()), slices.Clone(band())
	deck, _, _ := s.rows(t, slotWood)
	start := s.runs(deck, slotWood, 30)[0][0]

	for range 60 {
		s.frame(t)
	}
	if moved := start - s.runs(deck, slotWood, 30)[0][0]; moved < 25 || moved > 35 {
		t.Fatalf("moved %d columns to the left in a second", moved)
	}
	gone, back := 0, 0
	for f := range 60 * 60 {
		s.frame(t)
		if f%10 == 0 {
			if d := differs(first, screen()); d != "" {
				t.Fatalf("frame %d: %s", f, d)
			}
		}
		empty := !slices.ContainsFunc(band(), func(v byte) bool { return v != slotSnow })
		if empty && gone == back {
			gone++
		}
		if gone > back && slices.Equal(band(), station) {
			back++
		}
	}
	if back < 2 {
		t.Fatalf("left %d times and came back %d times in a minute", gone, back)
	}
}

func TestXmasLightsBlinkByPalette(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	page := slices.Clone(s.Bank(computer.Hires1)[:320*200])
	pal := func(from, n int) []byte { return slices.Clone(s.Text()[0x1300+4*from : 0x1300+4*(from+n)]) }
	textColors := pal(0, 16)
	var history [lights][][]byte
	for range 61 {
		for g := range history {
			history[g] = append(history[g], pal(slotLight+g, 1))
		}
		s.frame(t)
	}
	level := func(c []byte) int { return int(c[0]) + int(c[1]) + int(c[2]) }
	mixed := false
	for g, h := range history {
		lo, hi := h[0], h[0]
		for _, c := range h {
			if level(c) < level(lo) {
				lo = c
			}
			if level(c) > level(hi) {
				hi = c
			}
		}
		if level(lo) == level(hi) {
			t.Fatalf("group %d did not blink", g)
		}
		for f := range h {
			other := history[(g+1)%lights]
			mixed = mixed || slices.Equal(h[f], hi) && slices.ContainsFunc(other, func(c []byte) bool { return level(c) > level(other[f]) })
		}
	}
	if !mixed {
		t.Fatal("all groups change together")
	}
	if d := differs(page, s.Bank(computer.Hires1)[:320*200]); d != "" {
		t.Fatal(d)
	}
	if !slices.Equal(textColors, pal(0, 16)) {
		t.Fatal("text colors changed")
	}
}

func TestXmasShufflesEachRoundInTime(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	total := 0
	for _, c := range carols {
		for _, w := range c.score(t) {
			if w.hz != 0 {
				total++
			}
		}
	}
	// Each pass wakes at a tick and must be done before the next one.
	var woke uint64
	s.CPU.OnStore = func(addr uint16, _ byte) {
		if addr == computer.TMRStat {
			woke = uint64(s.CPU.Cycles)
		}
	}
	ticks := cpu.Load(s.CPU, computer.TMRCnt)
	for len(s.ear.Notes[0]) < 2*total+1 {
		if !s.frame(t) {
			t.Fatal("ended")
		}
		if d := uint64(s.CPU.Cycles) - woke; d >= jiffy {
			t.Fatalf("a pass took %d cycles after note %d", d, len(s.ear.Notes[0]))
		}
		now := cpu.Load(s.CPU, computer.TMRCnt)
		if now != ticks+1 {
			t.Fatalf("tick %d followed tick %d after note %d", now, ticks, len(s.ear.Notes[0]))
		}
		ticks = now
	}
	s.CPU.OnStore = nil
	one, melody, harmony := round(t, s.ear.Notes[0], s.ear.Notes[1])
	two, _, _ := round(t, melody, harmony)
	if slices.Equal(one, two) || one[len(one)-1] == two[0] {
		t.Fatalf("rounds %q and %q", one, two)
	}

	// At the same time of day carols plays the same songs the same way.
	c := startShow(t, "carols.c")
	for c.frame(t) {
		continue
	}
	for v := range 2 {
		for i, a := range c.ear.Notes[v] {
			if b := s.ear.Notes[v][i]; a.Period != b.Period || !near(a.End-a.Start, b.End-b.Start) {
				t.Fatalf("voice %d note %d: %v in carols, %v in xmas", v+1, i, a, b)
			}
		}
	}
}

// A round never opens with the song that closed the one before.
func TestXmasNeverRepeatsASongAcrossRounds(t *testing.T) {
	for i := range 24 {
		t.Run(fmt.Sprintf("minute %d", i), func(t *testing.T) {
			t.Parallel()
			s := startShowAt(t, "xmas.c", evening.Add(time.Duration(i)*time.Minute))
			s.ready(t)
			var order []string
			var from int
			for len(order) < len(carols)+1 {
				if !s.frame(t) {
					t.Fatal("ended")
				}
				// Half a second of silence is the pause between songs.
				v := s.ear.Notes[0]
				if s.ear.On[0] || len(v) == from || s.CPU.Cycles-v[len(v)-1].End < 35*jiffy {
					continue
				}
				order = append(order, nextCarol(t, v[from:]).title)
				from = len(v)
			}
			if order[len(carols)-1] == order[len(carols)] {
				t.Fatalf("%q twice in a row", order[len(carols)])
			}
		})
	}
}

func TestAKeyQuitsXmas(t *testing.T) { quits(t, "xmas.c") }

const (
	trainWide  = 292 // the picture's columns on page 2
	trainStart = 10  // its left column at the first frame
)

// Each step moves the train with one memory-manager command, and the page is
// the one a copy for each row would leave.
func TestXmasTrainMovesWithOneCommand(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	band := func(bank int) []byte { return s.Bank(bank)[bandTop*320 : (bandBottom+1)*320] }
	picture, want := slices.Clone(band(computer.Hires2)), slices.Clone(band(computer.Hires1))
	commands := 0
	s.CPU.OnStore = func(addr uint16, cmd byte) {
		if addr == computer.MMCmd && cmd >= computer.MMCopy {
			dst := int(cpu.Load(s.CPU, computer.MMDst)) | int(cpu.Load(s.CPU, computer.MMDst+1))<<8
			if y := dst / 320; y >= bandTop && y <= bandBottom && cpu.Load(s.CPU, computer.MMDBank) == computer.Hires1 {
				commands++
			}
		}
	}
	left, offLeft, offRight := trainStart, false, false
	for f := range 60 * 25 {
		before := commands
		s.frame(t)
		page := band(computer.Hires1)
		if f%2 == 0 { // the smoke's turn
			if commands != before || !slices.Equal(page, want) {
				t.Fatalf("frame %d: the train's rows changed", f)
			}
			continue
		}
		if left--; left < -trainWide {
			left = 320
		}
		moves := 1
		if left == 320 || left == -trainWide {
			moves = 0 // all of it is off the page
		}
		if commands != before+moves {
			t.Fatalf("frame %d: %d commands, want %d", f, commands-before, moves)
		}
		offLeft, offRight = offLeft || left < 0, offRight || left+trainWide > 320 && left < 320
		for i := range want {
			if x := i%320 - left; x >= 0 && x < trainWide {
				want[i] = picture[i-i%320+x]
			}
		}
		if !slices.Equal(page, want) {
			t.Fatalf("frame %d: the page is wrong with the train at column %d", f, left)
		}
	}
	if !offLeft || !offRight {
		t.Fatal("the train did not cross both edges")
	}
}

// Shooting stars cross the sky on both sides of the tree, a streak at a time,
// down and to the left, and leave the sky as it was.
func TestXmasShootingStars(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	first := slices.Clone(s.Bank(computer.Hires1)[:320*200])
	type streak struct{ fromX, fromY, toX, toY, frames int }
	var seen []streak
	flying := false
	for f := range 60 * 60 {
		s.frame(t)
		page := s.Bank(computer.Hires1)[:320*200]
		x, y, lit := 320, 0, 0
		for i, v := range page[:bandTop*320] {
			if isMeteor(v) {
				lit++
				x, y = min(x, i%320), max(y, i/320)
			}
		}
		if d := differs(first, page); d != "" {
			t.Fatalf("frame %d: %s", f, d)
		}
		switch {
		case lit == 0:
			flying = false
		case !flying:
			flying = true
			seen = append(seen, streak{x, y, x, y, 1})
		default:
			m := &seen[len(seen)-1]
			if x > m.toX || y < m.toY {
				t.Fatalf("frame %d: the head went from %d,%d to %d,%d", f, m.toX, m.toY, x, y)
			}
			m.toX, m.toY = x, y
			m.frames++
		}
	}
	if len(seen) < 8 || len(seen) > 30 {
		t.Fatalf("%d shooting stars in a minute", len(seen))
	}
	left, right := 0, 0
	for _, m := range seen[:len(seen)-1] {
		if m.fromX < 160 {
			left++
		} else {
			right++
		}
		if m.fromX-m.toX < 30 || m.toY-m.fromY < 10 || m.frames > 60 {
			t.Errorf("a shooting star went from %d,%d to %d,%d in %d frames", m.fromX, m.fromY, m.toX, m.toY, m.frames)
		}
	}
	if left == 0 || right == 0 {
		t.Fatalf("%d left and %d right of the tree", left, right)
	}
}

// The Christmas star has a white middle in a glow that swells and fades.
func TestXmasChristmasStarShines(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	page := s.Bank(computer.Hires1)
	top, bottom, middle := s.rows(t, slotShine+2) // the rays
	coreTop, coreBottom, coreMiddle := s.rows(t, slotShine+3)
	if middle != coreMiddle || coreTop <= top || coreBottom >= bottom || bottom-top < 40 {
		t.Fatalf("rays %d-%d (col %d), middle %d-%d (col %d)", top, bottom, middle, coreTop, coreBottom, coreMiddle)
	}
	tree, _, _ := s.rows(t, slotGreen)
	if row := (coreTop + coreBottom) / 2; top < 20 || row > tree+30 || page[row*320+middle] != slotShine+3 {
		t.Fatalf("the middle is at row %d", row)
	}
	level := func(slot int) int {
		c := s.Text()[0x1300+4*slot:]
		return int(c[0]) + int(c[1]) + int(c[2])
	}
	sky := level(slotSky)
	low, high, changes, last := 1000, 0, 0, level(slotShine+1)
	for range 60 * 6 {
		s.frame(t)
		if level(slotShine+3) < 740 {
			t.Fatal("the middle is not white")
		}
		glow := level(slotShine + 1)
		if glow <= sky || level(slotShine) <= sky || level(slotShine) >= glow {
			t.Fatalf("glow %d and %d on a sky of %d", level(slotShine), glow, sky)
		}
		if glow != last {
			changes++
		}
		low, high, last = min(low, glow), max(high, glow), glow
	}
	if high-low < 60 || changes < 12 {
		t.Fatalf("the glow goes from %d to %d in %d changes", low, high, changes)
	}
}
