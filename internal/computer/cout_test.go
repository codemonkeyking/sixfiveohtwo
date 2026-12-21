package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const coutJSR = 0xfded

// cout sends each byte to COUT starting at col,row and returns the CPU.
func cout(t *testing.T, col, row byte, bytes ...byte) *computer.Computer {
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
		if (b == 0x0d || b == 0x08 || b == 0x09) && c.A != b {
			t.Fatalf("A %02X after COUT %02X", c.A, b)
		}
	}
	return m
}

func wantCursor(t *testing.T, c *cpu.CPU, col, row byte) {
	t.Helper()
	if c.Memory[0x24] != col || c.Memory[0x25] != row {
		t.Fatalf("cursor %d,%d want %d,%d", c.Memory[0x24], c.Memory[0x25], col, row)
	}
}

func TestCOUTReturnStartsNextRow(t *testing.T) {
	m := cout(t, 0, 0, 'A', 'B', 0x0d, 'C')
	if glyphAt(m, 0, 0) != 'A' || glyphAt(m, 0, 1) != 'B' || glyphAt(m, 0, 2) == 0x0d {
		t.Fatalf("row 0 %q %q %q", glyphAt(m, 0, 0), glyphAt(m, 0, 1), glyphAt(m, 0, 2))
	}
	if glyphAt(m, 1, 0) != 'C' {
		t.Fatalf("row 1 %q", glyphAt(m, 1, 0))
	}
	wantCursor(t, m.CPU, 1, 1)
}

func TestCOUTReturnOnBottomRowScrolls(t *testing.T) {
	m := cout(t, 0, 23, 'Z', 0x0d)
	if glyphAt(m, 22, 0) != 'Z' {
		t.Fatalf("row 22 %q", glyphAt(m, 22, 0))
	}
	if glyphAt(m, 23, 0) == 'Z' {
		t.Fatal("row 23 not cleared")
	}
	wantCursor(t, m.CPU, 0, 23)
}

func TestCOUTBackspaceMovesBack(t *testing.T) {
	m := cout(t, 0, 0, 'A', 'B', 0x08, 0x20, 0x08)
	if glyphAt(m, 0, 0) != 'A' || glyphAt(m, 0, 1) != 0x20 {
		t.Fatalf("row 0 %q %q", glyphAt(m, 0, 0), glyphAt(m, 0, 1))
	}
	wantCursor(t, m.CPU, 1, 0)
}

func TestCOUTBackspaceAtColumnZero(t *testing.T) {
	m := cout(t, 0, 3, 0x08)
	wantCursor(t, m.CPU, 79, 2)
	m = cout(t, 0, 0, 0x08)
	wantCursor(t, m.CPU, 0, 0)
	if glyphAt(m, 0, 0) == 0x08 {
		t.Fatal("wrote BS")
	}
}

func TestCHROUTStillWritesControlGlyphs(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	m.CPU.A = 0x0d
	cpu.CallFromMemory(c, 0xffd2, cpu.RunOptions{Limit: 200000})
	if glyphAt(m, 0, 0) != 0x0d {
		t.Fatalf("glyph %02X", glyphAt(m, 0, 0))
	}
}

func TestCOUTTabPadsToNextMultipleOfFour(t *testing.T) {
	for _, tc := range []struct{ col, spaces byte }{{0, 4}, {1, 3}, {2, 2}, {3, 1}, {4, 4}} {
		m := cout(t, tc.col, 0, 0x09)
		for i := byte(0); i < tc.spaces; i++ {
			if g := glyphAt(m, 0, int(tc.col+i)); g != 0x20 {
				t.Fatalf("col %d: cell %d is %02X", tc.col, tc.col+i, g)
			}
		}
		wantCursor(t, m.CPU, tc.col+tc.spaces, 0)
	}
}

func TestCOUTTabAtLastColumnWraps(t *testing.T) {
	m := cout(t, 79, 0, 0x09)
	wantCursor(t, m.CPU, 0, 1)
}

func TestCOUTTabKeepsA(t *testing.T) {
	m := cout(t, 0, 0, 0x09)
	if m.CPU.A != 0x09 {
		t.Fatalf("A %02X", m.CPU.A)
	}
}

func TestCHROUTWritesTabAsGlyph(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.A = 0x09
	cpu.CallFromMemory(m.CPU, 0xffd2, cpu.RunOptions{Limit: 200000})
	if glyphAt(m, 0, 0) != 0x09 {
		t.Fatalf("glyph %02X", glyphAt(m, 0, 0))
	}
	wantCursor(t, m.CPU, 1, 0)
}
