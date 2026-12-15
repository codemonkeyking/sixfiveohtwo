package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const kline = 0xfff6

// drawLine runs LINE from (x0, y0) to (x1, y1) in color.
func drawLine(t *testing.T, m *computer.Computer, x0 uint16, y0 byte, x1 uint16, y1, color byte) {
	t.Helper()
	c := m.CPU
	c.Memory[0x12] = byte(x0)
	c.Memory[0x13] = byte(x0 >> 8)
	c.Memory[0x14] = byte(x1)
	c.Memory[0x15] = byte(x1 >> 8)
	c.Memory[0x16] = y1
	c.A = color
	c.Y = y0
	res := cpu.CallFromMemory(c, kline, cpu.RunOptions{Limit: 20000000})
	if res.Stop != "rts" {
		t.Fatalf("stop = %q", res.Stop)
	}
}

func lit(m *computer.Computer) map[[2]int]bool {
	px := map[[2]int]bool{}
	b := m.Bank(computer.Hires1)
	for i := 0; i < 64000; i++ {
		if b[i] != 0 {
			px[[2]int{i % 320, i / 320}] = true
		}
	}
	return px
}

func TestLINEHorizontalAndVertical(t *testing.T) {
	m := newMachine(t)
	drawLine(t, m, 10, 5, 19, 5, 7)
	px := lit(m)
	if len(px) != 10 {
		t.Fatalf("%d pixels", len(px))
	}
	for x := 10; x <= 19; x++ {
		if !px[[2]int{x, 5}] {
			t.Fatalf("missing (%d,5)", x)
		}
	}
	m = newMachine(t)
	drawLine(t, m, 300, 190, 300, 181, 7)
	if px = lit(m); len(px) != 10 || !px[[2]int{300, 181}] || !px[[2]int{300, 190}] {
		t.Fatalf("vertical: %v", px)
	}
}

func TestLINEDiagonalAndReverseAgree(t *testing.T) {
	m := newMachine(t)
	drawLine(t, m, 0, 0, 199, 199, 3)
	px := lit(m)
	if len(px) != 200 {
		t.Fatalf("%d pixels", len(px))
	}
	for i := 0; i < 200; i++ {
		if !px[[2]int{i, i}] {
			t.Fatalf("missing (%d,%d)", i, i)
		}
	}
	m = newMachine(t)
	drawLine(t, m, 199, 199, 0, 0, 3)
	rev := lit(m)
	for k := range px {
		if !rev[k] {
			t.Fatalf("reverse misses %v", k)
		}
	}
}

func TestLINEShallowAndSteepTouchEnds(t *testing.T) {
	for _, l := range [][4]int{{5, 10, 315, 40}, {315, 40, 5, 10}, {100, 5, 120, 195}, {120, 195, 100, 5}, {319, 0, 0, 199}} {
		m := newMachine(t)
		drawLine(t, m, uint16(l[0]), byte(l[1]), uint16(l[2]), byte(l[3]), 9)
		px := lit(m)
		if !px[[2]int{l[0], l[1]}] || !px[[2]int{l[2], l[3]}] {
			t.Fatalf("line %v misses an end", l)
		}
		dx, dy := l[2]-l[0], l[3]-l[1]
		if dx < 0 {
			dx = -dx
		}
		if dy < 0 {
			dy = -dy
		}
		want := max(dx, dy) + 1
		if len(px) != want {
			t.Fatalf("line %v: %d pixels, want %d", l, len(px), want)
		}
	}
}

func TestLINESinglePoint(t *testing.T) {
	m := newMachine(t)
	drawLine(t, m, 50, 60, 50, 60, 5)
	if px := lit(m); len(px) != 1 || !px[[2]int{50, 60}] {
		t.Fatalf("%v", px)
	}
}

func TestLINEOutOfRangeDrawsNothing(t *testing.T) {
	for _, l := range [][4]int{{0, 0, 320, 10}, {320, 0, 10, 10}, {0, 200, 10, 10}, {0, 0, 10, 200}} {
		m := newMachine(t)
		drawLine(t, m, uint16(l[0]), byte(l[1]), uint16(l[2]), byte(l[3]), 7)
		if px := lit(m); len(px) != 0 {
			t.Fatalf("line %v drew %d pixels", l, len(px))
		}
	}
}

func TestLINEDrawsOnBANKSELBank(t *testing.T) {
	m := newMachine(t)
	cpu.Store(m.CPU, computer.BankSel, 0x03)
	drawLine(t, m, 0, 0, 9, 0, 7)
	if len(lit(m)) != 0 {
		t.Fatal("page 1 changed")
	}
	if m.Bank(computer.Hires2)[9] != 7 {
		t.Fatal("page 2 not drawn")
	}
}
