package rom_test

import (
	"fmt"
	"regexp"
	"strconv"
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
		// The shell's texts in gaps of the monitor and the kernal, ADR 0128.
		inTexts := addr >= 0xf7db && addr < 0xf7f0 || addr >= 0xfc8e && addr < 0xfca0 ||
			addr >= 0xfdcc && addr < 0xfded || addr >= 0xfdf0 && addr < 0xfe00 || addr >= 0xfeba && addr < 0xff00
		if c.Memory[addr] != 0 && !inTexts {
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

// The shell's blocks are in one source, so one that grows into the next would
// only overwrite it. The system calls and the loader end below the texts.
func TestLoaderEndsBelowTheTexts(t *testing.T) {
	source, err := rom.Shell()
	if err != nil {
		t.Fatal(err)
	}
	first, _, ok := strings.Cut(source, "* = $D870")
	if !ok {
		t.Fatal("no block at $D870")
	}
	end := 0
	for addr, used := range usedBytes(t, first) {
		if used {
			end = addr + 1
		}
	}
	t.Logf("the loader ends at $%04X, %d bytes below the texts", end, 0xdf8e-end)
	if end > 0xdf8e {
		t.Fatalf("the loader runs into the texts at $DF8E: it ends at $%04X", end)
	}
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

var originLine = regexp.MustCompile(`(?m)^\* = \$([0-9A-F]{4})$`)

// An image is assembled in one go, so a section that runs into another one of
// the same image overwrites it without an error. This has the assembler write
// down where each section ends, and compares them.
func TestFirmwareSectionsDoNotOverlap(t *testing.T) {
	for name, load := range map[string]func() (string, error){
		"kernal": rom.Kernal, "monitor": rom.Monitor, "shell": rom.Shell, "monitor extension": rom.MonExt,
	} {
		source, err := load()
		if err != nil {
			t.Fatal(err)
		}
		var starts []int
		source = originLine.ReplaceAllStringFunc(source, func(line string) string {
			start, _ := strconv.ParseInt(line[len("* = $"):], 16, 32)
			starts = append(starts, int(start))
			if len(starts) == 1 {
				return line
			}
			return fmt.Sprintf("zzend%d:\n%s", len(starts)-2, line)
		})
		source += fmt.Sprintf("\nzzend%d:\n* = $1000\n", len(starts)-1)
		for i := range starts {
			source += fmt.Sprintf("  .byte <zzend%d, >zzend%d\n", i, i)
		}
		c := cpu.New()
		if _, err := assemble.Assemble(c, source); err != nil {
			t.Fatal(err)
		}
		end := func(i int) int {
			e := int(c.Memory[0x1000+2*i]) | int(c.Memory[0x1001+2*i])<<8
			if e < starts[i] {
				e += 0x10000 // a section up to $FFFF
			}
			return e
		}
		for i, a := range starts {
			for j, b := range starts {
				if i != j && a <= b && end(i) > b && end(j) > b {
					t.Errorf("%s: the section at $%04X ends at $%04X, inside the one at $%04X", name, a, end(i)-1, b)
				}
			}
		}
	}
}
