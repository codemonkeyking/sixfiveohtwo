package computer_test

import (
	"math/rand"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
)

// The shape entries (ADR 0118).
const (
	kFOval = 0xff00
	kLine  = 0xfff6
	kOval  = 0xe3f1
	kRect  = 0xe3f4
	kFRect = 0xe3f7
	kPoly  = 0xe3fa
	kFPoly = 0xe3fd

	polyAt = 0x3000 // point table
	workAt = 0x3103 // work area, not page aligned

	pageW, pageH = 320, 200
)

type point struct{ x, y int }

// canvas is the Go reference for a hires page.
type canvas [pageW * pageH]byte

func (c *canvas) set(x, y int, color byte) {
	if x >= 0 && x < pageW && y >= 0 && y < pageH {
		c[y*pageW+x] = color
	}
}

func iabs(n int) int {
	if n < 0 {
		return -n
	}
	return n
}

// line steps as LINE does, on an unbounded page.
func (c *canvas) line(a, b point, color byte) {
	dx, dy := iabs(b.x-a.x), iabs(b.y-a.y)
	sx, sy := 1, 1
	if b.x < a.x {
		sx = -1
	}
	if b.y < a.y {
		sy = -1
	}
	e := dx - dy
	for {
		c.set(a.x, a.y, color)
		if a == b {
			return
		}
		e2 := 2 * e
		if e2+dy > 0 {
			e -= dy
			a.x += sx
		}
		if e2-dx < 0 {
			e += dx
			a.y += sy
		}
	}
}

func (c *canvas) poly(pts []point, color byte) {
	for i, p := range pts {
		c.line(p, pts[(i+1)%len(pts)], color)
	}
}

// fpoly sets the outline and every pixel inside by the even-odd rule.
func (c *canvas) fpoly(pts []point, color byte) {
	for y := range pageH {
		for x := range pageW {
			in := false
			for i, a := range pts {
				b := pts[(i+1)%len(pts)]
				if a.y > b.y {
					a, b = b, a
				}
				// The crossing at row y is right of x.
				if a.y <= y && y < b.y && (b.x-a.x)*(y-a.y) > (x-a.x)*(b.y-a.y) {
					in = !in
				}
			}
			if in {
				c.set(x, y, color)
			}
		}
	}
	c.poly(pts, color)
}

func (c *canvas) oval(cx, cy, rx, ry int, color byte, fill bool) {
	in := func(dx, dy int) bool {
		return iabs(dx) <= rx && iabs(dy) <= ry && dx*dx*ry*ry+dy*dy*rx*rx <= rx*rx*ry*ry
	}
	for dy := -ry; dy <= ry; dy++ {
		for dx := -rx; dx <= rx; dx++ {
			if in(dx, dy) && (fill || !in(dx-1, dy) || !in(dx+1, dy) || !in(dx, dy-1) || !in(dx, dy+1)) {
				c.set(cx+dx, cy+dy, color)
			}
		}
	}
}

func (c *canvas) rect(a, b point, color byte, fill bool) {
	x0, x1, y0, y1 := min(a.x, b.x), max(a.x, b.x), min(a.y, b.y), max(a.y, b.y)
	for y := y0; y <= y1; y++ {
		for x := x0; x <= x1; x++ {
			if fill || x == x0 || x == x1 || y == y0 || y == y1 {
				c.set(x, y, color)
			}
		}
	}
}

func newShapes(t *testing.T) *computer.Computer {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	return m
}

func pokeWord(m *computer.Computer, addr, v int) {
	m.CPU.Memory[addr] = byte(v)
	m.CPU.Memory[addr+1] = byte(v >> 8)
}

// callShape JSRs a shape entry and returns the cycles it took.
func callShape(t *testing.T, m *computer.Computer, addr uint16, color, y byte) int {
	t.Helper()
	m.CPU.A, m.CPU.Y = color, y
	sp, was := m.CPU.S, m.CPU.Cycles
	res := cpu.CallFromMemory(m.CPU, addr, cpu.RunOptions{Limit: 30000000})
	if res.Stop != "rts" || m.CPU.S != sp {
		t.Fatalf("$%04X did not return: stop=%q S=%02X", addr, res.Stop, m.CPU.S)
	}
	return int(m.CPU.Cycles - was)
}

func callOval(t *testing.T, m *computer.Computer, addr uint16, cx, cy, rx, ry int, color byte) int {
	t.Helper()
	pokeWord(m, 0x12, cx)
	m.CPU.Memory[0x18], m.CPU.Memory[0x19], m.CPU.Memory[0x1a] = byte(rx), 0xa5, byte(ry)
	return callShape(t, m, addr, color, byte(cy))
}

func callCorners(t *testing.T, m *computer.Computer, addr uint16, a, b point, color byte) int {
	t.Helper()
	pokeWord(m, 0x12, a.x)
	pokeWord(m, 0x14, b.x)
	m.CPU.Memory[0x16] = byte(b.y)
	return callShape(t, m, addr, color, byte(a.y))
}

func callPoly(t *testing.T, m *computer.Computer, addr uint16, pts []point, color byte) int {
	t.Helper()
	for i, p := range pts {
		pokeWord(m, polyAt+4*i, p.x)
		pokeWord(m, polyAt+4*i+2, p.y)
	}
	pokeWord(m, 0x16, polyAt)
	pokeWord(m, 0x18, workAt)
	return callShape(t, m, addr, color, byte(len(pts)))
}

// same compares hires page 1, and that nothing past it was written.
func same(t *testing.T, m *computer.Computer, want *canvas, what string, args ...any) {
	t.Helper()
	page := m.Banks[1][:]
	for i, b := range page {
		w := byte(0)
		if i < len(want) {
			w = want[i]
		}
		if b != w {
			t.Fatalf(what+": pixel (%d, %d) is %d, want %d", append(args, i%pageW, i/pageW, b, w)...)
		}
	}
}

func clearPage(m *computer.Computer) { clear(m.Banks[1][:]) }

func TestShapeEntriesAreJumps(t *testing.T) {
	m := newShapes(t)
	for _, a := range []int{kOval, kRect, kFRect, kPoly, kFPoly} {
		if m.CPU.Memory[a] != 0x4c {
			t.Errorf("$%04X holds %02X, want a JMP", a, m.CPU.Memory[a])
		}
	}
}

var ovalCases = [][4]int{
	{160, 100, 0, 0}, {160, 100, 1, 1}, {160, 100, 3, 3}, {160, 100, 20, 20}, {160, 100, 40, 40},
	{160, 100, 255, 255}, {160, 100, 255, 90}, {160, 100, 255, 1}, {160, 100, 1, 255},
	{160, 100, 0, 30}, {160, 100, 30, 0}, {160, 100, 90, 17}, {160, 100, 17, 90}, {160, 100, 2, 1},
	{0, 0, 5, 5}, {319, 199, 9, 6}, {-10, 50, 30, 20}, {-40, 50, 30, 20}, {330, 50, 30, 20},
	{400, 50, 30, 20}, {100, 210, 30, 20}, {100, 255, 30, 20}, {0, 100, 20, 20},
}

func testOval(t *testing.T, addr uint16, fill bool) {
	m := newShapes(t)
	rng := rand.New(rand.NewSource(1))
	cases := append([][4]int{}, ovalCases...)
	for range 60 {
		cases = append(cases, [4]int{rng.Intn(420) - 50, rng.Intn(256), rng.Intn(120), rng.Intn(120)})
	}
	for _, c := range cases {
		clearPage(m)
		var want canvas
		want.oval(c[0], c[1], c[2], c[3], 7, fill)
		callOval(t, m, addr, c[0], c[1], c[2], c[3], 7)
		same(t, m, &want, "oval %v", c)
	}
}

func TestFovalMatchesReference(t *testing.T) { testOval(t, kFOval, true) }
func TestOvalMatchesReference(t *testing.T)  { testOval(t, kOval, false) }

func TestFovalCycles(t *testing.T) {
	m := newShapes(t)
	for _, r := range []int{1, 3, 20, 40} {
		n := callOval(t, m, kFOval, 160, 100, r, r, 5)
		t.Logf("FOVAL radius %d: %d cycles; OVAL: %d", r, n, callOval(t, m, kOval, 160, 100, r, r, 5))
		if r == 40 && n > 60000 {
			t.Errorf("%d cycles, want at most 60000", n)
		}
	}
}

var rectCases = [][2]point{
	{{10, 20}, {30, 40}}, {{30, 40}, {10, 20}}, {{30, 20}, {10, 40}}, {{10, 40}, {30, 20}},
	{{5, 5}, {5, 5}}, {{5, 5}, {90, 5}}, {{5, 5}, {5, 90}}, {{5, 5}, {6, 6}},
	{{0, 0}, {319, 199}}, {{-5, 20}, {30, 40}}, {{300, 20}, {400, 40}}, {{100, 190}, {120, 255}},
	{{-5, 0}, {400, 255}}, {{-30, 20}, {-1, 40}}, {{320, 20}, {330, 40}}, {{10, 200}, {30, 255}},
	{{0, 0}, {255, 0}}, {{0, 0}, {256, 3}},
}

func testRect(t *testing.T, addr uint16, fill bool) {
	m := newShapes(t)
	for _, c := range rectCases {
		clearPage(m)
		var want canvas
		want.rect(c[0], c[1], 9, fill)
		n := callCorners(t, m, addr, c[0], c[1], 9)
		same(t, m, &want, "rectangle %v", c)
		if fill {
			t.Logf("FRECT %v: %d cycles", c, n)
		}
		if fill && n > 1500 {
			t.Errorf("%v took %d cycles, want at most 1500", c, n)
		}
	}
}

func TestFrectMatchesReference(t *testing.T) { testRect(t, kFRect, true) }
func TestRectMatchesReference(t *testing.T)  { testRect(t, kRect, false) }

func TestLineMatchesReference(t *testing.T) {
	m := newShapes(t)
	lines := [][2]point{
		{{100, 100}, {150, 100}}, {{100, 100}, {150, 130}}, {{100, 100}, {130, 150}}, {{100, 100}, {100, 150}},
		{{100, 100}, {50, 130}}, {{100, 100}, {50, 100}}, {{100, 100}, {60, 20}}, {{100, 100}, {140, 20}},
		{{0, 0}, {319, 199}}, {{319, 0}, {0, 199}}, {{7, 7}, {7, 7}}, {{0, 0}, {320, 5}}, {{0, 0}, {5, 200}},
	}
	rng := rand.New(rand.NewSource(2))
	for range 100 {
		lines = append(lines, [2]point{{rng.Intn(320), rng.Intn(200)}, {rng.Intn(320), rng.Intn(200)}})
	}
	for _, l := range lines {
		clearPage(m)
		var want canvas
		if l[1].x < 320 && l[1].y < 200 {
			want.line(l[0], l[1], 3)
		}
		callCorners(t, m, kLine, l[0], l[1], 3)
		same(t, m, &want, "line %v", l)
	}
	n := callCorners(t, m, kLine, point{0, 0}, point{199, 150}, 3)
	t.Logf("LINE, 200 pixels: %d cycles", n)
	if n > 80000 {
		t.Errorf("200 pixels took %d cycles, want at most 80000", n)
	}
}

var star = []point{{160, 20}, {207, 165}, {84, 75}, {236, 75}, {113, 165}}

var polyCases = [][]point{
	{}, {{5, 6}}, {{400, 6}}, {{10, 10}, {50, 30}},
	{{10, 10}, {50, 10}, {10, 50}},
	{{100, -50}, {150, 50}, {50, 50}},
	{{100, 250}, {150, 150}, {50, 150}},
	{{-40, 100}, {60, 50}, {60, 150}},
	{{380, 100}, {260, 50}, {260, 150}},
	{{10, 10}, {50, 10}, {50, 50}, {30, 20}, {10, 50}},
	{{10, 10}, {40, 10}, {40, 30}, {70, 30}, {70, 60}, {10, 60}},
	{{20, 20}, {60, 60}, {60, 20}, {20, 60}},
	{{-4096, -4096}, {4095, -4096}, {4095, 4095}, {-4096, 4095}},
	{{-4096, 100}, {4095, 90}, {4095, 4095}},
	{{-4096, -4096}, {4095, 4095}, {-4096, 4095}},
	{{10, -30}, {50, -10}, {90, -30}},
	{{10, 230}, {50, 210}, {90, 230}},
	{{10, 10}, {90, 10}, {40, 10}},
	star,
}

func testPoly(t *testing.T, addr uint16, ref func(*canvas, []point, byte), most int) {
	m := newShapes(t)
	cases := append([][]point{}, polyCases...)
	rng := rand.New(rand.NewSource(3))
	for i := range 120 {
		var pts []point
		for range 3 + rng.Intn(most-2) {
			if i%2 == 0 {
				pts = append(pts, point{rng.Intn(320), rng.Intn(200)})
			} else {
				pts = append(pts, point{rng.Intn(800) - 240, rng.Intn(600) - 200})
			}
		}
		cases = append(cases, pts)
	}
	for _, pts := range cases {
		clearPage(m)
		var want canvas
		if len(pts) > 0 {
			ref(&want, pts, 6)
		}
		n := callPoly(t, m, addr, pts, 6)
		same(t, m, &want, "polygon %v", pts)
		if m.CPU.C && addr == kFPoly {
			t.Errorf("%v: carry set", pts)
		}
		if len(pts) == 5 && pts[0] == star[0] {
			t.Logf("$%04X, star: %d cycles", addr, n)
		}
	}
}

func TestPolyMatchesReference(t *testing.T)  { testPoly(t, kPoly, (*canvas).poly, 20) }
func TestFpolyMatchesReference(t *testing.T) { testPoly(t, kFPoly, (*canvas).fpoly, 16) }

func TestFpolyRefusesSeventeenPoints(t *testing.T) {
	m := newShapes(t)
	pts := make([]point, 17)
	for i := range pts {
		pts[i] = point{i * 10, i * i % 100}
	}
	for i := range 17 * 16 {
		m.CPU.Memory[workAt+i] = 0x5a
	}
	callPoly(t, m, kFPoly, pts, 6)
	if !m.CPU.C {
		t.Error("carry clear")
	}
	same(t, m, new(canvas), "17 points")
	for i := range 17 * 16 {
		if m.CPU.Memory[workAt+i] != 0x5a {
			t.Fatalf("work area byte %d changed", i)
		}
	}
}

func TestShapesLeaveOtherStateAlone(t *testing.T) {
	shapes := map[string]func(*testing.T, *computer.Computer){
		"FOVAL": func(t *testing.T, m *computer.Computer) { callOval(t, m, kFOval, 100, 100, 30, 20, 4) },
		"OVAL":  func(t *testing.T, m *computer.Computer) { callOval(t, m, kOval, 100, 100, 30, 20, 4) },
		"RECT":  func(t *testing.T, m *computer.Computer) { callCorners(t, m, kRect, point{9, 9}, point{50, 50}, 4) },
		"FRECT": func(t *testing.T, m *computer.Computer) { callCorners(t, m, kFRect, point{9, 9}, point{50, 50}, 4) },
		"POLY":  func(t *testing.T, m *computer.Computer) { callPoly(t, m, kPoly, star, 4) },
		"FPOLY": func(t *testing.T, m *computer.Computer) { callPoly(t, m, kFPoly, star, 4) },
	}
	for name, draw := range shapes {
		for sel := range 4 {
			m := newShapes(t)
			for a := range 0x100 {
				m.CPU.Memory[a] = byte(a) ^ 0x5a
			}
			cpu.Store(m.CPU, 0x0870, byte(sel))
			banks := m.Banks
			zp := [256]byte(m.CPU.Memory[:256])
			draw(t, m)
			for a := range 0x100 {
				if a <= 9 || a >= 0x12 && a <= 0x23 || a == 0x2f {
					continue
				}
				if m.CPU.Memory[a] != zp[a] {
					t.Errorf("%s, BANKSEL %d: $%02X changed", name, sel, a)
				}
			}
			for i := range banks {
				if changed := m.Banks[i] != banks[i]; changed != (sel >= 2 && i == sel-1) {
					t.Errorf("%s, BANKSEL %d: bank %d changed is %v", name, sel, i+1, changed)
				}
			}
			for _, a := range []uint16{0x0813, 0x0814, 0x081c} {
				if v := cpu.Load(m.CPU, a); v&0x80 != 0 {
					t.Errorf("%s: soft switch $%04X is on", name, a)
				}
			}
			if v := cpu.Load(m.CPU, 0x0870); v != byte(sel) {
				t.Errorf("%s: BANKSEL is %d, want %d", name, v, sel)
			}
		}
	}
}

func TestShapesExample(t *testing.T) {
	m := newShapes(t)
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "shapes.asm")); err != nil {
		t.Fatal(err)
	}
	res := computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	if res.Stop != "pause" || m.CPU.PC != computer.KeyWait {
		t.Fatalf("stop %q pc $%04X", res.Stop, m.CPU.PC)
	}
	if m.CPU.Memory[0x28] != 1 {
		t.Error("not in bitmap mode at the wait")
	}
	var want canvas
	for i, fill := range []bool{true, false} {
		y := 100 * i
		want.oval(35, 50+y, 28, 28, 1, fill)
		want.oval(105, 50+y, 32, 18, 2, fill)
		want.oval(319, 50+y, 26, 26, 11, fill)
		want.rect(point{145, 25 + y}, point{195, 75 + y}, 3, fill)
		want.rect(point{205, 10 + y}, point{230, 90 + y}, 8, fill)
		pts := []point{{265, 25 + y}, {280, 70 + y}, {241, 42 + y}, {289, 42 + y}, {250, 70 + y}}
		if fill {
			want.fpoly(pts, 7)
		} else {
			want.poly(pts, 7)
		}
	}
	same(t, m, &want, "shapes.asm")
	m.CPU.Memory[0x27] = 0xa0
	cpu.RunFromMemory(m.CPU, computer.KeyWait, cpu.RunOptions{Limit: 1000})
	if m.CPU.Memory[0x28] != 0 {
		t.Error("text mode is not back after a key")
	}
}
