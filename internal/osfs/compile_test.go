package osfs_test

import (
	"errors"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// fakeCompiler returns image for any path and records what it was asked.
func fakeCompiler(image []byte, err error, asked *string) func(string) ([]byte, error) {
	return func(p string) ([]byte, error) {
		*asked = p
		return image, err
	}
}

func TestExecCompilesBinC(t *testing.T) {
	f, dir := mount(t, map[string]string{"bin/hi.c": "int main(void){return 0;}"})
	var asked string
	f.Compile = fakeCompiler([]byte{0x00, 0x08, 0xEA, 0x60}, nil, &asked)
	c := cpu.New()
	entry, e, msg := f.Exec(c, "hi")
	if e != osfs.OK || msg != "" || entry != 0x0800 {
		t.Fatalf("entry=%04X e=%v msg=%q", entry, e, msg)
	}
	if want := filepath.Join(dir, "bin", "hi.c"); asked != want {
		t.Fatalf("compiled %q want %q", asked, want)
	}
	if c.Memory[0x0800] != 0xEA || c.Memory[0x0801] != 0x60 {
		t.Fatalf("memory % X", c.Memory[0x0800:0x0802])
	}
}

func TestExecPrefersAsmOverC(t *testing.T) {
	f, _ := mount(t, map[string]string{
		"bin/hi.asm": "* = $0900\n  RTS\n",
		"bin/hi.c":   "int main(void){return 0;}",
	})
	var asked string
	f.Compile = fakeCompiler([]byte{0x00, 0x08, 0x60}, nil, &asked)
	entry, e, _ := f.Exec(cpu.New(), "hi")
	if e != osfs.OK || entry != 0x0900 || asked != "" {
		t.Fatalf("entry=%04X e=%v compiled=%q", entry, e, asked)
	}
}

func TestLoadCPathCompileError(t *testing.T) {
	f, _ := mount(t, map[string]string{"bad.c": "int main( {"})
	var asked string
	f.Compile = fakeCompiler(nil, errors.New("bad.c(1): Error: syntax"), &asked)
	c := cpu.New()
	before := c.Memory
	_, e, msg := f.Load(c, "./bad.c")
	if e != osfs.ENOEXEC || msg != "bad.c(1): Error: syntax" {
		t.Fatalf("e=%v msg=%q", e, msg)
	}
	if c.Memory != before {
		t.Fatal("memory changed")
	}
}

func TestLoadCPathFirmwareRefused(t *testing.T) {
	f, _ := mount(t, map[string]string{"rom.c": ""})
	var asked string
	f.Compile = fakeCompiler([]byte{0x00, 0xF0, 0xEA}, nil, &asked)
	c := cpu.New()
	before := c.Memory
	_, e, msg := f.Load(c, "rom.c")
	if e != osfs.ENOEXEC || msg != "writes firmware at $F000" || c.Memory != before {
		t.Fatalf("e=%v msg=%q", e, msg)
	}
}

func TestLoadCPathWithoutCompiler(t *testing.T) {
	f, _ := mount(t, map[string]string{"hi.c": ""})
	_, e, msg := f.Load(cpu.New(), "hi.c")
	if e != osfs.ENOEXEC || msg != "no C compiler" {
		t.Fatalf("e=%v msg=%q", e, msg)
	}
}
