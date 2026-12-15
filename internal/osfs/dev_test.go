package osfs_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func openDev(t *testing.T, f *osfs.FS, p string, mode int) int {
	t.Helper()
	h, _, e := f.OpenFile(p, mode)
	if e != osfs.OK {
		t.Fatalf("open %s: %v", p, e)
	}
	return h
}

func TestDevListsStreams(t *testing.T) {
	f, _ := mount(t, nil)
	h, entry, e := f.OpenFile("/dev", osfs.ModeRead)
	if e != osfs.OK || !entry.Dir {
		t.Fatalf("open /dev: %v %+v", e, entry)
	}
	var names []string
	for {
		en, ok, e := f.ReadDir(h)
		if e != osfs.OK {
			t.Fatal(e)
		}
		if !ok {
			break
		}
		if en.Dir || en.Size != 0 {
			t.Fatalf("entry %+v", en)
		}
		names = append(names, en.Name)
	}
	if len(names) != 3 || names[0] != "stdin" || names[1] != "stdout" || names[2] != "stderr" {
		t.Fatalf("names %v", names)
	}
}

func TestDevModes(t *testing.T) {
	f, _ := mount(t, nil)
	for _, tc := range []struct {
		path string
		mode int
		want osfs.Errno
	}{
		{"/dev/stdin", osfs.ModeRead, osfs.OK},
		{"/dev/stdin", osfs.ModeWrite, osfs.EACCES},
		{"/dev/stdout", osfs.ModeRead, osfs.EACCES},
		{"/dev/stdout", osfs.ModeWrite, osfs.OK},
		{"/dev/stderr", osfs.ModeAppend, osfs.OK},
		{"/dev/stderr", osfs.ModeRead, osfs.EACCES},
		{"/dev/null", osfs.ModeRead, osfs.ENOENT},
		{"/dev/null", osfs.ModeWrite, osfs.EACCES},
		{"/dev", osfs.ModeWrite, osfs.EISDIR},
		{"/dev/stdout", 9, osfs.EINVAL},
	} {
		h, _, e := f.OpenFile(tc.path, tc.mode)
		if e != tc.want {
			t.Errorf("open %s mode %d: %v, want %v", tc.path, tc.mode, e, tc.want)
		}
		if e == osfs.OK {
			_ = f.CloseHandle(h)
		}
	}
}

func TestDevRefusesChanges(t *testing.T) {
	f, _ := mount(t, nil)
	if e := f.Mkdir("/dev"); e != osfs.EEXIST {
		t.Fatalf("mkdir /dev: %v", e)
	}
	if e := f.Mkdir("/dev/x"); e != osfs.EACCES {
		t.Fatalf("mkdir /dev/x: %v", e)
	}
	if e := f.Remove("/dev/stdout"); e != osfs.EACCES {
		t.Fatalf("rm stdout: %v", e)
	}
	if e := f.Remove("/dev"); e != osfs.EISDIR {
		t.Fatalf("rm /dev: %v", e)
	}
}

func TestDevShadowsHostDirectory(t *testing.T) {
	f, _ := mount(t, map[string]string{"dev/stdout": "host"})
	h := openDev(t, f, "/dev/stdout", osfs.ModeWrite)
	var got []byte
	f.Screen = func(b byte) { got = append(got, b) }
	if e := f.Write(h, []byte("ok")); e != osfs.OK || string(got) != "ok" {
		t.Fatalf("write: %v %q", e, got)
	}
}

func TestDevStdoutFollowsRedirect(t *testing.T) {
	f, dir := mount(t, nil)
	var screen []byte
	f.Screen = func(b byte) { screen = append(screen, b) }
	if e := f.RedirectOut("out.txt"); e != osfs.OK {
		t.Fatal(e)
	}
	out := openDev(t, f, "/dev/stdout", osfs.ModeWrite)
	err := openDev(t, f, "/dev/stderr", osfs.ModeWrite)
	if e := f.Write(out, []byte("hi\r")); e != osfs.OK {
		t.Fatal(e)
	}
	if e := f.Write(err, []byte("oops")); e != osfs.OK {
		t.Fatal(e)
	}
	f.StageDone()
	if got := readHost(t, dir, "out.txt"); got != "hi\n" {
		t.Fatalf("out.txt %q", got)
	}
	if string(screen) != "oops" {
		t.Fatalf("screen %q", screen)
	}
}

func TestDevStdoutWithoutRedirectDrawsOnScreen(t *testing.T) {
	f, _ := mount(t, nil)
	var screen []byte
	f.Screen = func(b byte) { screen = append(screen, b) }
	h := openDev(t, f, "/dev/stdout", osfs.ModeWrite)
	if e := f.Write(h, []byte("a\r")); e != osfs.OK || string(screen) != "a\r" {
		t.Fatalf("%v %q", e, screen)
	}
}

func TestDevWithoutScreenDropsOutput(t *testing.T) {
	f, _ := mount(t, nil)
	h := openDev(t, f, "/dev/stderr", osfs.ModeWrite)
	if e := f.Write(h, []byte("x")); e != osfs.OK {
		t.Fatal(e)
	}
}

func TestDevStdinReadsRedirectedInput(t *testing.T) {
	f, _ := mount(t, map[string]string{"in.txt": "ab\ncd"})
	h := openDev(t, f, "/dev/stdin", osfs.ModeRead)
	buf := make([]byte, 16)
	if n, e := f.Read(h, buf); e != osfs.OK || n != 0 {
		t.Fatalf("unredirected: %d %v", n, e)
	}
	if e := f.RedirectIn("in.txt"); e != osfs.OK {
		t.Fatal(e)
	}
	n, e := f.Read(h, buf)
	if e != osfs.OK || string(buf[:n]) != "ab\rcd" {
		t.Fatalf("read %q %v", buf[:n], e)
	}
	if n, _ := f.Read(h, buf); n != 0 {
		t.Fatalf("after end: %d", n)
	}
}

func TestDevRedirectTargets(t *testing.T) {
	f, _ := mount(t, map[string]string{"in.txt": "x"})
	for _, tc := range []struct {
		in   bool
		path string
		want osfs.Errno
	}{
		{false, "/dev/stdout", osfs.OK},
		{false, "/dev/stderr", osfs.OK},
		{false, "/dev/stdin", osfs.EACCES},
		{false, "/dev/null", osfs.ENOENT},
		{true, "/dev/stdin", osfs.OK},
		{true, "/dev/stdout", osfs.EACCES},
	} {
		var e osfs.Errno
		if tc.in {
			e = f.RedirectIn(tc.path)
		} else {
			e = f.RedirectOut(tc.path)
		}
		if e != tc.want {
			t.Errorf("in=%v %s: %v, want %v", tc.in, tc.path, e, tc.want)
		}
	}
	if out, in := f.Redirects(); out || in {
		t.Fatalf("redirects changed: out=%v in=%v", out, in)
	}
}
