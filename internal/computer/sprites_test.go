package computer_test

import (
	"math/rand"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
)

// The sprite entries (ADR 0119).
const (
	kSprPut  = 0xedf7
	kSprPlot = 0xedfa
	kSprDraw = 0xedfd

	spritesAt  = 0x2000 // in bank 1
	spriteSize = 128
	sprites    = 32

	jiffy = 17050 // cycles in 1/60 s, a frame of the examples
)

// spritePixel is the color of a sprite's pixel.
func spritePixel(m *computer.Computer, n, col, row int) byte {
	b := m.Banks[0][spritesAt+n*spriteSize+row*8+col/2]
	if col&1 == 0 {
		b >>= 4
	}
	return b & 15
}

// sprite draws sprite n as SPRDRAW should.
func (c *canvas) sprite(m *computer.Computer, n, x, y int, attr byte) {
	for row := range 16 {
		for col := range 16 {
			sc, sr := col, row
			if attr&1 != 0 {
				sc = 15 - col
			}
			if attr&2 != 0 {
				sr = 15 - row
			}
			if p := spritePixel(m, n, sc, sr); p != 0 {
				c.set(x+col, y+row, attr&0xf0|p)
			}
		}
	}
}

// newSprites is a machine whose sprites hold noise, about one pixel in four
// of it see-through, and whose hires page 1 holds bg.
func newSprites(t *testing.T, bg byte) (*computer.Computer, *canvas) {
	t.Helper()
	m := newShapes(t)
	rnd := rand.New(rand.NewSource(6502))
	for i := range sprites * spriteSize {
		b := byte(rnd.Intn(256))
		if rnd.Intn(4) == 0 {
			b &= 0x0f
		}
		if rnd.Intn(4) == 0 {
			b &= 0xf0
		}
		m.Banks[0][spritesAt+i] = b
	}
	want := new(canvas)
	for i := range want {
		want[i] = bg
	}
	copy(m.Banks[1][:], want[:])
	return m, want
}

// callSprite JSRs a sprite entry and returns the cycles it took.
func callSprite(t *testing.T, m *computer.Computer, addr uint16, a, x, y byte) int {
	t.Helper()
	m.CPU.X = x
	return callShape(t, m, addr, a, y)
}

func drawSprite(t *testing.T, m *computer.Computer, n, x, y int, attr byte) int {
	t.Helper()
	pokeWord(m, 0x12, x)
	return callSprite(t, m, kSprDraw, byte(n), attr, byte(y))
}

func TestSpriteEntriesAreJumps(t *testing.T) {
	m := newShapes(t)
	for _, a := range []int{kSprPut, kSprPlot, kSprDraw} {
		if m.CPU.Memory[a] != 0x4c {
			t.Errorf("$%04X holds %02X, want a JMP", a, m.CPU.Memory[a])
		}
	}
}

func TestIncludeNamesTheSprites(t *testing.T) {
	c := runTimed(t, `
  LDA #<TXSPRITE
  STA $3000
  LDA #>TXSPRITE
  STA $3001
  LDA #SPRFLIPH
  STA $3002
  LDA #SPRFLIPV
  STA $3003
  BRK
  JSR KSPRPUT
  JSR KSPRPLOT
  JSR KSPRDRAW
`)
	if got := [4]byte(c.Memory[0x3000:0x3004]); got != [4]byte{0x00, 0x20, 1, 2} {
		t.Errorf("names give % X", got)
	}
	found := map[int]bool{}
	for a := 0x0a00; a < 0x0b00; a++ {
		if c.Memory[a] == 0x20 {
			found[int(c.Memory[a+1])|int(c.Memory[a+2])<<8] = true
		}
	}
	for _, a := range []int{kSprPut, kSprPlot, kSprDraw} {
		if !found[a] {
			t.Errorf("no JSR $%04X", a)
		}
	}
}

func TestSprputWritesOneSprite(t *testing.T) {
	for _, n := range []int{0, 3, 31} {
		m, _ := newSprites(t, 0)
		cpu.Store(m.CPU, 0x0803, 0) // RAMRD on: SPRPUT still reads main memory
		want := m.Banks
		for i := range spriteSize {
			m.CPU.Memory[0x3000+i] = byte(i*3 + n)
			want[0][spritesAt+n*spriteSize+i] = byte(i*3 + n)
		}
		pokeWord(m, 0x16, 0x3000)
		callSprite(t, m, kSprPut, byte(n), 0, 0)
		if m.CPU.C {
			t.Errorf("sprite %d: carry set", n)
		}
		if m.Banks != want {
			t.Errorf("sprite %d: the banks differ", n)
		}
	}
}

func TestSprplotWritesOnePixel(t *testing.T) {
	m, _ := newSprites(t, 0)
	want := m.Banks
	plot := func(n, pixel int, color byte) {
		t.Helper()
		at := spritesAt + n*spriteSize + pixel/2
		if pixel&1 == 0 {
			want[0][at] = want[0][at]&0x0f | color<<4
		} else {
			want[0][at] = want[0][at]&0xf0 | color&0x0f
		}
		callSprite(t, m, kSprPlot, color, byte(n), byte(pixel))
		if m.CPU.C || m.Banks != want {
			t.Fatalf("sprite %d pixel %d color %d: C=%v, banks match %v", n, pixel, color, m.CPU.C, m.Banks == want)
		}
	}
	for pixel := range 256 {
		plot(2, pixel, byte(pixel*7)) // colors above 15 too
	}
	for _, n := range []int{0, 31} {
		plot(n, 0, 9)
		plot(n, 255, 7)
	}
}

func TestSpriteNumbersAbove31AreRefused(t *testing.T) {
	for _, n := range []byte{32, 128, 255} {
		m, _ := newSprites(t, 5)
		was := m.Banks
		pokeWord(m, 0x16, 0x3000)
		pokeWord(m, 0x12, 100)
		for _, call := range []struct {
			addr uint16
			a, x byte
		}{{kSprPut, n, 0}, {kSprPlot, 9, n}, {kSprDraw, n, 0}} {
			m.CPU.C = false
			callSprite(t, m, call.addr, call.a, call.x, 50)
			if !m.CPU.C {
				t.Errorf("$%04X, sprite %d: carry clear", call.addr, n)
			}
		}
		if m.Banks != was {
			t.Errorf("sprite %d: a bank changed", n)
		}
	}
}

func TestSprdrawMatchesReference(t *testing.T) {
	m, want := newSprites(t, 5)
	stored := m.Banks[0]
	for i, attr := range []byte{0, 1, 2, 3, 0x20, 0xf3, 0x5c, 0x31} {
		x, y := 7+33*i, 11+20*i
		n := i * 4
		want.sprite(m, n, x, y, attr)
		drawSprite(t, m, n, x, y, attr)
		if m.CPU.C {
			t.Errorf("attr %02X: carry set", attr)
		}
		same(t, m, want, "attr %02X", attr)
	}
	if m.Banks[0] != stored {
		t.Error("bank 1 changed")
	}
}

func TestSprdrawClips(t *testing.T) {
	most := 0
	m, blank := newSprites(t, 0)
	try := func(x, y int, attr byte) {
		t.Helper()
		row := y
		if y > 240 {
			row = y - 256
		}
		want := *blank
		want.sprite(m, 5, x, row, attr)
		clearPage(m)
		most = max(most, drawSprite(t, m, 5, x, y, attr))
		if m.CPU.C {
			t.Fatalf("(%d, %d): carry set", x, y)
		}
		same(t, m, &want, "sprite at (%d, %d) attr %02X", x, y, attr)
	}
	for attr := range byte(4) {
		var xs []int
		for x := -17; x <= 1; x++ {
			xs = append(xs, x)
		}
		for x := 303; x <= 321; x++ {
			xs = append(xs, x)
		}
		for _, x := range append(xs, -32768, 32767, -256, 255, 256, 512, 575) {
			for _, y := range []int{50, 190, 253} {
				try(x, y, attr)
			}
		}
		for y := range 256 {
			try(100, y, attr)
		}
	}
	t.Logf("at most %d cycles", most)
	if most > 600 {
		t.Errorf("%d cycles, want at most 600", most)
	}
}

func TestSpritesLeaveOtherStateAlone(t *testing.T) {
	for _, call := range []struct {
		name    string
		addr    uint16
		a, x    byte
		changes func(sel int) int // the bank that changes, or -1
	}{
		{"SPRPUT", kSprPut, 3, 0, func(int) int { return 0 }},
		{"SPRPLOT", kSprPlot, 6, 3, func(int) int { return 0 }},
		{"SPRDRAW", kSprDraw, 3, 0x20, func(sel int) int {
			if sel < 2 {
				return -1
			}
			return sel - 1
		}},
	} {
		for sel := range 4 {
			for _, on := range []bool{false, true} {
				m := newShapes(t)
				for i := range spriteSize {
					m.Banks[0][spritesAt+3*spriteSize+i] = 0x99
				}
				for a := range 0x100 {
					m.CPU.Memory[a] = byte(a) ^ 0x5a
				}
				pokeWord(m, 0x12, 100)
				pokeWord(m, 0x16, 0x3000)
				if on {
					for _, a := range []uint16{0x0803, 0x0805, 0x0855} {
						cpu.Store(m.CPU, a, 0)
					}
				}
				cpu.Store(m.CPU, 0x0870, byte(sel))
				banks, zp := m.Banks, [256]byte(m.CPU.Memory[:256])
				callSprite(t, m, call.addr, call.a, call.x, 50)
				if m.CPU.C {
					t.Errorf("%s, BANKSEL %d: carry set", call.name, sel)
				}
				for a := 0x0a; a < 0x100; a++ {
					if m.CPU.Memory[a] != zp[a] {
						t.Errorf("%s, BANKSEL %d: $%02X changed", call.name, sel, a)
					}
				}
				for i := range banks {
					if changed := m.Banks[i] != banks[i]; changed != (i == call.changes(sel)) {
						t.Errorf("%s, BANKSEL %d: bank %d changed is %v", call.name, sel, i+1, changed)
					}
				}
				for _, a := range []uint16{0x0813, 0x0814, 0x081c} {
					if v := cpu.Load(m.CPU, a); v&0x80 != 0 != on {
						t.Errorf("%s: soft switch $%04X is %02X", call.name, a, v)
					}
				}
				if v := cpu.Load(m.CPU, 0x0870); v != byte(sel) {
					t.Errorf("%s: BANKSEL is %d, want %d", call.name, v, sel)
				}
			}
		}
	}
}

// TestSpritesExample steps the example long enough for every swimmer to cross
// its edges, and compares each frame with the background and the sprites.
func TestSpritesExample(t *testing.T) {
	m := newShapes(t)
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "sprites.asm")); err != nil {
		t.Fatal(err)
	}
	type swimmer struct {
		n, x, y, dx, dy int
		attr            byte
	}
	swim := []swimmer{{0, 30, 60, 2, 0, 0x10}, {0, 270, 110, -1, 0, 0x21}, {1, 90, 150, 0, -1, 0x10}, {1, 200, 20, 0, 1, 0x22}}
	var back canvas
	back.rect(point{0, 0}, point{319, 179}, 4, true)
	back.rect(point{0, 180}, point{319, 199}, 3, true)
	back.rect(point{40, 130}, point{44, 179}, 2, true)
	back.rect(point{250, 110}, point{256, 179}, 2, true)
	pc, was := uint16(0x0a00), m.CPU.Cycles
	for frame := range 400 {
		res := computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
		if res.Stop != "brk" || m.CPU.Memory[0x28] != 1 {
			t.Fatalf("frame %d: stop %q pc $%04X mode %d", frame, res.Stop, m.CPU.PC, m.CPU.Memory[0x28])
		}
		pc = m.CPU.PC
		if took := m.CPU.Cycles - was; frame > 0 && (took < jiffy-1000 || took > jiffy+1000) {
			t.Fatalf("frame %d took %d cycles, want about %d", frame, took, jiffy)
		}
		was = m.CPU.Cycles
		want := back
		for i := range swim {
			s := &swim[i]
			want.sprite(m, s.n, s.x, s.y, s.attr)
			if s.x += s.dx; s.x >= 320 {
				s.x = -16
			} else if s.x < -16 {
				s.x = 319
			}
			if s.y += s.dy; s.y > 240 {
				s.y -= 256
			} else if s.y < -15 {
				s.y += 256
			}
		}
		same(t, m, &want, "frame %d", frame)
	}
	if spritePixel(m, 0, 12, 7) == 0 || spritePixel(m, 1, 8, 5) == 0 {
		t.Error("a sprite is empty")
	}
	m.CPU.Memory[0x27] = 0xa0
	res := computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
	if res.Stop == "brk" || m.CPU.Memory[0x28] != 0 {
		t.Errorf("after a key: stop %q, mode %d", res.Stop, m.CPU.Memory[0x28])
	}
}

func TestSpritesStartEmpty(t *testing.T) {
	m := newShapes(t)
	for i, b := range m.Banks[0][spritesAt : spritesAt+sprites*spriteSize] {
		if b != 0 {
			t.Fatalf("byte %d is %02X", i, b)
		}
	}
}
