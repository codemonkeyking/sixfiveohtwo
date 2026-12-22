package rom_test

import (
	"fmt"
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/rom"
)

// The routines the monitor shares with the extension, the shell and its
// loader sit at fixed addresses (ADR 0109): each is a JMP in the monitor
// image, and each user names the address in its own source.
var sharedEntries = []struct {
	name string
	addr int
}{
	{"HEXHI", 0xf7c0},
	{"HEXLO", 0xf7c3},
	{"HEXVAL", 0xf7c6},
	{"TOUPPER", 0xf7c9},
}

func TestSharedRoutinesSitAtFixedAddresses(t *testing.T) {
	monitor, err := rom.Monitor()
	if err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, err := assemble.Assemble(c, monitor); err != nil {
		t.Fatal(err)
	}
	for _, e := range sharedEntries {
		if c.Memory[e.addr] != 0x4c {
			t.Fatalf("%s: $%04X is not a JMP", e.name, e.addr)
		}
		if target := int(c.Memory[e.addr+1]) | int(c.Memory[e.addr+2])<<8; target < 0xf000 || target >= 0xf7f0 {
			t.Fatalf("%s jumps to $%04X, outside the monitor", e.name, target)
		}
	}
	ext, _ := rom.MonExt()
	shell, _ := rom.Shell()
	for _, e := range sharedEntries {
		want := fmt.Sprintf("%s = $%04X", e.name, e.addr)
		used := false
		for _, src := range []string{ext, shell} {
			for _, line := range strings.Split(src, "\n") {
				if f := strings.Fields(line); len(f) >= 3 && f[0] == e.name {
					used = true
					if got := fmt.Sprintf("%s = %s", f[0], f[2]); !strings.EqualFold(got, want) {
						t.Fatalf("%q, want %q", got, want)
					}
				}
			}
		}
		if !used {
			t.Fatalf("no image names %s", e.name)
		}
	}
}

// The shell and the extension reach the monitor's routines, so the monitor
// image must never need them to run: it jumps nowhere in $D900-$EFFF except
// the extension's table at $D000.
func TestMonitorDoesNotCallTheShell(t *testing.T) {
	monitor, _ := rom.Monitor()
	for n, line := range strings.Split(monitor, "\n") {
		f := strings.Fields(strings.Split(line, ";")[0])
		if len(f) == 3 && f[0] == "SYSOPEN" || strings.Contains(strings.ToUpper(line), "JSR $D9") || strings.Contains(strings.ToUpper(line), "JMP $D9") {
			t.Fatalf("monitor line %d reaches the shell: %s", n+1, line)
		}
	}
}

// The shell region is named in four places that must agree (ADR 0110): the
// ROM's SHBASE and SHEND, osfs.ShellBase and osfs.ShellEnd, the origin of
// examples/bin/sh.asm, and MAIN's end in go65.cfg.
func TestShellRegionIsPinned(t *testing.T) {
	shell, _ := rom.Shell()
	for name, want := range map[string]int{"SHBASE": osfs.ShellBase, "SHEND": osfs.ShellEnd} {
		m := regexp.MustCompile(`(?m)^` + name + `\s*= \$([0-9A-F]+)`).FindStringSubmatch(shell)
		if m == nil {
			t.Fatalf("%s is not defined", name)
		}
		if v, _ := strconv.ParseInt(m[1], 16, 32); int(v) != want {
			t.Fatalf("%s = $%s, want $%04X", name, m[1], want)
		}
	}
	for path, pat := range map[string]string{
		"../examples/bin/sh.asm": `(?m)^\* = \$BB00`,
		"../lib/go65/go65.cfg":   `__MAINTOP__:\s+type = weak, value = \$BB00`,
	} {
		body, err := os.ReadFile(path)
		if err != nil {
			t.Fatal(err)
		}
		if !regexp.MustCompile(pat).Match(body) {
			t.Fatalf("%s does not match %s", path, pat)
		}
	}
}
