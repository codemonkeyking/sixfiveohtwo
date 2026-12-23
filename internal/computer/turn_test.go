package computer_test

import (
	"math"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
)

// The turning entries (ADR 0120).
const (
	kTrnDraw = 0xedf1
	kSprTurn = 0xedf4

	turnedAt   = 0x3000 // in bank 1
	turnedSize = 288
	turnedN    = 64
	turnedSide = 24
)

// turnedPixel is the color of a turned picture's pixel.
func turnedPixel(m *computer.Computer, p, col, row int) byte {
	b := m.Banks[0][turnedAt+p*turnedSize+row*12+col/2]
	if col&1 == 0 {
		b >>= 4
	}
	return b & 15
}

// turnReference is the picture SPRTURN should make of sprite n.
func turnReference(m *computer.Computer, n, angle int) (pic [turnedSize]byte) {
	sin, cos := math.Sincos(float64(angle) * math.Pi / 128)
	s, c := int(math.Round(256*sin)), int(math.Round(256*cos))
	for y := range turnedSide {
		for x := range turnedSide {
			dx, dy := 2*x-23, 2*y-23
			col, row := (dx*c+dy*s+4096)>>9, (dy*c-dx*s+4096)>>9
			if col < 0 || col > 15 || row < 0 || row > 15 {
				continue
			}
			p := spritePixel(m, n, col, row)
			if x&1 == 0 {
				p <<= 4
			}
			pic[y*12+x/2] |= p
		}
	}
	return pic
}

// turned draws picture p as TRNDRAW should, for a sprite at (x, y).
func (c *canvas) turned(m *computer.Computer, p, x, y int, attr byte) {
	for row := range turnedSide {
		for col := range turnedSide {
			sc, sr := col, row
			if attr&1 != 0 {
				sc = 23 - col
			}
			if attr&2 != 0 {
				sr = 23 - row
			}
			if v := turnedPixel(m, p, sc, sr); v != 0 {
				c.set(x-4+col, y-4+row, attr&0xf0|v)
			}
		}
	}
}

func turnSprite(t *testing.T, m *computer.Computer, n, p, angle int) int {
	t.Helper()
	return callSprite(t, m, kSprTurn, byte(n), byte(p), byte(angle))
}

func drawTurned(t *testing.T, m *computer.Computer, p, x, y int, attr byte) int {
	t.Helper()
	pokeWord(m, 0x12, x)
	return callSprite(t, m, kTrnDraw, byte(p), attr, byte(y))
}

func TestTurningEntriesAreJumps(t *testing.T) {
	m := newShapes(t)
	for _, a := range []int{kTrnDraw, kSprTurn, kSprPut, kSprPlot, kSprDraw} {
		if m.CPU.Memory[a] != 0x4c {
			t.Errorf("$%04X holds %02X, want a JMP", a, m.CPU.Memory[a])
		}
	}
}

func TestIncludeNamesTurning(t *testing.T) {
	c := runTimed(t, `
  LDA #<TXTURNED
  STA $3000
  LDA #>TXTURNED
  STA $3001
  BRK
  .byte <KSPRTURN, >KSPRTURN, <KTRNDRAW, >KTRNDRAW
`)
	if c.Memory[0x3000] != 0 || c.Memory[0x3001] != 0x30 {
		t.Errorf("TXTURNED is $%02X%02X", c.Memory[0x3001], c.Memory[0x3000])
	}
	if got := [4]byte(c.Memory[0x0a0b:0x0a0f]); got != [4]byte{0xf4, 0xed, 0xf1, 0xed} {
		t.Errorf("entries are % X", got)
	}
}

func TestTurnedPicturesStartEmpty(t *testing.T) {
	m := newShapes(t)
	for i, b := range m.Banks[0][turnedAt : turnedAt+turnedN*turnedSize] {
		if b != 0 {
			t.Fatalf("byte %d is %02X", i, b)
		}
	}
}

func TestSprturnMatchesReference(t *testing.T) {
	m, _ := newSprites(t, 0)
	for i := range turnedN * turnedSize {
		m.Banks[0][turnedAt+i] = 0xff
	}
	most := 0
	try := func(n, p, angle int) {
		t.Helper()
		want := m.Banks
		pic := turnReference(m, n, angle)
		copy(want[0][turnedAt+p*turnedSize:], pic[:])
		most = max(most, turnSprite(t, m, n, p, angle))
		if m.CPU.C || m.Banks != want {
			t.Fatalf("sprite %d, picture %d, angle %d: C=%v, banks match %v", n, p, angle, m.CPU.C, m.Banks == want)
		}
	}
	for angle := range 256 {
		try(angle%32, (angle*5)%64, angle)
	}
	for _, n := range []int{0, 31} {
		for _, p := range []int{0, 63} {
			try(n, p, 32)
		}
	}
	t.Logf("at most %d cycles", most)
	if most > 100000 {
		t.Errorf("%d cycles, want at most 100000", most)
	}
}

func TestSprturnKnownPictures(t *testing.T) {
	m := newShapes(t)
	at := spritesAt + 3*spriteSize
	m.Banks[0][at] = 0x90
	turnSprite(t, m, 3, 7, 64)
	for row := range turnedSide {
		for col := range turnedSide {
			want := byte(0)
			if col == 19 && row == 4 {
				want = 9
			}
			if got := turnedPixel(m, 7, col, row); got != want {
				t.Errorf("quarter turn: pixel (%d, %d) is %d, want %d", col, row, got, want)
			}
		}
	}
	for i := range spriteSize {
		m.Banks[0][at+i] = 0x99
	}
	turnSprite(t, m, 3, 7, 32)
	lit := 0
	for row := range turnedSide {
		for col := range turnedSide {
			if turnedPixel(m, 7, col, row) == 9 {
				lit++
			}
		}
	}
	if lit != 264 || turnedPixel(m, 7, 10, 1) != 0 || turnedPixel(m, 7, 11, 1) != 9 {
		t.Errorf("eighth turn: %d pixels lit, want 264", lit)
	}
}

func TestTurningRefusesBadNumbers(t *testing.T) {
	m, _ := newSprites(t, 5)
	was := m.Banks
	pokeWord(m, 0x12, 100)
	for _, call := range []struct {
		addr uint16
		a, x byte
	}{
		{kSprTurn, 32, 0}, {kSprTurn, 255, 0}, {kSprTurn, 0, 64}, {kSprTurn, 0, 255},
		{kTrnDraw, 64, 0}, {kTrnDraw, 255, 0},
	} {
		m.CPU.C = false
		callSprite(t, m, call.addr, call.a, call.x, 50)
		if !m.CPU.C {
			t.Errorf("$%04X, A=%d X=%d: carry clear", call.addr, call.a, call.x)
		}
	}
	if m.Banks != was {
		t.Error("a bank changed")
	}
}

func TestTrndrawMatchesReference(t *testing.T) {
	m, want := newSprites(t, 5)
	for p := range 8 {
		turnSprite(t, m, p, p*9, p*37)
	}
	stored := m.Banks[0]
	for i, attr := range []byte{0, 1, 2, 3, 0x20, 0xf3, 0x5c, 0x31} {
		x, y := 7+33*i, 11+20*i
		want.turned(m, i*9, x, y, attr)
		drawTurned(t, m, i*9, x, y, attr)
		if m.CPU.C {
			t.Errorf("attr %02X: carry set", attr)
		}
		same(t, m, want, "attr %02X", attr)
	}
	if m.Banks[0] != stored {
		t.Error("bank 1 changed")
	}
}

func TestTrndrawUnturnedIsSprdraw(t *testing.T) {
	m, _ := newSprites(t, 5)
	m.Banks[2] = m.Banks[1]
	turnSprite(t, m, 6, 11, 0)
	for i, at := range []point{{100, 50}, {-3, 253}, {310, 190}, {0, 0}} {
		attr := byte(0x40 + i)
		cpu.Store(m.CPU, 0x0870, 2)
		drawSprite(t, m, 6, at.x, at.y, attr)
		cpu.Store(m.CPU, 0x0870, 3)
		drawTurned(t, m, 11, at.x, at.y, attr)
		if m.Banks[1] != m.Banks[2] {
			t.Fatalf("(%d, %d) attr %02X: the pages differ", at.x, at.y, attr)
		}
	}
}

func TestTrndrawClips(t *testing.T) {
	most := 0
	m, blank := newSprites(t, 0)
	turnSprite(t, m, 5, 63, 32)
	try := func(x, y int, attr byte) {
		t.Helper()
		row := y
		if y > 236 {
			row = y - 256
		}
		want := *blank
		want.turned(m, 63, x, row, attr)
		clearPage(m)
		most = max(most, drawTurned(t, m, 63, x, y, attr))
		if m.CPU.C {
			t.Fatalf("(%d, %d): carry set", x, y)
		}
		same(t, m, &want, "picture at (%d, %d) attr %02X", x, y, attr)
	}
	for attr := range byte(4) {
		var xs []int
		for x := -21; x <= 5; x++ {
			xs = append(xs, x)
		}
		for x := 299; x <= 325; x++ {
			xs = append(xs, x)
		}
		for _, x := range append(xs, -32768, 32767, -256, 255, 256, 260, 512, 575) {
			for _, y := range []int{50, 190, 253} {
				try(x, y, attr)
			}
		}
		for y := range 256 {
			try(100, y, attr)
		}
	}
	t.Logf("at most %d cycles", most)
	if most > 700 {
		t.Errorf("%d cycles, want at most 700", most)
	}
}

func TestTurningLeavesOtherStateAlone(t *testing.T) {
	for _, addr := range []uint16{kSprTurn, kTrnDraw} {
		for sel := range 4 {
			for _, on := range []bool{false, true} {
				m, _ := newSprites(t, 5)
				turnSprite(t, m, 1, 3, 20)
				pic := turnReference(m, 3, 50)
				for a := range 0x100 {
					m.CPU.Memory[a] = byte(a) ^ 0x5a
				}
				pokeWord(m, 0x12, 100)
				if on {
					for _, a := range []uint16{0x0803, 0x0805, 0x0855} {
						cpu.Store(m.CPU, a, 0)
					}
				}
				cpu.Store(m.CPU, 0x0870, byte(sel))
				banks, mem := m.Banks, m.CPU.Memory
				changes := 0
				if addr == kTrnDraw {
					changes = sel - 1
					if sel < 2 {
						changes = -1
					}
				}
				callSprite(t, m, addr, 3, 3, 50)
				if m.CPU.C {
					t.Errorf("$%04X, BANKSEL %d: carry set", addr, sel)
				}
				if addr == kSprTurn && [turnedSize]byte(m.Banks[0][turnedAt+3*turnedSize:][:turnedSize]) != pic {
					t.Errorf("BANKSEL %d, switches %v: wrong picture", sel, on)
				}
				for a := 0x0a; a < 0xd000; a++ {
					stack, io := a>>8 == 1, a >= 0x0800 && a < 0x0a00
					if !stack && !io && m.CPU.Memory[a] != mem[a] {
						t.Errorf("$%04X, BANKSEL %d: $%04X changed", addr, sel, a)
					}
				}
				for i := range banks {
					if changed := m.Banks[i] != banks[i]; changed != (i == changes) {
						t.Errorf("$%04X, BANKSEL %d: bank %d changed is %v", addr, sel, i+1, changed)
					}
				}
				for _, a := range []uint16{0x0813, 0x0814, 0x081c} {
					if v := cpu.Load(m.CPU, a); v&0x80 != 0 != on {
						t.Errorf("$%04X: soft switch $%04X is %02X", addr, a, v)
					}
				}
				if v := cpu.Load(m.CPU, 0x0870); v != byte(sel) {
					t.Errorf("$%04X: BANKSEL is %d, want %d", addr, v, sel)
				}
			}
		}
	}
}

// TestSpinExample steps the example while its ship crosses the page, and
// compares each frame with the background and one turned picture.
func TestSpinExample(t *testing.T) {
	m := newShapes(t)
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "spin.asm")); err != nil {
		t.Fatal(err)
	}
	const headings, hold, glide = 16, 8, 4 // frames a heading and a column last
	pc, was := uint16(0x0a00), m.CPU.Cycles
	x, seen := -20, map[[turnedSize]byte]bool{}
	for frame := range 1500 {
		res := computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
		if res.Stop != "brk" || m.CPU.Memory[0x28] != 1 {
			t.Fatalf("frame %d: stop %q pc $%04X mode %d", frame, res.Stop, m.CPU.PC, m.CPU.Memory[0x28])
		}
		pc = m.CPU.PC
		if took := m.CPU.Cycles - was; frame > 0 && (took < jiffy-1000 || took > jiffy+1000) {
			t.Fatalf("frame %d took %d cycles, want about %d", frame, took, jiffy)
		}
		was = m.CPU.Cycles
		p := frame / hold % headings
		if frame < headings*hold {
			pic := [turnedSize]byte(m.Banks[0][turnedAt+p*turnedSize:][:turnedSize])
			if pic != turnReference(m, 0, p*256/headings) {
				t.Fatalf("picture %d is not sprite 0 turned", p)
			}
			seen[pic] = true
		}
		want := canvas(m.Banks[2][:len(canvas{})])
		if want == (canvas{}) {
			t.Fatal("the background is empty")
		}
		want.turned(m, p, x, 92, 0x10)
		same(t, m, &want, "frame %d", frame)
		if (frame+1)%glide == 0 {
			if x++; x == 324 {
				x = -20
			}
		}
	}
	if len(seen) != headings {
		t.Errorf("%d different pictures, want %d", len(seen), headings)
	}
	m.CPU.Memory[0x27] = 0xa0
	res := computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
	if res.Stop == "brk" || m.CPU.Memory[0x28] != 0 {
		t.Errorf("after a key: stop %q, mode %d", res.Stop, m.CPU.Memory[0x28])
	}
}
