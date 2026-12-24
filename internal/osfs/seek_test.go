package osfs_test

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// readAt seeks h to at and returns what up to n bytes read from there.
func readAt(t *testing.T, f *osfs.FS, h int, at int64, n int) string {
	t.Helper()
	if e := f.Seek(h, at); e != osfs.OK {
		t.Fatalf("seek to %d: errno %d", at, e)
	}
	buf := make([]byte, n)
	got, e := f.Read(h, buf)
	if e != osfs.OK {
		t.Fatalf("read at %d: errno %d", at, e)
	}
	return string(buf[:got])
}

func TestSeekSetsTheReadPosition(t *testing.T) {
	f, _ := mount(t, map[string]string{"a": "0123456789"})
	h, _, e := f.OpenFile("a", osfs.ModeRead)
	if e != osfs.OK {
		t.Fatal(e)
	}
	for _, c := range []struct {
		at   int64
		want string
	}{{4, "456"}, {0, "012"}, {9, "9"}, {10, ""}, {5000, ""}, {1, "123"}} {
		if got := readAt(t, f, h, c.at, 3); got != c.want {
			t.Errorf("at %d: %q, want %q", c.at, got, c.want)
		}
	}
}

func TestSeekInTheStagedImage(t *testing.T) {
	f, _ := mount(t, map[string]string{"p.asm": "* = $0A00\n  LDA #$2A\n  RTS\n"})
	f.NativeLoad = true
	if _, e, msg := f.Load(cpu.New(), "p.asm"); e != osfs.EIMAGE || msg != osfs.ImageStage {
		t.Fatalf("errno %d %q", e, msg)
	}
	h, _, e := f.OpenFile(osfs.ImageStage, osfs.ModeRead)
	if e != osfs.OK {
		t.Fatal(e)
	}
	if got := readAt(t, f, h, 3, 9); got != "\x2a\x60" {
		t.Errorf("at 3: % X", got)
	}
	if got := readAt(t, f, h, 0, 2); got != "\x00\x0a" {
		t.Errorf("at 0: % X", got)
	}
	if got := readAt(t, f, h, 99, 2); got != "" {
		t.Errorf("past the end: % X", got)
	}
}

func TestSeekRefuses(t *testing.T) {
	f, dir := mount(t, map[string]string{"d/": ""})
	if e := f.Seek(0, 0); e != osfs.EBADF {
		t.Errorf("a closed handle: %d", e)
	}
	for _, c := range []struct {
		path string
		mode int
		want osfs.Errno
	}{{"d", osfs.ModeRead, osfs.EISDIR}, {"/dev/zero", osfs.ModeRead, osfs.ESPIPE}, {"new", osfs.ModeWrite, osfs.EBADF}} {
		h, _, e := f.OpenFile(c.path, c.mode)
		if e != osfs.OK {
			t.Fatalf("%s: errno %d", c.path, e)
		}
		if e := f.Seek(h, 1); e != c.want {
			t.Errorf("%s: errno %d, want %d", c.path, e, c.want)
		}
		if c.mode == osfs.ModeWrite {
			f.Write(h, []byte("x"))
		}
		f.CloseHandle(h)
	}
	if b, err := os.ReadFile(filepath.Join(dir, "new")); err != nil || string(b) != "x" {
		t.Errorf("the written file holds %q %v", b, err)
	}
}
