package cc_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cc"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// toolchain is the cc65 build `make cc65 clib` leaves in tools/cc65.
func toolchain(t *testing.T) cc.Toolchain {
	t.Helper()
	dir, err := filepath.Abs(filepath.Join("..", "..", "tools", "cc65"))
	if err != nil {
		t.Fatal(err)
	}
	tc := cc.Toolchain{Dir: dir}
	if err := tc.Check(); err != nil {
		t.Fatalf("%v (run make cc65 clib)", err)
	}
	return tc
}

func source(t *testing.T, name, body string) string {
	t.Helper()
	p := filepath.Join(t.TempDir(), name)
	if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	return p
}

func TestCompileHelloStartsWithLoadAddress(t *testing.T) {
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "hello.c"))
	if err != nil {
		t.Fatal(err)
	}
	image, err := toolchain(t).Compile(src)
	if err != nil {
		t.Fatal(err)
	}
	if len(image) < 3 || image[0] != 0x00 || image[1] != 0x0a {
		t.Fatalf("image starts % X", image[:min(4, len(image))])
	}
}

func TestCompileLeavesNoFilesBesideSource(t *testing.T) {
	src := source(t, "quiet.c", "int main(void) { return 0; }\n")
	if _, err := toolchain(t).Compile(src); err != nil {
		t.Fatal(err)
	}
	entries, err := os.ReadDir(filepath.Dir(src))
	if err != nil {
		t.Fatal(err)
	}
	if len(entries) != 1 {
		t.Fatalf("%d files beside the source", len(entries))
	}
}

func TestCompileResolvesLocalIncludes(t *testing.T) {
	src := source(t, "main.c", "#include \"val.h\"\nint main(void) { return VAL; }\n")
	if err := os.WriteFile(filepath.Join(filepath.Dir(src), "val.h"), []byte("#define VAL 7\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if _, err := toolchain(t).Compile(src); err != nil {
		t.Fatal(err)
	}
}

func TestCompileSyntaxError(t *testing.T) {
	src := source(t, "bad.c", "int main( {\n")
	_, err := toolchain(t).Compile(src)
	if err == nil || !strings.HasPrefix(err.Error(), "bad.c(1): Error:") {
		t.Fatalf("err = %v", err)
	}
}

func TestCompileTooLarge(t *testing.T) {
	src := source(t, "big.c", "static char big[0xC000];\nint main(void) { return big[0]; }\n")
	_, err := toolchain(t).Compile(src)
	if err == nil || !strings.Contains(err.Error(), "MAIN") {
		t.Fatalf("err = %v", err)
	}
}

func TestCompileMissingToolchain(t *testing.T) {
	_, err := cc.Toolchain{Dir: "/nowhere"}.Compile("x.c")
	if !errors.Is(err, cc.ErrNotFound) || err.Error() != "cc65 not found: /nowhere" {
		t.Fatalf("err = %v", err)
	}
}

func TestCompileMissingSource(t *testing.T) {
	_, err := toolchain(t).Compile(filepath.Join(t.TempDir(), "none.c"))
	if err == nil {
		t.Fatal("no error")
	}
}

func TestKWaitSpendsCyclesAndKeepsLocals(t *testing.T) {
	t.Parallel()
	bothBuilds(t, kWaitSpendsCyclesAndKeepsLocals, "testdata", "wait.c")
}

func kWaitSpendsCyclesAndKeepsLocals(t *testing.T, image []byte) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	copy(c.Memory[0x0A00:], image[2:])
	c.PC = 0x0700
	c.Cycles = 0
	cpu.CallFromMemory(c, 0x0A00, cpu.RunOptions{Limit: 20000000})
	if c.Cycles < 34100 {
		t.Fatalf("ran %d cycles, want at least 34100", c.Cycles)
	}
	if c.Memory[0x0300] != 9 {
		t.Fatalf("local %d", c.Memory[0x0300])
	}
}

func TestCompileSnakeFits(t *testing.T) {
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", "snake.c"))
	if err != nil {
		t.Fatal(err)
	}
	image, err := toolchain(t).Compile(src)
	if err != nil {
		t.Fatal(err)
	}
	if len(image) < 3 || image[0] != 0x00 || image[1] != 0x0a {
		t.Fatalf("image starts % X", image[:min(4, len(image))])
	}
	t.Logf("snake image %d bytes", len(image))
}

func TestCompileClockFits(t *testing.T) {
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", "clock.c"))
	if err != nil {
		t.Fatal(err)
	}
	image, err := toolchain(t).Compile(src)
	if err != nil {
		t.Fatal(err)
	}
	if len(image) < 3 || image[0] != 0x00 || image[1] != 0x0a {
		t.Fatalf("image starts % X", image[:min(4, len(image))])
	}
	t.Logf("clock image %d bytes", len(image))
}

func TestKHcharDrawsAndRTCReads(t *testing.T) {
	t.Parallel()
	bothBuilds(t, kHcharDrawsAndRTCReads, "testdata", "hchar.c")
}

func kHcharDrawsAndRTCReads(t *testing.T, image []byte) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.SetNow(func() time.Time { return time.Date(2026, 12, 14, 9, 5, 7, 0, time.UTC) })
	c := m.CPU
	copy(c.Memory[0x0A00:], image[2:])
	c.PC = 0x0700
	cpu.CallFromMemory(c, 0x0A00, cpu.RunOptions{Limit: 20000000})
	if c.Memory[0x0300] != 9 {
		t.Fatalf("hour %d", c.Memory[0x0300])
	}
	bank := m.Bank(computer.Hires1)
	ink := 0
	for y := 8; y < 16; y++ {
		for x := 8; x < 16; x++ {
			if bank[y*320+x] == 7 {
				ink++
			}
		}
	}
	if ink == 0 {
		t.Fatal("no ink in the glyph cell")
	}
}

func TestSoundNamesBuild(t *testing.T) {
	t.Parallel()
	bothBuilds(t, soundNamesBuild, "testdata", "sound.c")
}

func soundNamesBuild(t *testing.T, image []byte) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	copy(m.CPU.Memory[0x0A00:], image[2:])
	m.CPU.PC = 0x0700
	cpu.CallFromMemory(m.CPU, 0x0A00, cpu.RunOptions{Limit: 20000000})
	for a, want := range map[uint16]byte{
		computer.SNDPer: 0x15, computer.SNDPerH: 9, computer.SNDCtl: 0x41,
		computer.SNDDuty2: 0x40, computer.SNDPer2: 0x35, computer.SNDPer2H: 7,
		computer.SNDAd2: 0x29, computer.SNDSr2: 0xa8, computer.SNDCtl2: 0x21,
		computer.SNDPer3: 0x46, computer.SNDPer3H: 0x0f, computer.SNDCtl3: 0x15,
		computer.SNDCut: 0xe8, computer.SNDCutH: 3, computer.SNDRes: 8,
		computer.SNDFlt: 0x11, computer.SNDVol: 12, computer.SNDRoom: 0xc6,
		computer.SMPVol: 4, computer.SMPPer: 0xc8, computer.SMPPerH: 0x5c,
		computer.SMPPtr: 0x56, computer.SMPPtr + 1: 0x34, computer.SMPLen: 2, computer.SMPLen + 1: 1,
		computer.SMPSize: 4, computer.SMPSize + 3: 1, computer.SMPCtl: 3, computer.SMPHand: 38, computer.SMPCmd: 0,
	} {
		if got := cpu.Load(m.CPU, a); got != want {
			t.Errorf("$%04X reads %02X, want %02X", a, got, want)
		}
	}
}

func TestBlockBindings(t *testing.T) {
	t.Parallel()
	bothBuilds(t, blockBindings, "testdata", "blocks.c")
}

func blockBindings(t *testing.T, image []byte) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	var marks []uint64
	c.OnStore = func(addr uint16, _ byte) {
		if addr == 0x0300 {
			marks = append(marks, uint64(c.Cycles))
		}
	}
	copy(c.Memory[0x0A00:], image[2:])
	c.PC = 0x0700
	cpu.CallFromMemory(c, 0x0A00, cpu.RunOptions{Limit: 20000000})
	if c.Memory[0x0301] != 1 {
		t.Fatalf("stopped early at $%04X with A=%02X", c.PC, c.A)
	}
	if len(marks) != 2 {
		t.Fatalf("%d marks", len(marks))
	}
	took := marks[1] - marks[0]
	t.Logf("write of 74 characters: %d cycles", took)
	if took > 3000 {
		t.Errorf("write took %d cycles, want at most 3000", took)
	}
	page := m.Text()[0x0400:]
	for row, want := range []string{"the quick brown", "ab", "cd12", "end"} {
		if got := string(page[row*80 : row*80+len(want)]); got != want {
			t.Errorf("row %d is %q, want %q", row, got, want)
		}
	}
	for y := range 16 {
		for x := range 16 {
			want := byte(3)
			if x == y {
				want = 5
			}
			if a, b := m.Banks[1][(y+10)*320+x+20], m.Banks[2][y*320+x]; a != want || b != want {
				t.Fatalf("column %d row %d: %d and %d, want %d", x, y, a, b, want)
			}
		}
	}
}

func TestShapeBindings(t *testing.T) {
	t.Parallel()
	bothBuilds(t, shapeBindings, "testdata", "shapes.c")
}

func shapeBindings(t *testing.T, image []byte) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	copy(c.Memory[0x0A00:], image[2:])
	c.PC = 0x0700
	cpu.CallFromMemory(c, 0x0A00, cpu.RunOptions{Limit: 20000000})
	if c.Memory[0x0301] != 1 {
		t.Fatalf("stopped early at $%04X with A=%02X", c.PC, c.A)
	}
	for _, p := range []struct {
		x, y int
		want byte
	}{
		{100, 100, 0}, {120, 100, 5}, {80, 100, 5}, // k_circle
		{40, 40, 6}, {50, 40, 6}, {50, 50, 0}, // k_disc
		{200, 40, 0}, {230, 40, 7}, {200, 50, 7}, // k_oval
		{0, 150, 8}, {10, 160, 8}, {5, 155, 0}, // k_rect, clipped on the left
		{25, 155, 9}, {30, 160, 9}, {31, 160, 0}, // k_frect
		{200, 110, 10}, {200, 120, 0}, // k_poly
		{260, 120, 11}, {260, 105, 0}, // k_fpoly
	} {
		if got := m.Banks[1][p.y*320+p.x]; got != p.want {
			t.Errorf("pixel (%d, %d) is %d, want %d", p.x, p.y, got, p.want)
		}
	}
	if got := m.Banks[1][0]; got != 0 {
		t.Errorf("17 points drew color %d", got)
	}
}

func TestSpriteBindings(t *testing.T) {
	t.Parallel()
	bothBuilds(t, spriteBindings, "testdata", "sprites.c")
}

func spriteBindings(t *testing.T, image []byte) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	copy(c.Memory[0x0A00:], image[2:])
	c.PC = 0x0700
	cpu.CallFromMemory(c, 0x0A00, cpu.RunOptions{Limit: 20000000})
	if c.Memory[0x0301] != 1 {
		t.Fatalf("stopped early at $%04X with A=%02X", c.PC, c.A)
	}
	for _, p := range []struct {
		x, y int
		want byte
	}{
		{99, 50, 0}, {100, 50, 0x29}, {115, 65, 0x29}, {116, 65, 0}, {100, 66, 0},
		{100, 0, 9}, {100, 11, 9}, {100, 12, 0}, // from the top
		{0, 100, 9}, {11, 115, 9}, {12, 100, 0}, // from the left
		{200, 0, 0}, {200, 44, 0}, {200, 56, 0}, {200, 199, 0}, // off the page
		{160, 150, 0x19}, {175, 165, 0x16}, {170, 162, 0}, // plotted and flipped
		{0, 199, 0x36}, {1, 199, 0x39}, {2, 199, 0}, // MMRECTP
		{240, 50, 0}, {247, 47, 0x29}, {248, 47, 0x29}, {246, 47, 0}, // turned by 32
		{250, 0, 0x49}, {250, 1, 0}, // the bottom of a picture from the top
	} {
		if got := m.Banks[1][p.y*320+p.x]; got != p.want {
			t.Errorf("pixel (%d, %d) is %d, want %d", p.x, p.y, got, p.want)
		}
	}
}

func TestCallBindings(t *testing.T) {
	t.Parallel()
	bothBuilds(t, callBindings, "testdata", "calls.c")
}

func callBindings(t *testing.T, image []byte) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	copy(c.Memory[0x0A00:], image[2:])
	c.PC = 0x0700
	cpu.CallFromMemory(c, 0x0A00, cpu.RunOptions{Limit: 20000000})
	if c.Memory[0x0301] != 1 {
		t.Fatalf("stopped early at $%04X with A=%02X", c.PC, c.A)
	}
	result := func(i int) uint16 {
		return uint16(c.Memory[0x0310+2*i]) | uint16(c.Memory[0x0311+2*i])<<8
	}
	for i, want := range map[int]uint16{
		0: 0x21, 1: 4, 2: 1 + 2*16 + 3*256 + 1,
		5: 1, 6: 0,
		7: 0xFFFE, 8: 1, 9: 0xFFFE, 10: 300, 11: 1, 12: 14, 13: 0xFFFF, 14: 77,
		15: 0xFF9C, 16: 1, 17: 255, // SDIV gives the remainder without its sign
		18: 0, 19: 9*256 + 2, 20: 0xFF, 21: 0xFF, 22: 0xFF, 23: 0xFF,
	} {
		if got := result(i); got != want {
			t.Errorf("result %d is %d, want %d", i, got, want)
		}
	}
	if result(3) == result(4) {
		t.Errorf("k_rnd gave %d twice", result(3))
	}
	// The page went up, down and up again, a row in all.
	page := m.Text()[0x0400:]
	for _, p := range []struct {
		x, y int
		want string
	}{{5, 2, "P"}, {0, 22, "Z"}, {70, 9, "one two"}, {70, 10, "three"}} {
		if got := string(page[p.y*80+p.x : p.y*80+p.x+len(p.want)]); got != p.want {
			t.Errorf("column %d row %d is %q, want %q", p.x, p.y, got, p.want)
		}
	}
	for _, p := range []struct {
		x, y int
		want byte
	}{
		{319, 199, 5}, {256, 0, 6}, {300, 2, 9}, {307, 2, 2}, {308, 2, 0},
		{10, 10, 4}, {300, 10, 4}, {301, 10, 0}, {270, 100, 3}, {282, 100, 3}, {283, 100, 0}, {270, 107, 0},
	} {
		if a, b := m.Banks[1][p.y*320+p.x], m.Banks[2][p.y*320+p.x]; a != p.want || b != p.want {
			t.Errorf("pixel (%d, %d) is %d, and %d on page 2, want %d", p.x, p.y, a, b, p.want)
		}
	}
}
