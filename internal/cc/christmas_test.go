package cc_test

import (
	"math"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"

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
	{"O Christmas Tree", 8, `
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

func startShow(t *testing.T, name string) *show {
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

func TestCarolsPlaysFiveSongsInHarmony(t *testing.T) {
	s := startShow(t, "carols.c")
	seen := []string{}
	for s.frame(t) {
		text := string(s.Text()[0x0400:0x0b80])
		if n := len(seen); n < len(carols) && strings.Contains(text, carols[n].title) {
			seen = append(seen, carols[n].title)
			if n+1 < len(carols) && strings.Contains(text, carols[n+1].title) {
				t.Fatalf("%s shown early", carols[n+1].title)
			}
		}
	}
	if len(seen) != len(carols) {
		t.Fatalf("titles %q", seen)
	}
	if s.ear.on[0] || s.ear.on[1] || cpu.Load(s.CPU, computer.TMRCtl) != 0 {
		t.Fatal("sound or timer left on")
	}
	melody, harmony := s.ear.voices[0], s.ear.voices[1]
	for _, c := range carols {
		if len(melody) == 0 {
			t.Fatalf("%s is missing", c.title)
		}
		used, length := checkMelody(t, c, melody)
		played := checkHarmony(t, c, melody[:used], harmony, length)
		melody, harmony = melody[used:], harmony[played:]
	}
	if len(melody) != 0 || len(harmony) != 0 {
		t.Fatalf("%d and %d notes too many", len(melody), len(harmony))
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
	slotGreen  = 18
	slotEdge   = 19
	slotTrunk  = 20
	slotStar   = 21
	slotGift   = 22 // and the next two
	slotLight  = 32 // and the next three
	giftColors = 3
	lights     = 4
)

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
			t.Fatalf("present %d starts at row %d, the tree ends at %d", g, top, max(treeBottom, edgeBottom))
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

func TestXmasLightsBlinkWithoutDrawing(t *testing.T) {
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
	if !slices.Equal(page, s.Bank(computer.Hires1)[:320*200]) {
		t.Fatal("the page changed")
	}
	if !slices.Equal(textColors, pal(0, 16)) {
		t.Fatal("text colors changed")
	}
}

func TestXmasLoopsTheCarolsInTime(t *testing.T) {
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
	last := s.CPU.Cycles
	for len(s.ear.voices[0]) < total+4 {
		if !s.frame(t) {
			t.Fatal("ended")
		}
		// Each pass wakes at a tick, so frames are one tick apart.
		if d := s.CPU.Cycles - last; d > jiffy*3/2 {
			t.Fatalf("a pass took %d cycles after note %d", d, len(s.ear.voices[0]))
		}
		last = s.CPU.Cycles
	}
	melody := s.ear.voices[0]
	for _, c := range carols {
		used, _ := checkMelody(t, c, melody)
		melody = melody[used:]
	}
	for i := range 3 {
		if melody[i].period != s.ear.voices[0][i].period {
			t.Fatalf("second round starts with %v", melody[:3])
		}
	}

	c := startShow(t, "carols.c")
	for len(c.ear.voices[0]) < 50 && c.frame(t) {
		continue
	}
	for v := range 2 {
		for i := range min(40, len(c.ear.voices[v])-1) {
			a, b := c.ear.voices[v][i], s.ear.voices[v][i]
			if a.period != b.period || !near(a.end-a.start, b.end-b.start) {
				t.Fatalf("voice %d note %d: %v in carols, %v in xmas", v+1, i, a, b)
			}
		}
	}
}

func TestAKeyQuitsXmas(t *testing.T) { quits(t, "xmas.c") }
