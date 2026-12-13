package rom_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/rom"
)

func TestEmbedsFirmware(t *testing.T) {
	kernal, err := rom.Kernal()
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(kernal, "CHROUT") && !strings.Contains(kernal, "$FFD2") && !strings.Contains(strings.ToUpper(kernal), "FFD2") {
		if len(kernal) < 100 {
			t.Fatalf("kernal too small %d", len(kernal))
		}
	}
	monitor, err := rom.Monitor()
	if err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(monitor, "$F000") && !strings.Contains(monitor, "F000") {
		if len(monitor) < 100 {
			t.Fatalf("monitor too small %d", len(monitor))
		}
	}
}

func TestEditorFitsBelowMonitor(t *testing.T) {
	source, err := rom.Editor()
	if err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	origin, err := assemble.Assemble(c, source)
	if err != nil {
		t.Fatal(err)
	}
	if origin != 0xe400 {
		t.Fatalf("origin $%04X", origin)
	}
	for addr := 0xf000; addr <= 0xffff; addr++ {
		if c.Memory[addr] != 0 {
			t.Fatalf("editor image reaches $%04X", addr)
		}
	}
}

// usedBytes assembles source over two different fills and reports the
// addresses it writes, so segments that overlap or overflow show up.
func usedBytes(t *testing.T, source string) []bool {
	t.Helper()
	a, b := cpu.New(), cpu.New()
	for i := range a.Memory {
		a.Memory[i] = 0xaa
		b.Memory[i] = 0x55
	}
	if _, err := assemble.Assemble(a, source); err != nil {
		t.Fatal(err)
	}
	if _, err := assemble.Assemble(b, source); err != nil {
		t.Fatal(err)
	}
	used := make([]bool, len(a.Memory))
	for i := range a.Memory {
		used[i] = a.Memory[i] == b.Memory[i]
	}
	return used
}

func TestFirmwareImagesDoNotOverlap(t *testing.T) {
	kernal, err := rom.Kernal()
	if err != nil {
		t.Fatal(err)
	}
	monitor, err := rom.Monitor()
	if err != nil {
		t.Fatal(err)
	}
	editor, err := rom.Editor()
	if err != nil {
		t.Fatal(err)
	}
	k, m, e := usedBytes(t, kernal), usedBytes(t, monitor), usedBytes(t, editor)
	for addr := range m {
		if m[addr] && (k[addr] || e[addr]) {
			t.Fatalf("monitor overlaps another image at $%04X", addr)
		}
		if m[addr] && addr > 0xf7f0 {
			t.Fatalf("monitor runs past YIELD at $%04X", addr)
		}
		if e[addr] && k[addr] {
			t.Fatalf("editor overlaps kernal at $%04X", addr)
		}
	}
	source, err := rom.MonExt()
	if err != nil {
		t.Fatal(err)
	}
	x := usedBytes(t, source)
	if !x[0xd100] {
		t.Fatal("monitor extension does not start at $D100")
	}
	for addr := 0xd000; addr <= 0xd0ff; addr++ {
		if k[addr] || m[addr] || e[addr] || x[addr] {
			t.Fatalf("firmware image in the I/O page at $%04X", addr)
		}
	}
	for addr := range x {
		if !x[addr] {
			continue
		}
		if addr < 0xd100 || addr >= 0xe400 {
			t.Fatalf("monitor extension outside $D100-$E3FF at $%04X", addr)
		}
		if k[addr] || m[addr] || e[addr] {
			t.Fatalf("monitor extension overlaps another image at $%04X", addr)
		}
	}
}
