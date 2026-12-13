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
