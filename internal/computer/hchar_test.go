package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

const (
	hcharFG   = 0x1b
	hcharBG   = 0x1c
	hcharFlag = 0x1d
)

// drawChar runs HCHAR for ch at (x, y) with the given colors and returns the
// computer.
func drawChar(t *testing.T, m *computer.Computer, ch byte, x uint16, y, fg, bg, flag byte) {
	t.Helper()
	c := m.CPU
	c.Memory[0x12] = byte(x)
	c.Memory[0x13] = byte(x >> 8)
	c.Memory[hcharFG] = fg
	c.Memory[hcharBG] = bg
	c.Memory[hcharFlag] = flag
	c.A = ch
	c.Y = y
	res := cpu.CallFromMemory(c, 0xfff3, cpu.RunOptions{Limit: 2000000})
	if res.Stop != "rts" {
		t.Fatalf("stop = %q", res.Stop)
	}
}

func TestHCHARGlyphAtOrigin(t *testing.T) {
	m := newMachine(t)
	drawChar(t, m, 'A', 0, 0, 7, 0, 0)
	font := m.Text()
	hires := m.Bank(computer.Hires1)
	for y := 0; y < 8; y++ {
		row := font[text.FontBase+int('A'-text.FontFirst)*text.FontRows+y]
		for x := 0; x < 8; x++ {
			want := byte(0)
			if row&(0x80>>x) != 0 {
				want = 7
			}
			if got := hires[y*320+x]; got != want {
				t.Fatalf("pixel (%d,%d) = %d, want %d", x, y, got, want)
			}
		}
	}
	for i := 8*320 + 0; i < 64000; i++ {
		if hires[i] != 0 {
			t.Fatalf("byte %d outside the cell changed", i)
		}
	}
	if m.CPU.Memory[0x12] != 0 || m.CPU.Memory[0x13] != 0 {
		t.Fatal("BITX changed")
	}
}

func TestHCHAROpaqueBackground(t *testing.T) {
	m := newMachine(t)
	hires := m.Bank(computer.Hires1)
	for i := 0; i < 8; i++ {
		hires[i] = 0xff
	}
	drawChar(t, m, ' ', 0, 0, 7, 3, 0x80)
	for i := 0; i < 8; i++ {
		if hires[i] != 3 {
			t.Fatalf("offset %d = %02X, want 03", i, hires[i])
		}
	}
}

func TestHCHARTransparentKeepsPixels(t *testing.T) {
	m := newMachine(t)
	hires := m.Bank(computer.Hires1)
	hires[0] = 0xee
	drawChar(t, m, ' ', 0, 0, 7, 3, 0)
	if hires[0] != 0xee {
		t.Fatalf("offset 0 = %02X", hires[0])
	}
}

func TestHCHARClipsRightEdge(t *testing.T) {
	m := newMachine(t)
	hires := m.Bank(computer.Hires1)
	drawChar(t, m, ' ', 316, 0, 7, 3, 0x80)
	for x := 316; x < 320; x++ {
		if hires[x] != 3 {
			t.Fatalf("column %d = %02X", x, hires[x])
		}
	}
	if hires[320] != 0 {
		t.Fatalf("row 1 column 0 = %02X, want 00", hires[320])
	}
}

func TestHCHARClipsBottomAndOffscreen(t *testing.T) {
	m := newMachine(t)
	hires := m.Bank(computer.Hires1)
	drawChar(t, m, ' ', 0, 196, 7, 3, 0x80)
	if hires[199*320] != 3 || hires[196*320] != 3 {
		t.Fatal("rows 196-199 not painted")
	}
	drawChar(t, m, ' ', 0, 200, 7, 5, 0x80)
	drawChar(t, m, ' ', 320, 0, 7, 5, 0x80)
	drawChar(t, m, ' ', 0x1ff, 0, 7, 5, 0x80)
	for i, v := range hires[:64000] {
		if v == 5 {
			t.Fatalf("offscreen draw wrote offset %d", i)
		}
	}
}

func TestHCHAROutOfRangeCharDrawsBlank(t *testing.T) {
	m := newMachine(t)
	hires := m.Bank(computer.Hires1)
	drawChar(t, m, 0x01, 0, 0, 7, 3, 0x80)
	drawChar(t, m, 0xc1, 8, 0, 7, 3, 0x80)
	for x := 0; x < 16; x++ {
		if hires[x] != 3 {
			t.Fatalf("column %d = %02X, want blank glyph on background", x, hires[x])
		}
	}
}

func TestHCHARDrawsOnBankBANKSELNames(t *testing.T) {
	m := newMachine(t)
	cpu.Store(m.CPU, computer.BankSel, 0x03)
	drawChar(t, m, 'A', 0, 0, 7, 0, 0)
	ink := false
	for _, v := range m.Bank(computer.Hires2)[:8] {
		ink = ink || v == 7
	}
	if !ink {
		t.Fatal("bank 3 not drawn")
	}
	for i, v := range m.Bank(computer.Hires1)[:64000] {
		if v != 0 {
			t.Fatalf("bank 2 offset %d changed", i)
		}
	}
}
