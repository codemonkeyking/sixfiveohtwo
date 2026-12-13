package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const coutJSR = 0xfded

// cout sends each byte to COUT starting at col,row and returns the CPU.
func cout(t *testing.T, col, row byte, bytes ...byte) *cpu.CPU {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	c.Memory[0x24] = col
	c.Memory[0x25] = row
	for _, b := range bytes {
		c.A = b
		cpu.CallFromMemory(c, coutJSR, cpu.RunOptions{Limit: 200000})
		if (b == 0x0d || b == 0x08) && c.A != b {
			t.Fatalf("A %02X after COUT %02X", c.A, b)
		}
	}
	return c
}

func wantCursor(t *testing.T, c *cpu.CPU, col, row byte) {
	t.Helper()
	if c.Memory[0x24] != col || c.Memory[0x25] != row {
		t.Fatalf("cursor %d,%d want %d,%d", c.Memory[0x24], c.Memory[0x25], col, row)
	}
}

func TestCOUTReturnStartsNextRow(t *testing.T) {
	c := cout(t, 0, 0, 'A', 'B', 0x0d, 'C')
	if glyphAt(c, 0, 0) != 'A' || glyphAt(c, 0, 1) != 'B' || glyphAt(c, 0, 2) == 0x0d {
		t.Fatalf("row 0 %q %q %q", glyphAt(c, 0, 0), glyphAt(c, 0, 1), glyphAt(c, 0, 2))
	}
	if glyphAt(c, 1, 0) != 'C' {
		t.Fatalf("row 1 %q", glyphAt(c, 1, 0))
	}
	wantCursor(t, c, 1, 1)
}

func TestCOUTReturnOnBottomRowScrolls(t *testing.T) {
	c := cout(t, 0, 23, 'Z', 0x0d)
	if glyphAt(c, 22, 0) != 'Z' {
		t.Fatalf("row 22 %q", glyphAt(c, 22, 0))
	}
	if glyphAt(c, 23, 0) == 'Z' {
		t.Fatal("row 23 not cleared")
	}
	wantCursor(t, c, 0, 23)
}

func TestCOUTBackspaceMovesBack(t *testing.T) {
	c := cout(t, 0, 0, 'A', 'B', 0x08, 0x20, 0x08)
	if glyphAt(c, 0, 0) != 'A' || glyphAt(c, 0, 1) != 0x20 {
		t.Fatalf("row 0 %q %q", glyphAt(c, 0, 0), glyphAt(c, 0, 1))
	}
	wantCursor(t, c, 1, 0)
}

func TestCOUTBackspaceAtColumnZero(t *testing.T) {
	c := cout(t, 0, 3, 0x08)
	wantCursor(t, c, 79, 2)
	c = cout(t, 0, 0, 0x08)
	wantCursor(t, c, 0, 0)
	if glyphAt(c, 0, 0) == 0x08 {
		t.Fatal("wrote BS")
	}
}

func TestCHROUTStillWritesControlGlyphs(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	c.A = 0x0d
	cpu.CallFromMemory(c, 0xffd2, cpu.RunOptions{Limit: 200000})
	if glyphAt(c, 0, 0) != 0x0d {
		t.Fatalf("glyph %02X", glyphAt(c, 0, 0))
	}
}
