package monitor_test

import (
	"os"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

// The palette slots of examples/bin/splash.asm.
const (
	spGround  = 16
	spRise    = 17 // to 24, the faint glow at the bottom of the page
	spGrid    = 25
	spHorizon = 26
	spHalo    = 27 // the outer glow of the title
	spGlow    = 28 // the inner glow
	spCyan    = 29
	spSoft    = 30
	spOrange  = 31
	spLast    = 31
)

const horizonRow = 137

// shot is the machine at a frame of splash.
type shot struct {
	cycles uint64
	mode   byte
	page   [64000]byte
	pal    [256][4]byte
}

func (s *shot) at(x, y int) byte { return s.page[y*320+x] }

type splashRun struct {
	*osSession
	start uint64
	// full is when the palette was first at its final colors, and end when
	// the program returned.
	full, end uint64
	// early is true if anything could be seen before the first fade step.
	early bool
	last  *shot
	fades int
}

func splashSource(t *testing.T) string {
	t.Helper()
	b, err := os.ReadFile("../../examples/bin/splash.asm")
	if err != nil {
		t.Fatal(err)
	}
	return strings.ReplaceAll(string(b), "../../include", "@INC@")
}

func takeShot(m *computer.Computer) *shot {
	s := &shot{cycles: m.CPU.Cycles, mode: m.CPU.Memory[0x28]}
	copy(s.page[:], m.Bank(2)[:64000])
	for i := range s.pal {
		s.pal[i], _ = text.ReadPalette(m.Text(), i)
	}
	return s
}

// runSplash runs splash from the shell to its end. key is asked at each BRK
// and may answer with a key; nil presses none.
func runSplash(t *testing.T, key func(r *splashRun) byte) *splashRun {
	t.Helper()
	r := &splashRun{}
	seen := map[[4]byte]bool{}
	var pal [256][4]byte
	r.osSession = newOS(t, map[string]string{"bin/splash.asm": splashSource(t)},
		monitor.WithTryKey(func() (byte, bool, bool) {
			if key == nil {
				return 0, false, false
			}
			k := key(r)
			return k, k != 0, false
		}),
		monitor.WithFrame(func(uint64) {
			if r.osSession == nil || r.start == 0 || r.m.CPU.Memory[0x28] != 1 {
				return
			}
			now := takeShot(r.m)
			if now.pal != pal {
				if r.last != nil {
					r.fades++
				}
				pal, r.full = now.pal, now.cycles
			}
			if r.fades == 0 {
				clear(seen)
				for _, v := range now.page {
					seen[now.pal[v]] = true
				}
				r.early = r.early || len(seen) != 1
			}
			r.last = now
		}))
	r.start = r.m.CPU.Cycles
	r.enter("splash")
	// Without a key the host comes back at each BRK.
	for range 1000 {
		if strings.HasSuffix(r.out.String(), "/$ ") {
			break
		}
		r.h.Keys("")
	}
	r.end = r.m.CPU.Cycles
	if !strings.HasSuffix(r.out.String(), "/$ ") {
		t.Fatalf("no prompt: %q", r.out.String())
	}
	if r.last == nil {
		t.Fatalf("no picture was shown: %q", r.out.String())
	}
	return r
}

func rgb(r, g, b byte) [4]byte { return [4]byte{r, g, b, 255} }

func TestSplashGrid(t *testing.T) {
	p := runSplash(t, nil).last
	if p.mode != 1 {
		t.Fatalf("mode %d", p.mode)
	}
	if p.at(0, 0) != spGround || p.at(319, 100) != spGround {
		t.Errorf("ground %d, %d", p.at(0, 0), p.at(319, 100))
	}
	for x := range 320 {
		if p.at(x, horizonRow) != spHorizon {
			t.Fatalf("horizon at %d is %d", x, p.at(x, horizonRow))
		}
	}
	for _, y := range []int{140, 144, 151, 159, 171} {
		for x := range 320 {
			if p.at(x, y) != spGrid {
				t.Fatalf("cross line %d at %d is %d", y, x, p.at(x, y))
			}
		}
	}
	if p.at(0, 188) != spGrid || p.at(319, 188) != spGrid {
		t.Error("no cross line at 188")
	}
	// The center ray, and the others as mirror images about column 160.
	rays := 0
	for y := horizonRow + 1; y < 200; y++ {
		if y > 174 && y < 194 { // the tags
			continue
		}
		if p.at(160, y) != spGrid {
			t.Fatalf("center ray at row %d is %d", y, p.at(160, y))
		}
		for d := 1; d < 160; d++ {
			if (p.at(160-d, y) == spGrid) != (p.at(160+d, y) == spGrid) {
				t.Fatalf("row %d: %d and %d differ", y, 160-d, 160+d)
			}
		}
	}
	for x := range 320 {
		if p.at(x, horizonRow+1) == spGrid {
			rays++
		}
	}
	if rays < 29 {
		t.Errorf("%d rays leave the horizon", rays)
	}
	if v := p.at(5, 199); v != spRise+7 && v != spGrid {
		t.Errorf("bottom corner %d", v)
	}
}

func TestSplashTitle(t *testing.T) {
	p := runSplash(t, nil).last
	stroke := func(x, y int) bool { return y >= 32 && y < 80 && p.at(x, y) == spCyan }
	// solid is a block of 3 by 3 stroke pixels. The tip of a slanted stroke is
	// up to 2 pixels from the nearest one.
	solid := func(x, y int) bool {
		for i := range 9 {
			if !stroke(x+i%3, y+i/3) {
				return false
			}
		}
		return true
	}
	left, right := 320, -1
	for y := 32; y < 80; y++ {
		for x := 4; x < 316; x++ {
			if !stroke(x, y) {
				continue
			}
			left, right = min(left, x), max(right, x)
			thick := false
			for oy := -4; oy <= 2; oy++ {
				for ox := -4; ox <= 2; ox++ {
					thick = thick || solid(x+ox, y+oy)
				}
			}
			if !thick {
				t.Fatalf("thin stroke at %d,%d", x, y)
			}
			for i := range 9 {
				if v := p.at(x+i%3-1, y+i/3-1); v != spCyan && v != spGlow {
					t.Fatalf("%d beside the stroke at %d,%d", v, x, y)
				}
			}
		}
	}
	if w := right - left + 1; w < 260 {
		t.Fatalf("title is %d wide", w)
	}
	if off := left + right - 319; off < -4 || off > 4 {
		t.Fatalf("title runs from %d to %d", left, right)
	}
	for y := 33; y < 79; y++ {
		for x := 4; x < 316; x++ {
			if p.at(x, y) != spGlow {
				continue
			}
			for i := range 9 {
				if v := p.at(x+i%3-1, y+i/3-1); v == spGround {
					t.Fatalf("the inner glow meets the ground at %d,%d", x, y)
				}
			}
		}
	}
	sum := func(c [4]byte) int { return int(c[0]) + int(c[1]) + int(c[2]) }
	for slots := []byte{spCyan, spGlow, spHalo, spGround}; len(slots) > 1; slots = slots[1:] {
		if sum(p.pal[slots[0]]) <= sum(p.pal[slots[1]]) {
			t.Errorf("slot %d is not brighter than slot %d", slots[0], slots[1])
		}
	}
}

// reads checks that s stands at x, y in an ink, in the hires font.
func (s *shot) reads(t *testing.T, str string, x, y int, ink byte) {
	t.Helper()
	for i := range len(str) {
		for row, bits := range text.Glyph(str[i]) {
			for col := range 8 {
				want := bits&(0x80>>col) != 0
				if got := s.at(x+i*8+col, y+row) == ink; got != want {
					t.Fatalf("%q: character %d differs at %d,%d", str, i, col, row)
				}
			}
		}
	}
}

func TestSplashText(t *testing.T) {
	p := runSplash(t, nil).last
	p.reads(t, "64 KB - 320 X 200 - 256 COLORS", 40, 14, spCyan)
	p.reads(t, "An NMOS 6502 simulator in Go with a", 20, 88, spSoft)
	p.reads(t, "kernal, a hex monitor, a vi editor", 24, 100, spSoft)
	p.reads(t, "and a small OS, all in 6502 code.", 28, 112, spSoft)
	x := 16
	for _, tag := range []struct {
		name string
		slot byte
	}{{"kernal", spCyan}, {"monitor", spCyan}, {"vi", spCyan}, {"mini-C", spCyan}, {"mini OS", spOrange}} {
		p.reads(t, tag.name, x+4, 179, spGround)
		w := len(tag.name)*8 + 8
		for _, c := range [][2]int{{x, 177}, {x + w - 1, 177}, {x, 188}, {x + w - 1, 188}} {
			if v := p.at(c[0], c[1]); v != tag.slot {
				t.Errorf("%s: corner %v is %d", tag.name, c, v)
			}
		}
		x += w + 6
	}
}

func TestSplashFadesIn(t *testing.T) {
	r := runSplash(t, nil)
	if r.early {
		t.Error("the picture can be seen before the fade")
	}
	if r.fades < 8 {
		t.Errorf("%d fade steps", r.fades)
	}
	if took := r.full - r.start; took > 3*hertz {
		t.Errorf("full brightness after %d cycles", took)
	}
	t.Logf("full brightness after %d cycles", r.full-r.start)
	for slot, want := range map[int][4]byte{
		spGround: rgb(0x06, 0x0a, 0x13), spCyan: rgb(0x2c, 0xe6, 0xf2),
		spSoft: rgb(0x9d, 0xb5, 0xc2), spOrange: rgb(0xff, 0x9a, 0x3c),
	} {
		if got := r.last.pal[slot]; got != want {
			t.Errorf("slot %d is %v, want %v", slot, got, want)
		}
	}
	if h := r.last.pal[spHorizon]; h[0] < 0xc0 || h[1] < 0x70 || h[1] > 0x9a || h[2] > 0x3c {
		t.Errorf("horizon %v", h)
	}
}

// clean checks that nothing of splash is left but a prompt on row 0.
func (r *splashRun) clean(t *testing.T) {
	t.Helper()
	fresh, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	was, now := takeShot(fresh), takeShot(r.m)
	if now.mode != 0 {
		t.Errorf("mode %d", now.mode)
	}
	if now.pal != was.pal {
		t.Error("the palette is not the boot palette")
	}
	if now.page != ([64000]byte{}) {
		t.Error("the bitmap is not clear")
	}
	if got := strings.TrimRight(r.row(0), " "); got != "/$" {
		t.Errorf("row 0 is %q", got)
	}
	for y := 1; y < 24; y++ {
		if got := strings.Trim(r.row(y), " \x00"); got != "" {
			t.Errorf("row %d is %q", y, got)
		}
	}
	if c := r.m.Text()[0x0b80]; c != 0x70 {
		t.Errorf("prompt color %02X", c)
	}
	if r.m.CPU.Memory[0x27] != 0 {
		t.Error("a key is latched")
	}
}

func TestSplashEndsByItself(t *testing.T) {
	r := runSplash(t, nil)
	if shown := float64(r.end-r.full) / hertz; shown < 4.9 || shown > 5.2 {
		t.Errorf("shown for %.2f s", shown)
	}
	r.clean(t)
}

func TestSplashEndsAtAKey(t *testing.T) {
	for name, when := range map[string]func(r *splashRun) bool{
		"while it draws": func(r *splashRun) bool { return r.last != nil && r.fades == 0 },
		"while it fades": func(r *splashRun) bool { return r.fades == 5 },
		"while shown":    func(r *splashRun) bool { return r.full != 0 && r.m.CPU.Cycles > r.full+hertz },
	} {
		t.Run(name, func(t *testing.T) {
			pressed := uint64(0)
			r := runSplash(t, func(r *splashRun) byte {
				if pressed != 0 || !when(r) {
					return 0
				}
				pressed = r.m.CPU.Cycles
				return 'x'
			})
			if pressed == 0 {
				t.Fatal("no key was taken")
			}
			if took := r.end - pressed; took > hertz/4 {
				t.Errorf("ended %d cycles after the key", took)
			}
			r.clean(t)
			r.want("echo", "echo\necho: command not found\n/$ ")
		})
	}
}
