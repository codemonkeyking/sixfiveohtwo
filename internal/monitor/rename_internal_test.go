package monitor

import (
	"io"
	"os"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// putPath stores s and a NUL at addr.
func putPath(c *cpu.CPU, addr uint16, s string) {
	copy(c.Memory[addr:], s)
	c.Memory[addr+uint16(len(s))] = 0
}

func TestRenameRequestReadsDestinationFromIOBuf(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "a.txt"), []byte("hi"), 0o644); err != nil {
		t.Fatal(err)
	}
	fsys, err := osfs.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	c := cpu.New()
	h := Attach(c, io.Discard, WithFS(fsys))
	var src uint16 = 0x0300
	c.Memory[osPath], c.Memory[osPath+1] = byte(src), byte(src>>8)

	putPath(c, src, "a.txt")
	putPath(c, osIOBuf, "b.txt")
	h.serviceOS(ReqRename)
	if c.Memory[osErrno] != 0 {
		t.Fatalf("errno %d", c.Memory[osErrno])
	}
	if b, err := os.ReadFile(filepath.Join(dir, "b.txt")); err != nil || string(b) != "hi" {
		t.Fatalf("b.txt %q %v", b, err)
	}

	putPath(c, src, "b.txt")
	for i := range 256 {
		c.Memory[osIOBuf+i] = 'x'
	}
	h.serviceOS(ReqRename)
	if c.Memory[osErrno] != byte(osfs.ENOENT) {
		t.Fatalf("unterminated errno %d", c.Memory[osErrno])
	}
	if _, err := os.Stat(filepath.Join(dir, "b.txt")); err != nil {
		t.Fatalf("b.txt moved: %v", err)
	}
}
