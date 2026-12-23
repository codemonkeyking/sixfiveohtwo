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
)

const (
	hz         = 1_023_000
	jiffy      = 17050
	slack      = hz * 2 / 1000 // 2 ms
	gapTicks   = 2
	caller     = 0x0700 // where a program returns to
	closeFiles = 16     // SYSCLOSE, as the host sees it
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

type heardNote struct {
	start, end uint64
	period     uint16
}

// ear collects each voice's notes.
type ear struct {
	voices [2][]heardNote
	on     [2]bool
}

func (e *ear) Tone(cycle uint64, voice int, period uint16) {
	v := &e.voices[voice]
	if e.on[voice] {
		(*v)[len(*v)-1].end = cycle
	}
	e.on[voice] = period != 0
	if period != 0 {
		*v = append(*v, heardNote{start: cycle, period: period})
	}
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

func startShowAt(t *testing.T, name string, at time.Time) *show {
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
func checkMelody(t *testing.T, c carol, heard []heardNote) (used int, length uint64) {
	t.Helper()
	var at uint64
	first := heard[0].start
	for i, w := range c.score(t) {
		if w.hz != 0 {
			if used == len(heard) {
				t.Fatalf("%s: only %d notes", c.title, used)
			}
			n := heard[used]
			if f := hz / float64(n.period); math.Abs(f/w.hz-1) > 0.01 {
				t.Fatalf("%s: note %d is %.1f Hz, want %.1f", c.title, i, f, w.hz)
			}
			if !near(n.start-first, at) {
				t.Fatalf("%s: note %d starts at tick %.2f, want %d", c.title, i, float64(n.start-first)/jiffy, at/jiffy)
			}
			if held := uint64(w.ticks-gapTicks) * jiffy; !near(n.end-n.start, held) {
				t.Fatalf("%s: note %d lasts %d cycles, want %d", c.title, i, n.end-n.start, held)
			}
			used++
		}
		at += uint64(w.ticks) * jiffy
	}
	return used, at
}

// checkHarmony checks voice 2 against a song's melody and returns the notes
// it used.
func checkHarmony(t *testing.T, c carol, melody, harmony []heardNote, length uint64) int {
	t.Helper()
	first, used := melody[0].start, 0
	var together uint64
	for used < len(harmony) && harmony[used].start < first+length-slack {
		h := harmony[used]
		for _, n := range melody {
			from, to := max(n.start, h.start), min(n.end, h.end)
			if n.period != h.period && from < to {
				together += to - from
			}
			// Notes on the same tick start together.
			d := max(n.start, h.start) - min(n.start, h.start)
			if d > slack && d < jiffy/2 {
				t.Fatalf("%s: parts are %d cycles apart", c.title, d)
			}
		}
		used++
	}
	if used == 0 || 2*together < length {
		t.Fatalf("%s: %d harmony notes sound with the melody for %d of %d cycles", c.title, used, together, length)
	}
	if last, end := harmony[used-1], melody[len(melody)-1]; !near(last.end, end.end) {
		t.Fatalf("%s: parts end %d cycles apart", c.title, int64(last.end)-int64(end.end))
	}
	return used
}

// nextCarol finds the carol whose melody starts the notes.
func nextCarol(t *testing.T, heard []heardNote) carol {
	t.Helper()
	for _, c := range carols {
		i, same := 0, true
		for _, w := range c.score(t) {
			if w.hz == 0 {
				continue
			}
			if i == len(heard) || math.Abs(hz/float64(heard[i].period)/w.hz-1) > 0.01 {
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
func round(t *testing.T, melody, harmony []heardNote) (order []string, m, h []heardNote) {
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
	if s.ear.on[0] || s.ear.on[1] || cpu.Load(s.CPU, computer.TMRCtl) != 0 {
		t.Fatal("sound or timer left on")
	}
	order, melody, harmony := round(t, s.ear.voices[0], s.ear.voices[1])
	if !slices.Equal(shown, order) {
		t.Fatalf("showed %q, played %q", shown, order)
	}
	if len(melody) != 0 || len(harmony) != 0 {
		t.Fatalf("%d and %d notes too many", len(melody), len(harmony))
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
		order, _, _ := round(t, s.ear.voices[0], s.ear.voices[1])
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
	for !s.ear.on[0] || s.CPU.Cycles-s.ear.voices[0][0].start < 5*jiffy {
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
	if s.ear.on[0] || s.ear.on[1] {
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
	for len(s.ear.voices[0]) < 2*total+1 {
		if !s.frame(t) {
			t.Fatal("ended")
		}
		if d := uint64(s.CPU.Cycles) - woke; d >= jiffy {
			t.Fatalf("a pass took %d cycles after note %d", d, len(s.ear.voices[0]))
		}
		now := cpu.Load(s.CPU, computer.TMRCnt)
		if now != ticks+1 {
			t.Fatalf("tick %d followed tick %d after note %d", now, ticks, len(s.ear.voices[0]))
		}
		ticks = now
	}
	s.CPU.OnStore = nil
	one, melody, harmony := round(t, s.ear.voices[0], s.ear.voices[1])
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
		for i, a := range c.ear.voices[v] {
			if b := s.ear.voices[v][i]; a.period != b.period || !near(a.end-a.start, b.end-b.start) {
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
				v := s.ear.voices[0]
				if s.ear.on[0] || len(v) == from || s.CPU.Cycles-v[len(v)-1].end < 35*jiffy {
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
