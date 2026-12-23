package load_test

import (
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
)

func TestRunImmediateRTS(t *testing.T) {
	c := cpu.New()
	result, err := load.Run(c, "* = $A000\nLDA #$42\nRTS\n", 0)
	if err != nil {
		t.Fatal(err)
	}
	if result.Stop != "rts" {
		t.Fatalf("stop %q", result.Stop)
	}
	if c.A != 0x42 {
		t.Fatalf("A %02X", c.A)
	}
}

func TestRunExplicitOrigin(t *testing.T) {
	c := cpu.New()
	result, err := load.Run(c, "* = $2000\nLDX #$03\nRTS\n", 0x2000)
	if err != nil {
		t.Fatal(err)
	}
	if result.Stop != "rts" {
		t.Fatalf("stop %q", result.Stop)
	}
	if c.X != 0x03 {
		t.Fatalf("X %02X", c.X)
	}
}

func TestRunAssembleError(t *testing.T) {
	c := cpu.New()
	_, err := load.Run(c, "* = $A000\nZZZ\n", 0)
	if err == nil {
		t.Fatal("expected assemble error")
	}
}

func TestFileRoundTrip(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "prog.asm")
	if err := os.WriteFile(path, []byte("* = $0A00\nLDY #$11\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	origin, err := load.File(c, path)
	if err != nil {
		t.Fatal(err)
	}
	if origin != load.Program {
		t.Fatalf("origin %04X", origin)
	}
	result := cpu.CallFromMemory(c, load.Program, cpu.RunOptions{})
	if result.Stop != "rts" || c.Y != 0x11 {
		t.Fatalf("stop %q Y %02X", result.Stop, c.Y)
	}
}

func TestLifeExampleAssembles(t *testing.T) {
	c := cpu.New()
	path := filepath.Join("..", "..", "examples", "life.asm")
	if _, err := load.File(c, path); err != nil {
		t.Fatal(err)
	}
}

func TestKernalIncludeCLS(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $A000\n.include \"" + inc + "\"\nJSR KCLS\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xa000] != 0x20 || c.Memory[0xa001] != 0xe7 || c.Memory[0xa002] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0xa000], c.Memory[0xa001], c.Memory[0xa002])
	}
}

func TestKernalIncludeWRAP(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $A000\n.include \"" + inc + "\"\nJSR KWRAP\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xa000] != 0x20 || c.Memory[0xa001] != 0xcf || c.Memory[0xa002] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0xa000], c.Memory[0xa001], c.Memory[0xa002])
	}
}

func TestKernalIncludeGRAPH(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $A000\n.include \"" + inc + "\"\nJSR KGRAPH\nLDA BITX\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xa000] != 0x20 || c.Memory[0xa001] != 0xc3 || c.Memory[0xa002] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0xa000], c.Memory[0xa001], c.Memory[0xa002])
	}
	if c.Memory[0xa003] != 0xa5 || c.Memory[0xa004] != 0x12 {
		t.Fatalf("BITX %02X %02X", c.Memory[0xa003], c.Memory[0xa004])
	}
}

func TestKernalIncludeUDIV(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $A000\n.include \"" + inc + "\"\nJSR KUDIV\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xa000] != 0x20 || c.Memory[0xa001] != 0xb6 || c.Memory[0xa002] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0xa000], c.Memory[0xa001], c.Memory[0xa002])
	}
}

func TestKernalIncludeFOVAL(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $A000\n.include \"" + inc + "\"\nJSR KFOVAL\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xa000] != 0x20 || c.Memory[0xa001] != 0x00 || c.Memory[0xa002] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0xa000], c.Memory[0xa001], c.Memory[0xa002])
	}
}

func TestExamplesAssemble(t *testing.T) {
	names := []string{"hello-world.asm", "lorem.asm", "scroll.asm", "rscroll.asm", "wheel.asm", "ttt.asm", "life.asm", "dots.asm", "mandel.asm", "orbits.asm", "shapes.asm", "spin.asm", "sprites.asm"}
	for _, name := range names {
		c := cpu.New()
		path := filepath.Join("..", "..", "examples", name)
		if _, err := load.File(c, path); err != nil {
			t.Fatalf("%s: %v", name, err)
		}
	}
}

func TestFileMissing(t *testing.T) {
	c := cpu.New()
	if _, err := load.File(c, filepath.Join(t.TempDir(), "missing.asm")); err == nil {
		t.Fatal("expected read error")
	}
}

func TestSourceDefaultOrigin(t *testing.T) {
	c := cpu.New()
	origin, err := load.Source(c, "LDA #$01\n")
	if err != nil {
		t.Fatal(err)
	}
	if origin != load.Program {
		t.Fatalf("origin %04X", origin)
	}
}

// TestWheelSpectrum checks that wheel.asm walks hue from violet down to red,
// like visible light from short to long wavelengths.
func TestWheelSpectrum(t *testing.T) {
	dir := t.TempDir()
	src, err := os.ReadFile(filepath.Join("..", "..", "examples", "wheel.asm"))
	if err != nil {
		t.Fatal(err)
	}
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	text := strings.Replace(string(src), "../include/kernal.asm", inc, 1)
	text += "\n* = $2000\n.byte <wheel, >wheel\n"
	path := filepath.Join(dir, "wheel.asm")
	if err := os.WriteFile(path, []byte(text), 0o600); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, path); err != nil {
		t.Fatal(err)
	}
	const frames = 32
	base := int(c.Memory[0x2000]) | int(c.Memory[0x2001])<<8
	prev := 361.0
	for i := 0; i < frames; i++ {
		at := base + i*4
		r, g, b, a := c.Memory[at], c.Memory[at+1], c.Memory[at+2], c.Memory[at+3]
		if a != 0xff {
			t.Fatalf("row %d alpha %d", i, a)
		}
		h := hue(r, g, b)
		if h > prev {
			t.Fatalf("row %d hue %.1f rises after %.1f", i, h, prev)
		}
		prev = h
		if i == 0 && (h < 260 || b == 0) {
			t.Fatalf("first row %d,%d,%d is not violet", r, g, b)
		}
		if i == frames-1 && (g != 0 || b != 0 || r == 0) {
			t.Fatalf("last row %d,%d,%d is not red", r, g, b)
		}
	}
}

// hue returns the HSV hue of r,g,b in degrees, with pure red at 0.
func hue(r, g, b byte) float64 {
	rf, gf, bf := float64(r), float64(g), float64(b)
	hi := max(rf, gf, bf)
	d := hi - min(rf, gf, bf)
	switch {
	case d == 0:
		return 0
	case hi == rf && bf > gf:
		return 360 - 60*(bf-gf)/d
	case hi == rf:
		return 60 * (gf - bf) / d
	case hi == gf:
		return 120 + 60*(bf-rf)/d
	default:
		return 240 + 60*(rf-gf)/d
	}
}

func TestKernalIncludeNamesBanks(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := ".include \"" + inc + "\"\n* = $0A00\nSTA BANKSEL\nSTA MMCMD\nLDA #<TXCOLOR\nLDA #>TXPAL\nLDA #MMMOVE\nSTA MMDBANK\nLDA #MMCOPY\nJSR KBCOPY\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	want := []byte{0x8d, 0x70, 0x08, 0x8d, 0x87, 0x08, 0xa9, 0x80, 0xa9, 0x13, 0xa9, 0x03, 0x8d, 0x8b, 0x08, 0xa9, 0x04, 0x20, 0xf0, 0xff}
	if got := c.Memory[0x0A00 : 0x0A00+len(want)]; string(got) != string(want) {
		t.Fatalf("% X", got)
	}
}

func TestExamplesLoadAt0800(t *testing.T) {
	paths, err := filepath.Glob(filepath.Join("..", "..", "examples", "*.asm"))
	if err != nil {
		t.Fatal(err)
	}
	bins, _ := filepath.Glob(filepath.Join("..", "..", "examples", "bin", "*.asm"))
	paths = append(paths, bins...)
	if len(paths) < 10 {
		t.Fatalf("examples %v", paths)
	}
	for _, p := range paths {
		origin, err := load.File(cpu.New(), p)
		if err != nil {
			t.Fatal(err)
		}
		if filepath.Base(p) == "sh.asm" { // the resident shell loads at $BB00 (ADR 0110)
			if origin != 0xBB00 {
				t.Fatalf("%s origin %04X", p, origin)
			}
			continue
		}
		if origin != load.Program || load.Program != 0x0A00 {
			t.Fatalf("%s origin %04X", p, origin)
		}
	}
}

func TestKernalIncludeWAIT(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $0A00\n.include \"" + inc + "\"\nJSR KWAIT\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0A00] != 0x20 || c.Memory[0x0A01] != 0xa8 || c.Memory[0x0A02] != 0xfc {
		t.Fatalf("%02X %02X %02X", c.Memory[0x0A00], c.Memory[0x0A01], c.Memory[0x0A02])
	}
}

func TestKernalIncludeNamesShapes(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $0A00\n.include \"" + inc + "\"\nJSR KOVAL\nJSR KRECT\nJSR KFRECT\nJSR KPOLY\nJSR KFPOLY\nLDA POLYPTR\nLDA POLYPTRH\nLDA POLYWRK\nLDA POLYWRKH\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	want := []byte{0x20, 0xf1, 0xe3, 0x20, 0xf4, 0xe3, 0x20, 0xf7, 0xe3, 0x20, 0xfa, 0xe3, 0x20, 0xfd, 0xe3, 0xa5, 0x16, 0xa5, 0x17, 0xa5, 0x18, 0xa5, 0x19}
	if got := c.Memory[0x0A00 : 0x0A00+len(want)]; string(got) != string(want) {
		t.Fatalf("% X", got)
	}
}
