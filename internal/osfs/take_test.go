package osfs_test

import (
	"io"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func TestTakeHandsOverAFile(t *testing.T) {
	f, _ := mount(t, map[string]string{"a.wav": "0123456789"})
	h, _, e := f.OpenFile("a.wav", osfs.ModeRead)
	if e != osfs.OK {
		t.Fatal(e)
	}
	if _, e := f.Read(h, make([]byte, 4)); e != osfs.OK {
		t.Fatal(e)
	}
	file, left, e := f.Take(h)
	if e != osfs.OK || left != 6 {
		t.Fatalf("%d left, errno %d", left, e)
	}
	if e := f.CloseHandle(h); e != osfs.EBADF {
		t.Fatalf("the handle is still open: %d", e)
	}
	for range osfs.Handles {
		if _, _, e := f.OpenFile("a.wav", osfs.ModeRead); e != osfs.OK {
			t.Fatalf("errno %d", e)
		}
	}
	f.CloseAll()
	if data, err := io.ReadAll(file); err != nil || string(data) != "456789" {
		t.Fatalf("%q %v", data, err)
	}
	if err := file.Close(); err != nil {
		t.Fatal(err)
	}
}

func TestTakeRefuses(t *testing.T) {
	f, _ := mount(t, map[string]string{"d/": ""})
	if _, _, e := f.Take(0); e != osfs.EBADF {
		t.Errorf("a closed handle: %d", e)
	}
	for _, c := range []struct {
		path string
		mode int
		want osfs.Errno
	}{{"d", osfs.ModeRead, osfs.EISDIR}, {"/dev/zero", osfs.ModeRead, osfs.EBADF}, {"new", osfs.ModeWrite, osfs.EBADF}} {
		h, _, e := f.OpenFile(c.path, c.mode)
		if e != osfs.OK {
			t.Fatalf("%s: errno %d", c.path, e)
		}
		if _, _, e := f.Take(h); e != c.want {
			t.Errorf("%s: errno %d, want %d", c.path, e, c.want)
		}
		if e := f.CloseHandle(h); e != osfs.OK {
			t.Errorf("%s: the handle is gone", c.path)
		}
	}
}
