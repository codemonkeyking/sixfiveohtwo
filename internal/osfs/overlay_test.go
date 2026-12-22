package osfs_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

const overlayProgram = "* = $0A00\n  RTS\n.overlay 0\n  LDA #$11\n.overlay 3\n  LDA #$44\n"

func TestOverlaySlots(t *testing.T) {
	for n, want := range map[int][2]int{0: {3, 0}, 1: {3, 0x4000}, 2: {3, 0x8000}, 3: {3, 0xC000}, 4: {2, 0x8000}, 5: {2, 0xC000}} {
		if bank, off, ok := osfs.OverlaySlot(n); !ok || bank != want[0] || off != want[1] {
			t.Fatalf("slot %d: %d %04X %v", n, bank, off, ok)
		}
	}
	if _, _, ok := osfs.OverlaySlot(6); ok {
		t.Fatal("slot 6 exists")
	}
}

func TestLoadProgramWithOverlaysFillsTheStore(t *testing.T) {
	f, _ := mount(t, map[string]string{"bin/ov.asm": overlayProgram})
	type put struct{ bank, off int }
	var got []put
	var bytes [][]byte
	f.PutBank = func(bank, off int, b []byte) bool {
		got = append(got, put{bank, off})
		bytes = append(bytes, append([]byte(nil), b...))
		return true
	}
	c := cpu.New()
	entry, e, msg := f.Exec(c, "ov")
	if e != osfs.OK || entry != 0x0A00 {
		t.Fatalf("%v $%04X %q", e, entry, msg)
	}
	if len(got) != 2 || got[0] != (put{3, 0}) || got[1] != (put{3, 0xC000}) {
		t.Fatalf("puts %+v", got)
	}
	if string(bytes[0]) != string([]byte{0xa9, 0x11}) || string(bytes[1]) != string([]byte{0xa9, 0x44}) {
		t.Fatalf("bytes % X / % X", bytes[0], bytes[1])
	}
}

func TestLoadProgramWithOverlaysRefusedWithoutAStore(t *testing.T) {
	f, _ := mount(t, map[string]string{"bin/ov.asm": overlayProgram})
	c := cpu.New()
	before := c.Memory
	if _, e, msg := f.Exec(c, "ov"); e != osfs.ENOEXEC || msg != "no overlay store" || c.Memory != before {
		t.Fatalf("%v %q", e, msg)
	}
}

func TestFailedLoadLeavesTheStoreAlone(t *testing.T) {
	f, _ := mount(t, map[string]string{
		"bin/fw.asm":    "* = $0A00\n  RTS\n* = $F000\n  RTS\n.overlay 0\n  NOP\n",
		"bin/slot.asm":  "* = $0A00\n  RTS\n.overlay 6\n  NOP\n",
		"bin/other.asm": "* = $0A00\n  RTS\n.overlay 0\n  NOP\n.overlay 6\n  NOP\n",
	})
	puts := 0
	f.PutBank = func(int, int, []byte) bool { puts++; return true }
	c := cpu.New()
	if _, e, msg := f.Exec(c, "fw"); e != osfs.ENOEXEC || msg != "writes firmware at $F000" {
		t.Fatalf("fw %v %q", e, msg)
	}
	for _, name := range []string{"slot", "other"} {
		if _, e, msg := f.Exec(c, name); e != osfs.ENOEXEC || msg != "overlay 6 has no slot in the store" {
			t.Fatalf("%s %v %q", name, e, msg)
		}
	}
	if puts != 0 {
		t.Fatalf("%d writes to the store", puts)
	}
}

func TestPutBankFailureIsReported(t *testing.T) {
	f, _ := mount(t, map[string]string{"bin/ov.asm": overlayProgram})
	f.PutBank = func(int, int, []byte) bool { return false }
	c := cpu.New()
	if _, e, msg := f.Exec(c, "ov"); e != osfs.ENOEXEC || msg != "cannot write overlay 0 to aux bank 3" {
		t.Fatalf("%v %q", e, msg)
	}
}

func TestProgramsCannotWriteTheShellRegion(t *testing.T) {
	f, _ := mount(t, map[string]string{
		"bin/low.asm":  "* = $BAFF\n  RTS\n",
		"bin/in.asm":   "* = $BB00\n  RTS\n",
		"bin/edge.asm": "* = $C7FF\n  RTS\n",
		"bin/past.asm": "* = $C800\n  RTS\n",
		"bin/sh.asm":   "* = $BB00\n  RTS\n",
		"in.img":       "\x00\xbb\x60",
	})
	c := cpu.New()
	for _, name := range []string{"in", "edge"} {
		if _, e, msg := f.Exec(c, name); e != osfs.ENOEXEC || !strings.HasPrefix(msg, "writes shell memory at $") {
			t.Fatalf("%s: %v %q", name, e, msg)
		}
	}
	for _, name := range []string{"low", "past", "sh"} {
		if _, e, msg := f.Exec(c, name); e != osfs.OK {
			t.Fatalf("%s: %v %q", name, e, msg)
		}
	}
	if _, e, msg := f.Load(c, "/in.img"); e != osfs.ENOEXEC || msg != "writes shell memory at $BB00" {
		t.Fatalf("image: %v %q", e, msg)
	}
	if !osfs.IsShell("/bin/sh") || !osfs.IsShell("/bin/sh.asm") || osfs.IsShell("/sh") {
		t.Fatal("IsShell")
	}
}
