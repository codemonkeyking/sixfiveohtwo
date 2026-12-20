package monitor

import (
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func queueHost(t *testing.T) (*Host, *cpu.CPU) {
	t.Helper()
	fsys, err := osfs.Open(t.TempDir())
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	c := cpu.New()
	h := Attach(c, io.Discard, WithFS(fsys))
	c.Memory[osPath], c.Memory[osPath+1] = 0x00, 0x03
	return h, c
}

func queueLine(h *Host, c *cpu.CPU, line string) byte {
	putPath(c, 0x0300, line)
	h.serviceOS(ReqQueue)
	return c.Memory[osErrno]
}

func TestQueueHandsLinesToTheShellInOrder(t *testing.T) {
	h, c := queueHost(t)
	for _, line := range []string{"echo one", "echo two"} {
		if e := queueLine(h, c, line); e != 0 {
			t.Fatalf("queue %q: errno %d", line, e)
		}
	}
	for _, want := range []string{"echo one", "echo two"} {
		h.serviceOS(ReqStageDone)
		if got := cString(c, osLine); got != want || wordAt(c, osCount) != uint16(len(want)) || c.Memory[osDFlag] == 0 {
			t.Fatalf("line %q count %d dflag %d, want %q", got, wordAt(c, osCount), c.Memory[osDFlag], want)
		}
	}
	h.serviceOS(ReqStageDone)
	if wordAt(c, osCount) != 0 || c.Memory[osDFlag] != 0 {
		t.Fatalf("queue should be empty: count %d dflag %d", wordAt(c, osCount), c.Memory[osDFlag])
	}
}

func TestQueueStopsAfterNonzeroExitStatus(t *testing.T) {
	h, c := queueHost(t)
	queueLine(h, c, "echo one")
	queueLine(h, c, "echo two")
	c.Memory[osExit] = 1
	h.serviceOS(ReqStageDone)
	if wordAt(c, osCount) != 0 || len(h.queue) != 0 || c.Memory[osExit] != 0 {
		t.Fatalf("count %d queue %v exit %d", wordAt(c, osCount), h.queue, c.Memory[osExit])
	}
}

func TestQueueRefusesALongLineAndAFullQueue(t *testing.T) {
	h, c := queueHost(t)
	if e := queueLine(h, c, strings.Repeat("x", maxQueuedLen+1)); e != byte(osfs.EFBIG) {
		t.Fatalf("long line: errno %d", e)
	}
	for range maxQueued {
		if e := queueLine(h, c, "a"); e != 0 {
			t.Fatalf("errno %d", e)
		}
	}
	if e := queueLine(h, c, "a"); e != byte(osfs.EFBIG) || len(h.queue) != maxQueued {
		t.Fatalf("full queue: errno %d len %d", e, len(h.queue))
	}
}

func TestQueueNeedsAMountedRoot(t *testing.T) {
	c := cpu.New()
	h := Attach(c, io.Discard)
	if e := h.serviceQueue(); e != osfs.ENOSYS {
		t.Fatalf("errno %d", e)
	}
}

func TestStatRequestReturnsTimeInIOBuf(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "a.c"), []byte("x"), 0o644); err != nil {
		t.Fatal(err)
	}
	fsys, err := osfs.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	c := cpu.New()
	h := Attach(c, io.Discard, WithFS(fsys))
	c.Memory[osPath], c.Memory[osPath+1] = 0x00, 0x03
	info, err := os.Stat(filepath.Join(dir, "a.c"))
	if err != nil {
		t.Fatal(err)
	}
	putPath(c, 0x0300, "a.c")
	h.serviceOS(ReqStat)
	got := int64(c.Memory[osIOBuf]) | int64(c.Memory[osIOBuf+1])<<8 | int64(c.Memory[osIOBuf+2])<<16 | int64(c.Memory[osIOBuf+3])<<24
	if c.Memory[osErrno] != 0 || got != info.ModTime().Unix()&0xffffffff || c.Memory[osSize] != 1 {
		t.Fatalf("errno %d time %d want %d", c.Memory[osErrno], got, info.ModTime().Unix())
	}
	putPath(c, 0x0300, "nope")
	h.serviceOS(ReqStat)
	if c.Memory[osErrno] != byte(osfs.ENOENT) {
		t.Fatalf("missing: errno %d", c.Memory[osErrno])
	}
}
