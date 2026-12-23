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

func TestShellFitsBelowMonitor(t *testing.T) {
	source, err := rom.Shell()
	if err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	origin, err := assemble.Assemble(c, source)
	if err != nil {
		t.Fatal(err)
	}
	if origin != 0xd900 {
		t.Fatalf("origin $%04X", origin)
	}
	for addr := 0xf000; addr <= 0xffff; addr++ {
		if c.Memory[addr] != 0 {
			t.Fatalf("shell image reaches $%04X", addr)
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
	shell, err := rom.Shell()
	if err != nil {
		t.Fatal(err)
	}
	k, m, e := usedBytes(t, kernal), usedBytes(t, monitor), usedBytes(t, shell)
	for addr := range m {
		if m[addr] && (k[addr] || e[addr]) {
			t.Fatalf("monitor overlaps another image at $%04X", addr)
		}
		if m[addr] && addr > 0xf7f0 {
			t.Fatalf("monitor runs past YIELD at $%04X", addr)
		}
		if e[addr] && k[addr] {
			t.Fatalf("shell overlaps kernal at $%04X", addr)
		}
	}
	source, err := rom.MonExt()
	if err != nil {
		t.Fatal(err)
	}
	x := usedBytes(t, source)
	if !x[0xd000] {
		t.Fatal("monitor extension does not start at $D000")
	}
	for addr := 0x0800; addr <= 0x09ff; addr++ {
		if k[addr] || m[addr] || e[addr] || x[addr] {
			t.Fatalf("firmware image in the I/O page at $%04X", addr)
		}
	}
	for addr := range x {
		if !x[addr] {
			continue
		}
		inMain := addr >= 0xd000 && addr < 0xd900
		inBank := addr >= 0xe800 && addr < 0xee00                  // bank lines, ADR 0107
		inIRQ := addr >= 0xefa0 && addr < 0xefaf || addr >= 0xfffe // ADR 0113
		inBeep := addr >= 0xefb0 && addr < 0xefc8                  // ADR 0114
		if !inMain && !inBank && !inIRQ && !inBeep {
			t.Fatalf("monitor extension outside $D000-$D8FF, $E800-$EDFF, its IRQ handler and beep at $%04X", addr)
		}
		if k[addr] || m[addr] || e[addr] {
			t.Fatalf("monitor extension overlaps another image at $%04X", addr)
		}
	}
}

func TestWAITFitsBeforeRDKEY(t *testing.T) {
	source, err := rom.Kernal()
	if err != nil {
		t.Fatal(err)
	}
	used := usedBytes(t, source)
	if !used[0xfca8] {
		t.Fatal("WAIT does not start at $FCA8")
	}
	end := 0xfca8
	for end < 0xfd0c && used[end] {
		end++
	}
	if end >= 0xfd00 {
		t.Fatalf("WAIT reaches $%04X; its loops must stay in page $FC", end)
	}
	// COLUMNS and SLOT (ADR 0127) sit in the gaps around WAIT. Free bytes on
	// both sides show that nothing has grown into them, or they into WAIT.
	for _, gap := range [][2]int{{0xfc1a, 0xfc20}, {0xfca0, 0xfca8}, {end, 0xfcd8}, {0xfd00, 0xfd0c}} {
		if gap[0] >= gap[1] {
			t.Fatalf("no gap before $%04X", gap[1])
		}
		for addr := gap[0]; addr < gap[1]; addr++ {
			if used[addr] {
				t.Fatalf("code around WAIT overlaps at $%04X", addr)
			}
		}
	}
	for _, addr := range []int{0xfc20, 0xfcd8} {
		if !used[addr] {
			t.Fatalf("no routine at $%04X", addr)
		}
	}
}
