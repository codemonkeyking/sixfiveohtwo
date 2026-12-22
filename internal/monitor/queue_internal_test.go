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

func TestStatPortReturnsTimeInBuffer(t *testing.T) {
	dir := t.TempDir()
	if err := os.WriteFile(filepath.Join(dir, "a.c"), []byte("x"), 0o644); err != nil {
		t.Fatal(err)
	}
	c := portHost(t, dir).CPU
	info, err := os.Stat(filepath.Join(dir, "a.c"))
	if err != nil {
		t.Fatal(err)
	}
	putPath(c, 0x0300, "a.c")
	e := fileCmd(c, computer.FStat, 0x0300, osIOBuf)
	got := int64(c.Memory[osIOBuf]) | int64(c.Memory[osIOBuf+1])<<8 | int64(c.Memory[osIOBuf+2])<<16 | int64(c.Memory[osIOBuf+3])<<24
	if e != 0 || got != info.ModTime().Unix()&0xffffffff || cpu.Load(c, computer.FileSize) != 1 {
		t.Fatalf("errno %d time %d want %d", e, got, info.ModTime().Unix())
	}
	putPath(c, 0x0300, "nope")
	if e := fileCmd(c, computer.FStat, 0x0300, osIOBuf); e != byte(osfs.ENOENT) {
		t.Fatalf("missing: errno %d", e)
	}
}

func TestPutBankWritesOverlayBytes(t *testing.T) {
	c := cpu.New()
	var bank [65536]byte
	h := Attach(c, io.Discard, WithBanks(func(n int) *[65536]byte {
		if n == 3 {
			return &bank
		}
		return nil
	}))
	if !h.putBank(3, 0x10, []byte{1, 2}) || bank[0x10] != 1 || bank[0x11] != 2 {
		t.Fatalf("bank bytes %v", bank[0x10:0x12])
	}
	if h.putBank(2, 0, []byte{1}) || h.putBank(3, 0xffff, []byte{1, 2}) {
		t.Fatal("a missing bank or an overrun must fail")
	}
	if bare := Attach(c, io.Discard); bare.putBank(3, 0, []byte{1}) {
		t.Fatal("no banks must fail")
	}
}
