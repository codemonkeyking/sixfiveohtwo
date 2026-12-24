package cc_test

import (
	"bytes"
	"encoding/binary"
	"fmt"
	"io"
	"math"
	"os"
	"path/filepath"
	"slices"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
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
	{"Away in a Manger", 8, `
		C5:4 C5:6 A#4:2 A4:4 A4:4 G4:4 F4:4 F4:4 E4:4 D4:4 C4:8 C4:4 C4:6 D4:2
		C4:4 C4:4 G4:4 E4:4 D4:4 C4:4 F4:4 A4:8 C5:4 C5:6 A#4:2 A4:4 A4:4 G4:4
		F4:4 F4:4 E4:4 D4:4 C4:8 C4:4 A#4:6 A4:2 G4:4 A4:4 G4:4 F4:4 G4:4 D4:4
		E4:4 F4:8`},
	{"What Child Is This?", 7, `
		E4:4 G4:8 A4:4 B4:6 C5:2 B4:4 A4:8 F#4:4 D4:6 E4:2 F#4:4 G4:8 E4:4 E4:6
		D#4:2 E4:4 F#4:8 D#4:4 B3:8 E4:4 G4:8 A4:4 B4:6 C5:2 B4:4 A4:8 F#4:4 D4:6
		E4:2 F#4:4 G4:6 F#4:2 E4:4 D#4:6 C#4:2 D#4:4 E4:12 E4:12 D5:12 D5:6 C#5:2 B4:4
		A4:8 F#4:4 D4:6 E4:2 F#4:4 G4:8 E4:4 E4:6 D#4:2 E4:4 F#4:8 D#4:4 B3:12 D5:12
		D5:6 C#5:2 B4:4 A4:8 F#4:4 D4:6 E4:2 F#4:4 G4:6 F#4:2 E4:4 D#4:6 C#4:2 D#4:4
		E4:8`},
	{"We Three Kings", 7, `
		B4:4 A4:2 G4:4 E4:2 F#4:2 G4:2 F#4:2 E4:6 B4:4 A4:2 G4:4 E4:2 F#4:2 G4:2
		F#4:2 E4:6 G4:4 G4:2 A4:4 A4:2 B4:4 B4:2 D5:2 C5:2 B4:2 A4:2 B4:2 A4:2
		G4:4 F#4:2 E4:12 F#4:12 G4:4 G4:2 G4:4 D4:2 G4:4 E4:2 G4:6 G4:4 G4:2 G4:4
		D4:2 G4:4 E4:2 G4:6 G4:4 G4:2 A4:4 B4:2 C5:4 B4:2 A4:4 B4:2 G4:4 G4:2
		G4:4 D4:2 G4:4 E4:2 G4:6`},
	{"The Holly and the Ivy", 7, `
		G4:2 G4:2 G4:2 G4:4 E5:4 D5:4 B4:6 G4:2 G4:2 G4:2 G4:4 E5:4 D5:8 D5:2
		C5:2 B4:2 A4:2 G4:4 B4:2 B4:2 E4:4 D4:4 G4:2 A4:2 B4:2 C5:2 B4:4 A4:4
		G4:10 G4:2 G4:2 G4:2 G4:4 E5:4 D5:4 B4:6 G4:2 G4:2 G4:2 G4:4 E5:4 D5:8
		D5:2 C5:2 B4:2 A4:2 G4:4 B4:2 B4:2 E4:4 D4:4 G4:2 A4:2 B4:2 C5:2 B4:4
		A4:4 G4:10`},
	{"Ding Dong Merrily on High", 6, `
		G4:4 G4:4 A4:2 G4:2 F#4:2 E4:2 D4:12 D4:4 E4:4 G4:4 G4:4 F#4:4 G4:8 G4:8
		G4:4 G4:4 A4:2 G4:2 F#4:2 E4:2 D4:12 D4:4 E4:4 G4:4 G4:4 F#4:4 G4:8 G4:8
		D5:6 C5:2 B4:2 C5:2 D5:2 B4:2 C5:6 B4:2 A4:2 B4:2 C5:2 A4:2 B4:6 A4:2
		G4:2 A4:2 B4:2 G4:2 A4:6 G4:2 F#4:2 G4:2 A4:2 F#4:2 G4:6 F#4:2 E4:2 F#4:2
		G4:2 E4:2 F#4:6 E4:2 D4:4 D4:4 E4:4 G4:4 G4:4 F#4:4 G4:8 G4:8 D5:6 C5:2
		B4:2 C5:2 D5:2 B4:2 C5:6 B4:2 A4:2 B4:2 C5:2 A4:2 B4:6 A4:2 G4:2 A4:2
		B4:2 G4:2 A4:6 G4:2 F#4:2 G4:2 A4:2 F#4:2 G4:6 F#4:2 E4:2 F#4:2 G4:2 E4:2
		F#4:6 E4:2 D4:4 D4:4 E4:4 G4:4 G4:4 F#4:4 G4:8 G4:8`},
	{"Good Christian Men, Rejoice", 6, `
		F4:2 F4:4 F4:2 A4:4 A#4:2 C5:4 D5:2 C5:4 C5:2 F4:4 F4:2 A4:4 A#4:2 C5:4
		D5:2 C5:6 C5:4 D5:2 C5:4 A#4:2 A4:6 F4:4 F4:2 G4:4 G4:2 A4:4 G4:2 F4:4
		G4:2 A4:4 A4:2 C5:4 D5:2 C5:4 A#4:2 A4:6 F4:4 F4:2 G4:4 G4:2 A4:4 G4:2
		F4:4 G4:2 A4:6 D4:4 D4:2 E4:4 E4:2 F4:6 C5:6 A4:4 A4:2 G4:4 G4:2 F4:10`},
	{"Jolly Old Saint Nicholas", 6, `
		B4:2 B4:2 B4:2 B4:2 A4:2 A4:2 A4:4 G4:2 G4:2 G4:2 G4:2 B4:8 E4:2 E4:2
		E4:2 E4:2 D4:2 D4:2 G4:4 A4:2 G4:2 A4:2 B4:2 A4:8 B4:2 B4:2 B4:2 B4:2
		A4:2 A4:2 A4:4 G4:2 G4:2 G4:2 G4:2 B4:8 E4:2 E4:2 E4:2 E4:2 D4:2 D4:2
		G4:4 A4:2 G4:2 A4:2 B4:2 G4:8 B4:2 B4:2 B4:2 B4:2 A4:2 A4:2 A4:4 G4:2
		G4:2 G4:2 G4:2 B4:8 E4:2 E4:2 E4:2 E4:2 D4:2 D4:2 G4:4 A4:2 G4:2 A4:2
		B4:2 A4:8 B4:2 B4:2 B4:2 B4:2 A4:2 A4:2 A4:4 G4:2 G4:2 G4:2 G4:2 B4:8
		E4:2 E4:2 E4:2 E4:2 D4:2 D4:2 G4:4 A4:2 G4:2 A4:2 B4:2 G4:8`},
	{"O Come, O Come, Emmanuel", 7, `
		E4:4 G4:4 B4:4 B4:4 B4:4 A4:2 C5:2 B4:2 A4:2 G4:8 A4:4 B4:4 G4:4 E4:4
		G4:4 A4:2 F#4:2 E4:2 D4:2 E4:12 A4:4 A4:4 E4:4 E4:4 F#4:4 G4:2 F#4:2 E4:4
		D4:12 G4:4 A4:4 B4:4 B4:4 B4:4 A4:2 C5:2 B4:2 A4:2 G4:8 D5:4 D5:12 B4:4
		B4:12 B4:4 A4:2 C5:2 B4:2 A4:2 G4:8 A4:4 B4:4 G4:4 E4:4 G4:4 A4:2 F#4:2
		E4:2 D4:2 E4:12`},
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
	disc   *disc
}

// setDisc puts a disc in the machine.
func (s *show) setDisc(d *disc) {
	s.disc = d
	s.SetFileDev(d)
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
	return startImage(t, image, at, prepare...)
}

// startImage is startShowAt for a program already built.
func startImage(t *testing.T, image []byte, at time.Time, prepare ...func(*show)) *show {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.SetNow(func() time.Time { return at })
	s := &show{Computer: m}
	m.SetSound(&s.ear)
	s.setDisc(&disc{})
	for _, f := range prepare {
		f(s)
	}
	if image[0] == 0xff && image[1] == 0xff { // it has segments (ADR 0108)
		size := int(image[4]) | int(image[5])<<8
		copy(m.CPU.Memory[0x0A00:], image[8:8+size])
		copy(m.CPU.Memory[0x0400:], imageFile+"\x00") // as the loader leaves it
		s.disc.image = image
	} else {
		copy(m.CPU.Memory[0x0A00:], image[2:])
	}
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

// ready runs a program to the first frame of its show, when the timer runs.
func (s *show) ready(t *testing.T) {
	t.Helper()
	for s.result.Stop != "brk" || cpu.Load(s.CPU, computer.TMRCtl) == 0 {
		if !s.frame(t) {
			t.Fatal("ended before its first frame")
		}
	}
}

// open runs until the curtain is up.
func (s *show) open(t *testing.T) {
	t.Helper()
	s.ready(t)
	for range 60 * 6 {
		if !slices.ContainsFunc(s.Bank(computer.Hires1)[:320*200], isCurtain) {
			return
		}
		s.frame(t)
	}
	t.Fatal("the curtain is not up after 6 s")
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
	if len(carols) != 20 {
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
	if p := s.ear.all.peak(last+120*jiffy, last+126*jiffy); p < sound.Amplitude/100 {
		t.Fatalf("the room is at %d 2 s after the last note", p)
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
	return quitsFrom(t, startShow(t, name))
}

func quitsFrom(t *testing.T, s *show) *show {
	t.Helper()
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

// voices is what the three voices are told to play.
type voices [3]struct {
	period  uint16
	control byte
}

func (s *show) voices() (v voices) {
	for i := range v {
		at := computer.SNDCtl + uint16(i)*sound.VoiceStride
		v[i].control = cpu.Load(s.CPU, at)
		v[i].period = uint16(cpu.Load(s.CPU, at+2)) | uint16(cpu.Load(s.CPU, at+3))<<8
	}
	return v
}

// The build that cc makes inside the machine plays the first song as the cc65
// build does, tick for tick, and is never a tick late (ADR 0123).
func TestCarolsBuiltByMcc(t *testing.T) {
	t.Parallel()
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", "carols.c"))
	if err != nil {
		t.Fatal(err)
	}
	image := native(t, src)
	t.Logf("%d bytes", len(image))
	host, own := startShow(t, "carols.c"), startImage(t, image, evening)
	host.ready(t)
	own.ready(t)
	hostStart, ownStart := host.CPU.Cycles, own.CPU.Cycles
	sounded := false
	for tick := range 60 * 45 {
		a, b := host.voices(), own.voices()
		if a != b {
			t.Fatalf("tick %d: cc65 plays %v, mcc plays %v", tick, a, b)
		}
		sounded = sounded || a[0].control != 0
		x, y := int64(host.CPU.Cycles-hostStart), int64(own.CPU.Cycles-ownStart)
		if d := y - x; d > jiffy || d < -jiffy {
			t.Fatalf("tick %d comes %d cycles apart", tick, d)
		}
		if !host.frame(t) || !own.frame(t) {
			t.Fatalf("ended at tick %d", tick)
		}
	}
	if !sounded {
		t.Fatal("no notes")
	}
	quitsFrom(t, startImage(t, image, evening))
}

// Palette slots xmas.c draws with.
const (
	slotSnow   = 17
	slotGreen  = 18
	slotEdge   = 19
	slotTrunk  = 20
	slotTip    = 21  // the light green of the boughs
	slotDeep   = 30  // and the dark one
	slotSteel  = 100 // the driver rods
	slotNight  = 101 // the stars in the sky
	slotDeer   = 192 // reindeer, then Rudolph's and the sleigh's palette rows
	slotCloth  = 240 // the curtain's palette row
	slotRock   = 102 // the mountains, then their snow in the light and in the shade
	slotGift   = 22  // and the next two
	slotBlack  = 27
	slotIron   = 28
	slotRed    = 29
	slotWood   = 31
	slotLight  = 32  // and the next three
	slotMeteor = 36  // head to tail, and the next three
	slotShine  = 40  // the Christmas star, outer glow to middle, and the next three
	slotBeads  = 44  // the garland's two, then the tinsel's two
	slotBall   = 48  // three palette rows of ornaments
	slotStar   = 98  // the middle color of palette row 6
	slotSmoke  = 112 // five palette rows, young to old
	slotSky    = 16
	slotWhite  = 26
	giftColors = 3
	lights     = 4
	shades     = 4
	balls      = 3
	grays      = 5
)

func isMeteor(v byte) bool { return v >= slotMeteor && v < slotMeteor+shades }

func isSmoke(v byte) bool { return v >= slotSmoke && v < slotSmoke+16*grays }

func isGreen(v byte) bool {
	return v == slotGreen || v == slotEdge || v == slotTip || v == slotDeep
}

func isCurtain(v byte) bool { return v > slotCloth && v < slotCloth+8 }

func isSanta(v byte) bool { return v >= slotDeer && v < slotDeer+48 }

// isDecor tells garland, tinsel and ornaments.
func isDecor(v byte) bool {
	return v >= slotBeads && v < slotBeads+4 || v >= slotBall && v < slotBall+16*balls
}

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

func TestXmasSetsTheSceneBehindTheCurtain(t *testing.T) {
	s := startShow(t, "xmas.c")
	for s.result.Stop == "halt" {
		s.result = computer.RunHosted(s.CPU, caller, hosted)
	}
	if s.result.Stop != "brk" {
		t.Fatalf("stop %s", s.result.Stop)
	}
	took := s.CPU.Cycles - s.start
	t.Logf("first frame after %.2f s", float64(took)/hz)
	if took > hz {
		t.Fatalf("%d cycles to the first frame", took)
	}
	if s.CPU.Memory[0x28] != 1 {
		t.Fatal("not in bitmap mode")
	}
	if i := slices.IndexFunc(s.Bank(computer.Hires1)[:320*200], func(v byte) bool { return !isCurtain(v) }); i >= 0 {
		t.Fatalf("the curtain does not cover column %d, row %d", i%320, i/320)
	}
	s.ready(t)
	if took := s.CPU.Cycles - s.start; took > 6*hz {
		t.Fatalf("%d cycles to set the scene", took)
	}
	s.open(t)
	starTop, _, starMiddle := s.rows(t, slotStar)
	treeTop, treeBottom, _ := s.rows(t, slotGreen)
	_, edgeBottom, treeMiddle := s.rows(t, slotEdge)
	trunkTop, _, _ := s.rows(t, slotTrunk)
	if starTop >= treeTop || starMiddle != 160 || treeMiddle != 160 || trunkTop <= treeBottom {
		t.Fatalf("star %d (col %d), tree %d-%d (col %d), trunk %d", starTop, starMiddle, treeTop, treeBottom, treeMiddle, trunkTop)
	}
	// The locomotive and its tender are on the page, and the cars are not.
	for y := bandTop; y <= bandBottom; y++ {
		row, picture := s.Bank(computer.Hires1)[y*320:], s.Bank(computer.Hires2)[y*320:]
		if !slices.Equal(row[trainStart:320], picture[:320-trainStart]) {
			t.Fatalf("row %d does not show the front of the train at column %d", y, trainStart)
		}
	}
	if red := s.runs(178, slotRed, 10); len(red) != 1 || len(s.runs(186, slotWood, 1)) != 0 {
		t.Fatalf("cabs at %v, or a flatcar", red)
	}
	if n := s.blobs(); n < 12 {
		t.Fatalf("%d lights", n)
	}
	// A tier ends where the outline steps in.
	page, tiers, last := s.Bank(computer.Hires1), 1, 0
	for y := treeTop; y <= edgeBottom; y++ {
		width := 0
		for x := range 320 {
			if v := page[y*320+x]; isGreen(v) || v >= slotLight && v < slotLight+lights || isDecor(v) || v == slotBlack {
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
	s.arrive(t)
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
	ironTop, _, _ := s.rows(t, slotIron)
	for i, v := range page[:320*200] {
		if isSmoke(v) && (i/320 >= ironTop || i%320 >= cars[0][0]) {
			t.Fatalf("smoke at row %d, column %d", i/320, i%320)
		}
	}
}

func TestXmasGreetsAboveTheStar(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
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
		if isSanta(before[i]) || isSanta(after[i]) {
			continue
		}
		sky := func(v byte) bool { return v == slotSky || v == slotNight }
		if sky(before[i]) && (sky(after[i]) || isMeteor(after[i])) {
			continue
		}
		if before[i] != after[i] && !isSmoke(before[i]) && !isSmoke(after[i]) {
			return fmt.Sprintf("column %d, row %d went from %d to %d", i%320, i/320, before[i], after[i])
		}
	}
	return ""
}

// The train leaves on the left, comes back on the right and passes its first
// place again, and nothing it or its smoke covered is left changed.
func TestXmasTrainDrivesRoundAndRound(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	scene := slices.Clone(s.Bank(computer.Hires1)[:320*200])
	for range 60 * 75 {
		s.frame(t)
	}
	s.arrive(t)
	screen := func() []byte { return s.Bank(computer.Hires1)[:320*200] }
	band := func() []byte { return screen()[bandTop*320 : (bandBottom+1)*320] }
	station := slices.Clone(band())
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
			if d := differs(scene, screen()); d != "" {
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
	s.open(t)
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

func TestXmasPlaysEverySongInTimeAndEnds(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	// Each pass wakes at a tick and must be done before the next one.
	var woke uint64
	s.CPU.OnStore = func(addr uint16, _ byte) {
		if addr == computer.TMRStat {
			woke = uint64(s.CPU.Cycles)
		}
	}
	// lower is the last row that the curtain covers from side to side.
	lower := func() int {
		page := s.Bank(computer.Hires1)
		for y := range 200 {
			if slices.ContainsFunc(page[y*320:y*320+320], func(v byte) bool { return !isCurtain(v) }) {
				return y - 1
			}
		}
		return 199
	}
	slowest := uint64(0)
	edge, falls, shut, shutAt, vidmod := lower(), false, 0, uint64(0), byte(0)
	s.frame(t)
	ticks := cpu.Load(s.CPU, computer.TMRCnt)
	for s.frame(t) {
		d := uint64(s.CPU.Cycles) - woke
		if d >= jiffy {
			t.Fatalf("a pass took %d cycles after note %d", d, len(s.ear.Notes[0]))
		}
		slowest = max(slowest, d)
		now := cpu.Load(s.CPU, computer.TMRCnt)
		if now != ticks+1 {
			t.Fatalf("tick %d followed tick %d after note %d", now, ticks, len(s.ear.Notes[0]))
		}
		ticks, vidmod = now, s.CPU.Memory[0x28]
		was := edge
		edge = lower()
		if edge > was {
			if !falls && s.ear.On[0] {
				t.Fatal("the curtain comes down during a song")
			}
			falls = true
		}
		if falls && edge < was {
			t.Fatalf("the curtain goes from row %d back to %d", was, edge)
		}
		if edge == 199 && falls {
			if shut++; shutAt == 0 {
				shutAt = s.CPU.Cycles
			}
		}
	}
	s.CPU.OnStore = nil
	t.Logf("the slowest pass took %d cycles, the show %.1f minutes", slowest, float64(s.CPU.Cycles-s.start)/hz/60)
	if vidmod != 1 || s.CPU.Memory[0x28] != 0 {
		t.Errorf("VIDMOD %d at the end, then %d", vidmod, s.CPU.Memory[0x28])
	}
	notes := s.ear.Notes[0]
	if after := float64(shutAt-notes[len(notes)-1].End) / hz; shut < 20 || after < 2 || after > 5 {
		t.Errorf("shut %.1f s after the last note, for %d frames", after, shut)
	}
	_, melody, harmony := round(t, notes, s.ear.Notes[1])
	if len(melody) != 0 || len(harmony) != 0 {
		t.Fatalf("%d and %d notes too many", len(melody), len(harmony))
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

// The curtain rises straight up as the train is about to start, with its
// fringe along its lower edge.
func TestXmasCurtainRises(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	first := s.CPU.Cycles
	low := func() int { // the lowest row with any of it
		page := s.Bank(computer.Hires1)[:320*200]
		for i := len(page) - 1; i >= 0; i-- {
			if isCurtain(page[i]) {
				return i / 320
			}
		}
		return -1
	}
	began, up, gold := 0.0, 0.0, 0
	for last := low(); up == 0; {
		s.frame(t)
		at := float64(s.CPU.Cycles-first) / hz
		if at > 8 {
			t.Fatal("not up after 8 s")
		}
		now := low()
		if now > last || last-now > 6 && last < 199 {
			t.Fatalf("%.1f s: its edge goes from row %d to %d", at, last, now)
		}
		if now < 199 && began == 0 {
			began = at
		}
		if now < 0 {
			up = at
		} else if now < 199 && now > 10 {
			for _, v := range s.Bank(computer.Hires1)[now*320 : now*320+320] {
				if v >= slotCloth+6 {
					gold++
				}
			}
		}
		last = now
	}
	t.Logf("the curtain rises from %.1f to %.1f s", began, up)
	if began < 0.5 || began > 2.5 || up-began < 2 || up > 6 || gold < 500 {
		t.Fatalf("rises from %.1f to %.1f s, %d pixels of gold", began, up, gold)
	}
}

func TestAKeyQuitsXmas(t *testing.T) { quits(t, "xmas.c") }

// A train's picture on page 2.
const (
	trainWide  = 292 // columns
	trainFront = 7   // of the locomotive's front in the picture
	trainStart = 214 // the picture's column at the first frame
)

// arrive runs until the whole train is on the page, well inside both edges.
func (s *show) arrive(t *testing.T) {
	t.Helper()
	s.open(t)
	picture := s.Bank(computer.Hires2)[bandTop*320:]
	for range 60 * 90 {
		page := s.Bank(computer.Hires1)[bandTop*320:]
		there := true
		for y := range bandBottom - bandTop + 1 {
			there = there && slices.Equal(page[y*320+14:y*320+14+trainWide], picture[y*320:y*320+trainWide])
		}
		if there {
			return
		}
		s.frame(t)
	}
	t.Fatal("the train did not arrive in 90 s")
}

// The train starts from a stop with its locomotive and tender in view, gains speed all the way,
// and has the locomotive at the left edge after a minute. From its second pass
// on it keeps one speed. Each step is one column and one memory-manager
// command, and the page is the one a copy for each row would leave.
func TestXmasTrainPullsInSlowly(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.ready(t)
	start := s.CPU.Cycles
	s.open(t)
	band := func(bank int) []byte { return s.Bank(bank)[bandTop*320 : (bandBottom+1)*320] }
	want := slices.Clone(band(computer.Hires1))
	commands, minute := 0, false
	s.CPU.OnStore = func(addr uint16, cmd byte) {
		if addr == computer.MMCmd && cmd >= computer.MMCopy {
			dst := int(cpu.Load(s.CPU, computer.MMDst)) | int(cpu.Load(s.CPU, computer.MMDst+1))<<8
			if y := dst / 320; y >= bandTop && y <= bandBottom && cpu.Load(s.CPU, computer.MMDBank) == computer.Hires1 {
				commands++
			}
		}
	}
	left := trainStart
	moved := make([]int, 130) // columns in each second
	again := 0                // the second of the second pass's first column
	for {
		second := int((s.CPU.Cycles - start) / (60 * jiffy))
		if second >= len(moved) {
			break
		}
		if second == 60 && !minute {
			minute = true
			if front := left + trainFront; front < -10 || front > 10 {
				t.Errorf("the locomotive is at column %d after a minute", front)
			}
		}
		before := commands
		s.frame(t)
		page := band(computer.Hires1)
		if commands == before {
			if !slices.Equal(page, want) {
				t.Fatalf("second %d: the train's rows changed without a command", second)
			}
			// The two places where all of it is off the page need no copy.
			continue
		}
		if commands != before+1 {
			t.Fatalf("second %d: %d commands in a step", second, commands-before)
		}
		if left--; left <= -trainWide {
			left = 319
			if again == 0 {
				again = second
			}
		}
		moved[second]++
		picture := band(computer.Hires2)
		for i := range want {
			if x := i%320 - left; x >= 0 && x < trainWide {
				want[i] = picture[i-i%320+x]
			}
		}
		if !slices.Equal(page, want) {
			t.Fatalf("second %d: the page is wrong with the train at column %d", second, left)
		}
	}
	t.Logf("columns a second: %v, second pass at %d", moved, again)
	sum := func(from, to int) (n int) {
		for _, v := range moved[from:to] {
			n += v
		}
		return n
	}
	for from := 10; from < 70; from += 10 {
		if a, b := sum(from-10, from), sum(from, from+10); b <= a {
			t.Errorf("%d columns in the 10 s from %d, %d in the 10 before", b, from, a)
		}
	}
	if a, b := sum(28, 30), sum(58, 60); b-a <= a {
		t.Errorf("2 s cover %d columns after half a minute and %d after a minute", a, b)
	}
	for i := 1; i < again; i++ {
		if moved[i] < moved[i-1]-1 {
			t.Errorf("slows down from %d to %d columns at second %d", moved[i-1], moved[i], i)
		}
	}
	if again < 65 || again > 80 {
		t.Fatalf("the second pass starts after %d s", again)
	}
	if moved[again-1] < 30 {
		t.Errorf("leaves at %d columns a second", moved[again-1])
	}
	if n := sum(0, 10); n < 3 {
		t.Errorf("%d columns in the first 10 s", n)
	}
	for i := again + 1; i < len(moved); i++ {
		if moved[i] < 28 || moved[i] > 31 { // a pass has two steps off the page
			t.Errorf("%d columns in second %d", moved[i], i)
		}
	}
}

// The tree wears a garland and tinsel on every tier and balls in three colors,
// all on the tree, and every light shows.
func TestXmasTreeIsDecorated(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	page := s.Bank(computer.Hires1)[:320*200]
	half := func(y int) int {
		h := -1
		for _, tier := range [][3]int{{100, 150, 22}, {64, 112, 10}, {40, 76, 2}} {
			if y >= tier[0] && y <= tier[1] {
				h = max(h, tier[2]+(y-tier[0])*5/8)
			}
		}
		return h
	}
	balls := [balls]int{}
	for i, v := range page {
		if !isDecor(v) {
			continue
		}
		if x, y := i%320, i/320; x < 160-half(y) || x > 160+half(y) {
			t.Fatalf("a decoration at column %d, row %d is not on the tree", x, y)
		}
		if v >= slotBall && (v-slotBall)%16 == 4 { // the pixel at its hook
			balls[(v-slotBall)/16]++
		}
	}
	if balls[0]+balls[1]+balls[2] < 8 || slices.Contains(balls[:], 0) {
		t.Errorf("balls by color: %v", balls)
	}
	for _, tier := range [][2]int{{40, 63}, {77, 99}, {113, 150}} { // rows only one tier has
		left, right, tinsel := false, false, 0
		for y := tier[0]; y <= tier[1]; y++ {
			row := page[y*320 : y*320+320]
			left = left || row[160-half(y)]&^1 == slotBeads
			right = right || row[160+half(y)]&^1 == slotBeads
			for _, v := range row {
				if v&^1 == slotBeads+2 {
					tinsel++
				}
			}
		}
		if !left || !right {
			t.Errorf("no garland from side to side in rows %d-%d", tier[0], tier[1])
		}
	}
	for _, bottom := range []int{76, 112, 150} {
		n := 0
		for _, v := range page[(bottom-4)*320 : (bottom+1)*320] {
			if v&^1 == slotBeads+2 {
				n++
			}
		}
		if n < 10 {
			t.Errorf("%d pixels of tinsel above row %d", n, bottom)
		}
	}
}

// The lights are small, longer than they are wide, whole, and hang at different
// angles.
func TestXmasLightsHangFromAString(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	page := slices.Clone(s.Bank(computer.Hires1)[:320*200])
	angles, n := map[int]int{}, 0
	for i, v := range page {
		if v < slotLight || v >= slotLight+lights {
			continue
		}
		var xs, ys []float64
		for todo := []int{i}; len(todo) > 0; {
			p := todo[len(todo)-1]
			todo = todo[:len(todo)-1]
			if page[p] != v {
				continue
			}
			page[p] = 0
			xs, ys = append(xs, float64(p%320)), append(ys, float64(p/320))
			todo = append(todo, p-1, p+1, p-320, p+320)
		}
		n++
		if len(xs) < 8 || len(xs) > 14 {
			t.Errorf("a light at column %d, row %d has %d pixels", i%320, i/320, len(xs))
		}
		// The axes of its shape.
		var mx, my, xx, yy, xy float64
		for k := range xs {
			mx, my = mx+xs[k]/float64(len(xs)), my+ys[k]/float64(len(xs))
		}
		for k := range xs {
			dx, dy := xs[k]-mx, ys[k]-my
			xx, yy, xy = xx+dx*dx, yy+dy*dy, xy+dx*dy
		}
		d := math.Hypot(xx-yy, 2*xy)
		if long, wide := xx+yy+d, xx+yy-d; long < 1.8*wide {
			t.Errorf("a light at column %d, row %d is round", i%320, i/320)
		}
		angles[int(math.Round(math.Atan2(2*xy, xx-yy)*90/math.Pi))]++
	}
	if n != 20 || len(angles) < 5 {
		t.Fatalf("%d lights at %d angles: %v", n, len(angles), angles)
	}
}

// The boughs have two more greens, a light one and a dark one, in every part of
// the tree, in patches that are neither single dots nor whole rows.
func TestXmasBoughsHaveThreeGreens(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	page := s.Bank(computer.Hires1)[:320*200]
	for from := 45; from < 145; from += 20 {
		n := map[byte]int{}
		total := 0
		for y := from; y < from+20; y++ {
			for _, v := range page[y*320 : y*320+320] {
				if isGreen(v) && v != slotEdge {
					n[v]++
					total++
				}
			}
			for _, slot := range []byte{slotTip, slotDeep} {
				if run := s.runs(y, slot, 1); len(run) > 0 {
					for _, c := range run {
						if c[1]-c[0] > 14 {
							t.Fatalf("row %d: green %d fills columns %v", y, slot, c)
						}
					}
				}
			}
		}
		for _, slot := range []byte{slotTip, slotDeep} {
			if share := n[slot] * 100 / total; share < 10 || share > 40 {
				t.Errorf("rows %d-%d: green %d is %d%% of the boughs", from, from+19, slot, share)
			}
		}
		if n[slotGreen]*100/total < 35 {
			t.Errorf("rows %d-%d: the main green is %d%%", from, from+19, n[slotGreen]*100/total)
		}
	}
}

// The rod along the drivers goes round with the wheels, as fast as they roll
// and to the left, and nothing else in the train's picture changes.
func TestXmasDriverRodsTurn(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	picture := func() []byte { return s.Bank(computer.Hires2)[bandTop*320 : (bandBottom+1)*320] }
	column := func() int { // of the first driver's tire on the page's picture
		for x := range 320 {
			if s.Bank(computer.Hires1)[(bandTop+20)*320+x] == slotRed {
				return x
			}
		}
		return -1
	}
	for range 60 * 80 {
		s.frame(t)
	}
	// The rod is the longest run of steel.
	rod := func() (left, row int) {
		long := 0
		for y := range bandBottom - bandTop + 1 {
			n := 0
			for x := range trainWide {
				if picture()[y*320+x] != slotSteel {
					n = 0
					continue
				}
				if n++; n > long {
					long, left, row = n, x-n+1, y
				}
			}
		}
		if long < 24 {
			t.Fatalf("the rod is %d columns long", long)
		}
		return left, row
	}
	base := slices.Clone(picture())
	type at struct{ x, y int }
	var way []at
	steps, last := 0, column()
	for steps < 64 {
		s.frame(t)
		if now := column(); now == last {
			continue
		} else {
			last = now
		}
		steps++
		x, y := rod()
		if p := (at{x, y}); len(way) == 0 || way[len(way)-1] != p {
			way = append(way, p)
		}
		for i, v := range picture() {
			if x, y := i%320, i/320; v != base[i] && (x < 27 || x > 66 || y < 26 || y > 37) {
				t.Fatalf("the picture changed at column %d, row %d", x, y)
			}
		}
	}
	if len(way) < 24 || len(way) > 34 {
		t.Fatalf("%d places in 64 columns: %v", len(way), way)
	}
	seen := map[at]bool{}
	turn := 0
	for i, p := range way {
		seen[p] = true
		if i >= 2 {
			a, b := way[i-2], way[i-1]
			turn += (b.x-a.x)*(p.y-b.y) - (b.y-a.y)*(p.x-b.x)
		}
	}
	if len(seen) < 12 || turn >= 0 { // rows count down, so to the left is negative
		t.Fatalf("%d places, turn %d: %v", len(seen), turn, way)
	}
}

// Mt. St. Helens stands left of the tree, wide and flat with a crater, and Mt.
// Hood right of it, with a sharp peak. Both have snow on top and rock below.
func TestXmasHasMountains(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	page := s.Bank(computer.Hires1)
	mountain := func(v byte) bool { return v >= slotRock && v < slotRock+3 }
	for _, m := range []struct {
		name          string
		from, to      int
		narrow, broad int // of the top five rows
		crater        bool
	}{{"Mt. St. Helens", 0, 120, 16, 40, true}, {"Mt. Hood", 200, 320, 1, 14, false}} {
		top, snow, rock, snowRows, rockRows := -1, 0, 0, 0, 0
		for y := range 154 {
			for x := m.from; x < m.to; x++ {
				v := page[y*320+x]
				if !mountain(v) {
					continue
				}
				if top < 0 {
					top = y
				}
				if v == slotRock {
					rock, rockRows = rock+1, rockRows+y
				} else {
					snow, snowRows = snow+1, snowRows+y
				}
			}
		}
		if top < 102 || top > 125 || snow < 300 || rock < 300 || snowRows/snow >= rockRows/rock {
			t.Fatalf("%s: top %d, %d pixels of snow and %d of rock", m.name, top, snow, rock)
		}
		first, last, gaps := -1, -1, 0
		for x := m.from; x < m.to; x++ {
			if mountain(page[(top+4)*320+x]) {
				if first < 0 {
					first = x
				}
				last = x
			}
		}
		for x := first; x <= last; x++ {
			if !mountain(page[(top+1)*320+x]) {
				gaps++
			}
		}
		if wide := last - first + 1; wide < m.narrow || wide > m.broad {
			t.Errorf("%s is %d columns wide at the top", m.name, wide)
		}
		if notch := mountain(page[top*320+first+4]) && gaps > 4; m.crater && !notch {
			t.Errorf("%s has no crater", m.name)
		}
	}
}

// flight is one of Santa's, in frames.
type flight struct {
	from, to  int
	leftward  bool
	recording bool // while it plays
}

// Santa's sleigh and four reindeer, Rudolph first, fly in front of the
// greeting, above the star on the tree, and leave it as it was. They come from
// either side, at times that differ from run to run, also while the recording
// plays.
func TestXmasSantaFliesPastTheGreeting(t *testing.T) {
	const minutes = 5
	runs := make([][]flight, 4)
	t.Run("runs", func(t *testing.T) {
		for r := range runs {
			t.Run(fmt.Sprint(r), func(t *testing.T) {
				t.Parallel()
				runs[r] = watchSanta(t, evening.Add(time.Duration(r)*37*time.Second), minutes)
			})
		}
	})
	left, right, recorded := 0, 0, 0
	starts := map[int]bool{}
	for r, flights := range runs {
		t.Logf("run %d: %v", r, flights)
		if len(flights) < 3 {
			t.Fatalf("run %d: %d flights in %d minutes", r, len(flights), minutes)
		}
		before, gaps := 0, map[int]bool{}
		for _, f := range flights {
			if f.leftward {
				left++
			} else {
				right++
			}
			if f.recording {
				recorded++
			}
			if f.from-before > 90*60 {
				t.Errorf("run %d: no Santa for %d s", r, (f.from-before)/60)
			}
			gaps[(f.from-before)/60] = true
			before = f.to
		}
		if len(gaps) < 3 {
			t.Errorf("run %d: Santa keeps a timetable: %v", r, flights)
		}
		starts[flights[0].from] = true
	}
	if left < 4 || right < 4 || recorded == 0 || len(starts) < 3 {
		t.Fatalf("%d to the left, %d to the right, %d with the recording, %d different starts", left, right, recorded, len(starts))
	}
}

// watchSanta checks every frame of a run and returns the flights.
func watchSanta(t *testing.T, at time.Time, minutes int) (flights []flight) {
	b := soundtest.WAV{Rate: 8000}.Tone(440, 0.1, 8000*60).Bytes()
	s := startShowAt(t, "xmas.c", at, func(s *show) { s.setDisc(&disc{path: whistle, data: b}) })
	s.open(t)
	const last = 21 // row
	first := slices.Clone(s.Bank(computer.Hires1)[:(last+1)*320])
	flying, covered, gallop := false, 0, map[int]bool{}
	var now flight
	edge := 0
	for f := range 60 * 60 * minutes {
		s.frame(t)
		page := s.Bank(computer.Hires1)[:320*200]
		if i := slices.IndexFunc(page[(last+1)*320:], isSanta); i >= 0 {
			t.Fatalf("frame %d: Santa in row %d", f, last+1+i/320)
		}
		low, high, noses, rudolph, legs := 320, -1, 0, -1, 0
		for i, v := range page[:(last+1)*320] {
			if !isSanta(v) {
				if v != first[i] {
					t.Fatalf("frame %d: column %d, row %d is %d after Santa, not %d", f, i%320, i/320, v, first[i])
				}
				continue
			}
			low, high = min(low, i%320), max(high, i%320)
			if first[i] == slotWhite {
				covered++
			}
			switch v {
			case slotDeer + 5:
				noses++
			case slotDeer + 16 + 5:
				rudolph = i % 320
			case slotDeer + 1:
				legs = legs*31 + i%320 - low
			}
		}
		if high < 0 {
			if flying {
				now.to = f
				if secs := float64(f-now.from) / 60; secs < 5 || secs > 15 {
					t.Errorf("a flight of %.1f s", secs)
				}
				flights = append(flights, now)
			}
			flying = false
			continue
		}
		if !flying {
			flying = true
			now = flight{from: f, leftward: high == 319, recording: cpu.Load(s.CPU, computer.SMPCtl)&0x80 != 0}
			if low != 0 && high != 319 || high-low > 10 {
				t.Fatalf("frame %d: appears at columns %d-%d", f, low, high)
			}
			edge = low
			continue
		}
		if now.leftward && low > edge || !now.leftward && low < edge {
			t.Fatalf("frame %d: turns back from column %d to %d", f, edge, low)
		}
		edge = low
		if low > 0 && high < 319 {
			gallop[legs] = true
			lead := high
			if now.leftward {
				lead = low
			}
			if noses != 3 || rudolph != lead || high-low < 80 {
				t.Fatalf("frame %d: %d noses, Rudolph at %d of %d-%d", f, noses, rudolph, low, high)
			}
		}
	}
	if covered == 0 || len(gallop) < 2 {
		t.Fatalf("%d pixels of the greeting covered, %d gaits", covered, len(gallop))
	}
	return flights
}

// The garland, the tinsel and the star change color, not pixels.
func TestXmasDecorationsGlitter(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	page := slices.Clone(s.Bank(computer.Hires1)[:320*200])
	seen := map[int]map[[4]byte]bool{}
	for f := range 61 {
		for _, slot := range []int{slotBeads, slotBeads + 1, slotBeads + 2, slotBeads + 3, slotStar} {
			if seen[slot] == nil {
				seen[slot] = map[[4]byte]bool{}
			}
			seen[slot][[4]byte(s.Text()[0x1300+4*slot:])] = true
		}
		s.frame(t)
		if d := differs(page, s.Bank(computer.Hires1)[:320*200]); d != "" {
			t.Fatalf("frame %d: %s", f, d)
		}
	}
	for slot, colors := range seen {
		if len(colors) < 2 {
			t.Errorf("slot %d keeps its color", slot)
		}
	}
}

// Smoke is gray, darker the higher it is, and cut off at the edges.
func TestXmasSmokeTurnsGray(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	level := func(slot int) int {
		c := s.Text()[0x1300+4*slot:]
		if d := max(c[0], c[1], c[2]) - min(c[0], c[1], c[2]); d > 16 {
			t.Fatalf("slot %d is not a gray: %v", slot, c[:3])
		}
		return int(c[0]) + int(c[1]) + int(c[2])
	}
	for g := 1; g < grays; g++ {
		for shade := 1; shade <= 3; shade++ {
			if level(slotSmoke+16*g+shade) >= level(slotSmoke+16*(g-1)+shade) {
				t.Fatalf("gray %d is not darker than the one before", g)
			}
		}
	}
	if level(slotSmoke+2) < 600 {
		t.Fatal("new smoke is not nearly white")
	}
	for range 60 * 75 {
		s.frame(t)
	}
	used, trails, cutLeft, cutRight := map[int]bool{}, 0, false, false
	for f := range 60 * 40 {
		s.frame(t)
		page := s.Bank(computer.Hires1)
		var rows, n [grays]int
		low, high := 320, -1
		for i, v := range page[:320*200] {
			if !isSmoke(v) {
				continue
			}
			g := int(v-slotSmoke) / 16
			used[g] = true
			rows[g] += i / 320
			n[g]++
			low, high = min(low, i%320), max(high, i%320)
			if y := i / 320; y >= bandTop || y < 102 {
				t.Fatalf("frame %d: smoke in row %d", f, y)
			}
		}
		if high < 0 {
			continue
		}
		cutLeft, cutRight = cutLeft || low == 0, cutRight || high == 319
		if high-low > 90 {
			t.Fatalf("frame %d: smoke from column %d to %d", f, low, high)
		}
		if low < 100 || high > 220 {
			continue
		}
		shown, last := 0, 200
		for g := range grays {
			if n[g] == 0 {
				continue
			}
			shown++
			if row := rows[g] / n[g]; row >= last {
				t.Fatalf("frame %d: gray %d is at row %d, below a younger one at %d", f, g, row, last)
			} else {
				last = row
			}
		}
		if shown >= 3 {
			trails++
		} else {
			t.Fatalf("frame %d: %d grays in mid-page", f, shown)
		}
	}
	if len(used) != grays || trails < 60 || !cutLeft || !cutRight {
		t.Fatalf("%d grays, %d frames with a trail, cut left %v and right %v", len(used), trails, cutLeft, cutRight)
	}
}

// disc is a file port that holds the songs and the scene, the program that runs when it has
// segments in its image, and one more file.
type disc struct {
	computer.FileDev
	path   string
	data   []byte
	opened int // how often that one was

	noSongs  bool
	badScene bool // scene is there instead of the real one
	scene    []byte
	image    []byte
	open     [osfs.Handles]*bytes.Reader
}

const (
	songFile  = "/lib/carols/songs"
	sceneFile = "/lib/xmas/scene"
	imageFile = "/bin/prog.img"
)

func (d *disc) CloseAll() { clear(d.open[:]) }

func (d *disc) Close(h int) int {
	d.open[h] = nil
	return 0
}

func (d *disc) Open(p string, _ int) (int, computer.FileInfo, int) {
	var data []byte
	switch {
	case p == sceneFile && d.badScene && d.scene != nil:
		data = d.scene
	case p == songFile && !d.noSongs || p == sceneFile && !d.badScene:
		b, err := os.ReadFile(filepath.Join("..", "..", "examples", p))
		if err != nil {
			panic(err)
		}
		data = b
	case p == imageFile && d.image != nil:
		data = d.image
	case p == d.path:
		d.opened++
		data = d.data
	default:
		d.opened++
		return 0, computer.FileInfo{}, 2 // ENOENT
	}
	h := slices.Index(d.open[:], nil)
	if h < 0 {
		return 0, computer.FileInfo{}, 24 // EMFILE
	}
	d.open[h] = bytes.NewReader(data)
	return h, computer.FileInfo{Size: int64(len(data))}, 0
}

func (d *disc) Read(h int, buf []byte) (int, int) {
	if d.open[h] == nil {
		return 0, 9 // EBADF
	}
	n, _ := d.open[h].Read(buf)
	return n, 0
}

func (d *disc) Seek(h int, at int64) int {
	if d.open[h] == nil {
		return 9
	}
	_, _ = d.open[h].Seek(at, io.SeekStart)
	return 0
}

func (d *disc) Take(h int) (io.ReadSeekCloser, int64, int) {
	r := d.open[h]
	d.open[h] = nil
	return memFile{r}, int64(r.Len()), 0
}

// memFile is a file that is only bytes.
type memFile struct{ *bytes.Reader }

func (memFile) Close() error { return nil }

const whistle = "/bin/whistle.mp3"

// The recording plays alone, once, and the music follows it.
func TestXmasOpensWithTheRecording(t *testing.T) {
	d := &disc{path: whistle, data: soundtest.WAV{Rate: 8000}.Tone(440, 0.5, 8000*7).Bytes()}
	s := startShowAt(t, "xmas.c", evening, func(s *show) { s.setDisc(d) })
	s.ready(t)
	first := s.CPU.Cycles
	busy := func() bool { return cpu.Load(s.CPU, computer.SMPCtl)&0x80 != 0 }
	s.frame(t)
	if !busy() {
		t.Fatal("the recording does not play")
	}
	if cpu.Load(s.CPU, computer.SNDRoom) != 0 {
		t.Error("the recording plays in the cathedral")
	}
	for busy() {
		s.frame(t)
		if busy() && s.ear.On != [3]bool{} {
			t.Fatal("music beside the recording")
		}
	}
	over := s.CPU.Cycles
	if took := float64(over-first) / hz; took < 6.9 || took > 7.2 {
		t.Errorf("the recording took %.2f s", took)
	}
	for !s.ear.On[0] {
		if s.frame(t); s.CPU.Cycles-over > hz {
			t.Fatal("no music a second after the recording")
		}
	}
	if cpu.Load(s.CPU, computer.SNDRoom) == 0 {
		t.Error("the music has no room")
	}
	for range 60 * 180 {
		if s.frame(t); busy() {
			t.Fatal("the recording plays again")
		}
	}
	if d.opened != 1 {
		t.Errorf("opened %d files", d.opened)
	}
}

func TestXmasStartsWithoutTheRecording(t *testing.T) {
	s := startShowAt(t, "xmas.c", evening, func(s *show) { s.setDisc(&disc{}) })
	s.ready(t)
	first := s.CPU.Cycles
	for !s.ear.On[0] {
		if s.frame(t); s.CPU.Cycles-first > 6*hz {
			t.Fatal("no music after 6 s")
		}
	}
}

func TestAKeyQuitsTheRecording(t *testing.T) {
	d := &disc{path: whistle, data: soundtest.WAV{Rate: 8000}.Tone(440, 0.5, 8000*7).Bytes()}
	s := startShowAt(t, "xmas.c", evening, func(s *show) { s.setDisc(d) })
	s.ready(t)
	for range 90 {
		s.frame(t)
	}
	pressed := s.CPU.Cycles
	s.CPU.Memory[0x27] = 'x' | 0x80
	for s.frame(t) {
		continue
	}
	if s.CPU.Cycles-pressed > 2*jiffy {
		t.Errorf("took %d cycles", s.CPU.Cycles-pressed)
	}
	if cpu.Load(s.CPU, computer.SMPCtl)&0x80 != 0 || s.CPU.Memory[0x28] != 0 || s.CPU.Memory[0x27] != 0 {
		t.Error("the recording, the bitmap or the key is left")
	}
}

// recorded is the recording as a file, and what the device makes of it: left
// and right alike, 16 bits each.
func recorded(t *testing.T) (file []byte, m *sound.MP3, sides []byte) {
	t.Helper()
	file, err := os.ReadFile(filepath.Join("..", "..", "examples", "bin", "whistle.mp3"))
	if err != nil {
		t.Fatal(err)
	}
	if m, err = sound.OpenMP3(memFile{bytes.NewReader(file)}); err != nil {
		t.Fatal(err)
	}
	if sides, err = io.ReadAll(m); err != nil {
		t.Fatal(err)
	}
	return file, m, sides
}

// Steam leaves the whistle when it is heard in the recording, and only then.
// The whistle is a chord, which tells it from the engine and its bell. The
// build that cc makes shows fewer frames, and must not fall behind.
func TestXmasSteamFollowsTheWhistle(t *testing.T) {
	t.Parallel()
	b, _, sides := recorded(t)
	const tenth = 2205
	var heard []bool
	for from := 0; from+4*tenth <= len(sides); from += 4 * tenth {
		var x [tenth]float64
		total, chord := 0.0, 0.0
		for i := range x {
			v := float64(int16(binary.LittleEndian.Uint16(sides[from+4*i:])))
			total += v * v
			x[i] = v * (1 - math.Cos(2*math.Pi*float64(i)/tenth))
		}
		notes := 0 // of the chord
		for _, note := range [][]int{{290, 300, 310, 320}, {350, 360, 370, 380, 390}, {470, 480, 490, 500, 510}} {
			power := 0.0
			for _, f := range note {
				var re, im float64
				for i, v := range x {
					sin, cos := math.Sincos(2 * math.Pi * float64(f) * float64(i) / 22050)
					re, im = re+v*cos, im+v*sin
				}
				power += (re*re + im*im) * 2 / tenth / 1.5
			}
			if chord += power; power > total/25 {
				notes++
			}
		}
		heard = append(heard, notes >= 2 && chord > total*2/5 && math.Sqrt(total/tenth) > 1800)
	}
	for k, from := 0, 0; k < len(heard); k++ {
		if heard[k] && (k == 0 || !heard[k-1]) {
			from = k
		}
		if heard[k] && !heard[min(k+1, len(heard)-1)] {
			t.Logf("whistle from %.1f to %.1f s", float64(from)/10, float64(k+1)/10)
		}
	}
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", "xmas.c"))
	if err != nil {
		t.Fatal(err)
	}
	disc := func(s *show) { s.setDisc(&disc{path: whistle, data: b}) }
	t.Run("cc65", func(t *testing.T) {
		t.Parallel()
		steamFollows(t, startShowAt(t, "xmas.c", evening, disc), heard)
	})
	t.Run("mcc", func(t *testing.T) {
		t.Parallel()
		steamFollows(t, startImage(t, native(t, src), evening, disc), heard)
	})
}

// steamFollows checks that s shows steam when the whistle is heard, by tenths
// of a second.
func steamFollows(t *testing.T, s *show, heard []bool) {
	t.Helper()
	s.ready(t)
	start := s.CPU.Cycles
	seen := make([]bool, len(heard))
	plume := make([]bool, len(heard))
	for {
		s.frame(t)
		k := int((s.CPU.Cycles - start) / (hz / 10))
		if k >= len(seen) {
			break
		}
		page := s.Bank(computer.Hires1)
		seen[k] = seen[k] || slices.ContainsFunc(page[bandTop*320:(bandTop+9)*320], isSmoke)
		white := 0
		for _, v := range page[117*320 : 146*320] {
			if v == slotSmoke+3 {
				white++
			}
		}
		plume[k] = plume[k] || white > 10
	}
	// Within 0.3 s of a change either is right.
	wrong := 0
	for k := 4; k < len(heard)-4; k++ {
		near := heard[k-3 : k+4]
		if !slices.Contains(near, !heard[k]) && seen[k] != heard[k] {
			t.Errorf("%.1f s: whistle %v, steam %v", float64(k)/10, heard[k], seen[k])
			if wrong++; wrong > 20 {
				break
			}
		}
		if !slices.Contains(heard[max(0, k-12):k+4], true) && plume[k] {
			t.Fatalf("%.1f s: a plume without the whistle", float64(k)/10)
		}
	}
	for _, k := range []int{190, 315, 450, 485} {
		if !heard[k] || !plume[k] {
			t.Errorf("%.1f s: whistle %v, plume %v", float64(k)/10, heard[k], plume[k])
		}
	}
	for _, k := range []int{391, 553} { // the short ones
		if !slices.Contains(seen[k-4:k+4], true) {
			t.Errorf("no steam near %.1f s", float64(k)/10)
		}
	}
}

// The recording in the repository is one WAVPLAY takes, a minute long, with
// quiet ends.
func TestWhistleRecording(t *testing.T) {
	_, m, sides := recorded(t)
	n := len(sides) / 4
	if m.Rate != 22050 || n < 60*22050 || n > 60*22050+22050/5 {
		t.Fatalf("%d samples at %d Hz", n, m.Rate)
	}
	top := func(from, to int) (v int) {
		for i := from; i < to; i++ {
			n := int(int16(binary.LittleEndian.Uint16(sides[4*i:])))
			v = max(v, n, -n)
		}
		return v
	}
	if a, z, all := top(0, 1300), top(n-200, n), top(0, n); a > 330 || z > 330 || all < 16000 {
		t.Fatalf("starts at %d, ends at %d, peak %d", a, z, all)
	}
}

// Shooting stars cross the sky on both sides of the tree, a streak at a time,
// down and to the left, and leave the sky as it was.
func TestXmasShootingStars(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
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

// The scene looks north from Portland: the stars go round the pole, which is
// at the star on the tree, to the left, and behind whatever is in front.
func TestXmasStarsGoRoundThePole(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
	type star struct{ x, y float64 }
	open := slices.Clone(s.Bank(computer.Hires2)[:320*154])
	look := func() (out []star) {
		for i, v := range s.Bank(computer.Hires2)[:320*154] {
			if v == slotNight {
				out = append(out, star{float64(i % 320), float64(i / 320)})
			}
		}
		return out
	}
	first := look()
	if len(first) < 12 || len(first) > 40 {
		t.Fatalf("%d stars", len(first))
	}
	// How many stars of the first frame are where a turn takes them.
	fits := func(now []star, angle float64) (hit, all int) {
		sin, cos := math.Sincos(angle)
		for _, f := range first {
			dx, dy := f.x-160, f.y-32
			x, y := 160+dx*cos+dy*sin, 32+dy*cos-dx*sin
			if x < 2 || x > 317 || y < 24 || y > 151 { // or among the greeting
				continue
			}
			clear := true
			for oy := -3; oy <= 3; oy++ {
				for ox := -3; ox <= 3; ox++ {
					p := (int(y)+oy)*320 + int(x) + ox
					clear = clear && (p < 0 || p >= len(open) || open[p] == slotSky || open[p] == slotNight)
				}
			}
			if !clear {
				continue
			}
			all++
			if slices.ContainsFunc(now, func(n star) bool { return math.Hypot(n.x-x, n.y-y) < 2.5 }) {
				hit++
			}
		}
		return hit, all
	}
	const minutes = 2 // most of the stars are still in view then
	for f := range 60 * 60 * minutes {
		s.frame(t)
		if f%60 == 0 && slices.Contains(s.Bank(computer.Hires1)[:21*320], slotNight) {
			t.Fatalf("second %d: a star among the letters of the greeting", f/60)
		}
	}
	now := look()
	best, at, of := 0, 0.0, 0
	for a := -math.Pi; a < math.Pi; a += 0.01 {
		if hit, all := fits(now, a); all >= 6 && hit*max(of, 1) > best*all {
			best, at, of = hit, a, all
		}
	}
	round := 2 * math.Pi / at * minutes
	t.Logf("%d stars, then %d; %d of %d fit a turn of %.0f degrees, once round in %.0f minutes", len(first), len(now), best, of, at*180/math.Pi, round)
	if best < of*9/10 || round < 30 || round > 45 {
		t.Fatal("the stars do not go round the pole")
	}
}

// The Christmas star has a white middle in a glow that swells and fades.
func TestXmasChristmasStarShines(t *testing.T) {
	s := startShow(t, "xmas.c")
	s.open(t)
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
