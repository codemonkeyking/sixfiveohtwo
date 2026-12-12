package load_test

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
)

func TestRunImmediateRTS(t *testing.T) {
	c := cpu.New()
	result, err := load.Run(c, "* = $0C00\nLDA #$42\nRTS\n", 0)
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
	_, err := load.Run(c, "* = $0C00\nZZZ\n", 0)
	if err == nil {
		t.Fatal("expected assemble error")
	}
}

func TestFileRoundTrip(t *testing.T) {
	dir := t.TempDir()
	path := filepath.Join(dir, "prog.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nLDY #$11\nRTS\n"), 0o644); err != nil {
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
	body := "* = $0C00\n.include \"" + inc + "\"\nJSR KCLS\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0c00] != 0x20 || c.Memory[0x0c01] != 0xe7 || c.Memory[0x0c02] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0x0c00], c.Memory[0x0c01], c.Memory[0x0c02])
	}
}

func TestKernalIncludeWRAP(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $0C00\n.include \"" + inc + "\"\nJSR KWRAP\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0c00] != 0x20 || c.Memory[0x0c01] != 0xcf || c.Memory[0x0c02] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0x0c00], c.Memory[0x0c01], c.Memory[0x0c02])
	}
}

func TestKernalIncludeGRAPH(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $0C00\n.include \"" + inc + "\"\nJSR KGRAPH\nLDA BITX\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0c00] != 0x20 || c.Memory[0x0c01] != 0xc3 || c.Memory[0x0c02] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0x0c00], c.Memory[0x0c01], c.Memory[0x0c02])
	}
	if c.Memory[0x0c03] != 0xa5 || c.Memory[0x0c04] != 0x12 {
		t.Fatalf("BITX %02X %02X", c.Memory[0x0c03], c.Memory[0x0c04])
	}
}

func TestKernalIncludeUDIV(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $0C00\n.include \"" + inc + "\"\nJSR KUDIV\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0c00] != 0x20 || c.Memory[0x0c01] != 0xb6 || c.Memory[0x0c02] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0x0c00], c.Memory[0x0c01], c.Memory[0x0c02])
	}
}

func TestKernalIncludeFOVAL(t *testing.T) {
	dir := t.TempDir()
	src := filepath.Join(dir, "prog.asm")
	inc, err := filepath.Abs(filepath.Join("..", "..", "include", "kernal.asm"))
	if err != nil {
		t.Fatal(err)
	}
	body := "* = $0C00\n.include \"" + inc + "\"\nJSR KFOVAL\n"
	if err := os.WriteFile(src, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := load.File(c, src); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x0c00] != 0x20 || c.Memory[0x0c01] != 0x00 || c.Memory[0x0c02] != 0xff {
		t.Fatalf("%02X %02X %02X", c.Memory[0x0c00], c.Memory[0x0c01], c.Memory[0x0c02])
	}
}

func TestExamplesAssemble(t *testing.T) {
	names := []string{"hello.asm", "lorem.asm", "scroll.asm", "rscroll.asm", "wheel.asm", "ttt.asm", "life.asm", "dots.asm", "mandel.asm", "orbits.asm"}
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
