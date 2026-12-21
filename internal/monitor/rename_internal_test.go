package monitor

import (
	"io"
	"os"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// portHost mounts dir and returns the machine, whose file port the test drives.
func portHost(t *testing.T, dir string) *computer.Computer {
	t.Helper()
	fsys, err := osfs.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	Attach(m.CPU, io.Discard, WithFS(fsys), WithPort(m))
	return m
}

// fileCmd points the file port at path and buf, runs cmd, and returns its errno.
func fileCmd(c *cpu.CPU, cmd byte, path, buf uint16) byte {
	cpu.Store(c, computer.FilePath, byte(path))
	cpu.Store(c, computer.FilePath+1, byte(path>>8))
	cpu.Store(c, computer.FileBuf, byte(buf))
	cpu.Store(c, computer.FileBuf+1, byte(buf>>8))
	cpu.Store(c, computer.FileCmd, cmd)
	return cpu.Load(c, computer.FileErr)
}

// putPath stores s and a NUL at addr.
func putPath(c *cpu.CPU, addr uint16, s string) {
	copy(c.Memory[addr:], s)
	c.Memory[addr+uint16(len(s))] = 0
}

func TestRenamePortReadsDestinationFromBuffer(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "a.txt"), []byte("hi"), 0o644); err != nil {
		t.Fatal(err)
	}
	c := portHost(t, dir).CPU
	var src uint16 = 0x0300

	putPath(c, src, "a.txt")
	putPath(c, osIOBuf, "b.txt")
	if e := fileCmd(c, computer.FRename, src, osIOBuf); e != 0 {
		t.Fatalf("errno %d", e)
	}
	if b, err := os.ReadFile(filepath.Join(dir, "b.txt")); err != nil || string(b) != "hi" {
		t.Fatalf("b.txt %q %v", b, err)
	}

	putPath(c, src, "b.txt")
	for i := range 256 {
		c.Memory[osIOBuf+i] = 'x'
	}
	if e := fileCmd(c, computer.FRename, src, osIOBuf); e != byte(osfs.ENOENT) {
		t.Fatalf("unterminated errno %d", e)
	}
	if _, err := os.Stat(filepath.Join(dir, "b.txt")); err != nil {
		t.Fatalf("b.txt moved: %v", err)
	}
}
