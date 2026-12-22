package osfs_test

import (
	"os"
	"regexp"
	"strings"
	"testing"
	"time"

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
	want := []string{"stdin", "stdout", "stderr", "null", "zero", "tty", "rtc", "random"}
	if strings.Join(names, " ") != strings.Join(want, " ") {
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
		{"/dev/missing", osfs.ModeRead, osfs.ENOENT},
		{"/dev/missing", osfs.ModeWrite, osfs.EACCES},
		{"/dev/null", osfs.ModeRead, osfs.OK},
		{"/dev/null", osfs.ModeWrite, osfs.OK},
		{"/dev/zero", osfs.ModeWrite, osfs.OK},
		{"/dev/tty", osfs.ModeRead, osfs.OK},
		{"/dev/tty", osfs.ModeAppend, osfs.OK},
		{"/dev/rtc", osfs.ModeRead, osfs.OK},
		{"/dev/rtc", osfs.ModeWrite, osfs.EACCES},
		{"/dev/random", osfs.ModeRead, osfs.OK},
		{"/dev/random", osfs.ModeWrite, osfs.EACCES},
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
		{false, "/dev/missing", osfs.ENOENT},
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

func TestDevNullAndZero(t *testing.T) {
	f, _ := mount(t, nil)
	var screen []byte
	f.Screen = func(b byte) { screen = append(screen, b) }
	null := openDev(t, f, "/dev/null", osfs.ModeWrite)
	if e := f.Write(null, []byte("gone")); e != osfs.OK || len(screen) != 0 {
		t.Fatalf("write null: %v %q", e, screen)
	}
	null = openDev(t, f, "/dev/null", osfs.ModeRead)
	if n, e := f.Read(null, make([]byte, 8)); n != 0 || e != osfs.OK {
		t.Fatalf("read null: %d %v", n, e)
	}
	zero := openDev(t, f, "/dev/zero", osfs.ModeRead)
	buf := []byte{1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16}
	if n, e := f.Read(zero, buf); n != 16 || e != osfs.OK || strings.Trim(string(buf), "\x00") != "" {
		t.Fatalf("read zero: %d %v %v", n, e, buf)
	}
	zero = openDev(t, f, "/dev/zero", osfs.ModeWrite)
	if e := f.Write(zero, []byte("x")); e != osfs.OK || len(screen) != 0 {
		t.Fatalf("write zero: %v %q", e, screen)
	}
}

func TestDevTtyBypassesRedirect(t *testing.T) {
	f, dir := mount(t, nil)
	var screen []byte
	f.Screen = func(b byte) { screen = append(screen, b) }
	if e := f.RedirectOut("out.txt"); e != osfs.OK {
		t.Fatal(e)
	}
	tty := openDev(t, f, "/dev/tty", osfs.ModeWrite)
	if e := f.Write(tty, []byte("hi")); e != osfs.OK {
		t.Fatal(e)
	}
	f.StageDone()
	if string(screen) != "hi" || readHost(t, dir, "out.txt") != "" {
		t.Fatalf("screen %q", screen)
	}
	tty = openDev(t, f, "/dev/tty", osfs.ModeRead)
	if n, e := f.Read(tty, make([]byte, 4)); n != 0 || e != osfs.OK {
		t.Fatalf("read tty: %d %v", n, e)
	}
}

func TestDevRtcIsSnapshotText(t *testing.T) {
	f, _ := mount(t, nil)
	f.Now = func() time.Time { return time.Date(2026, 12, 22, 7, 5, 9, 0, time.UTC) }
	h := openDev(t, f, "/dev/rtc", osfs.ModeRead)
	buf := make([]byte, 32)
	n, e := f.Read(h, buf)
	if e != osfs.OK || !regexp.MustCompile(`^\d{4}-\d\d-\d\d \d\d:\d\d:\d\d\n$`).Match(buf[:n]) || string(buf[:n]) != "2026-12-22 07:05:09\n" {
		t.Fatalf("rtc %q %v", buf[:n], e)
	}
	if n, _ := f.Read(h, buf); n != 0 {
		t.Fatalf("second read %d", n)
	}
	f.Now = nil
	h = openDev(t, f, "/dev/rtc", osfs.ModeRead)
	if n, _ := f.Read(h, buf); n != 20 {
		t.Fatalf("default clock gave %d bytes", n)
	}
}

func TestDevRandomUsesHook(t *testing.T) {
	f, _ := mount(t, nil)
	h := openDev(t, f, "/dev/random", osfs.ModeRead)
	if n, e := f.Read(h, make([]byte, 4)); n != 0 || e != osfs.EIO {
		t.Fatalf("no hook: %d %v", n, e)
	}
	next := byte(0)
	f.Random = func() byte { next++; return next }
	buf := make([]byte, 3)
	if n, e := f.Read(h, buf); n != 3 || e != osfs.OK || buf[2] != 3 {
		t.Fatalf("hook: %d %v %v", n, e, buf)
	}
}

func TestDevNullRedirects(t *testing.T) {
	f, dir := mount(t, map[string]string{"in.txt": "abc"})
	var screen []byte
	f.Screen = func(b byte) { screen = append(screen, b) }
	if e := f.RedirectIn("in.txt"); e != osfs.OK {
		t.Fatal(e)
	}
	if e := f.RedirectIn("/dev/null"); e != osfs.OK || f.Get() != 4 {
		t.Fatalf("< /dev/null: %v", e)
	}
	if e := f.RedirectOut("/dev/null"); e != osfs.OK {
		t.Fatal(e)
	}
	f.Put('x')
	out := openDev(t, f, "/dev/stdout", osfs.ModeWrite)
	if e := f.Write(out, []byte("y")); e != osfs.OK || len(screen) != 0 {
		t.Fatalf("stdout after > /dev/null: %v %q", e, screen)
	}
	f.StageDone()
	if entries, err := os.ReadDir(dir); err != nil || len(entries) != 1 {
		t.Fatalf("host files %v %v", entries, err)
	}
	for _, p := range []string{"/dev/zero", "/dev/tty", "/dev/rtc", "/dev/random"} {
		if e := f.RedirectOut(p); e != osfs.EACCES {
			t.Errorf("> %s: %v", p, e)
		}
		if e := f.RedirectIn(p); e != osfs.EACCES {
			t.Errorf("< %s: %v", p, e)
		}
	}
}

// keySource feeds /dev/tty from a fixed key list and records each wait flag.
func keySource(keys string, waits *[]bool) func(bool) (byte, bool) {
	return func(wait bool) (byte, bool) {
		if waits != nil {
			*waits = append(*waits, wait)
		}
		if keys == "" {
			return 0, false
		}
		b := keys[0]
		keys = keys[1:]
		return b, true
	}
}

func TestDevTtyReadsKeysWaitingForTheFirst(t *testing.T) {
	f, _ := mount(t, nil)
	var waits []bool
	f.Key = keySource("a\r", &waits)
	tty := openDev(t, f, "/dev/tty", osfs.ModeRead)
	buf := make([]byte, 8)
	n, e := f.Read(tty, buf)
	if e != osfs.OK || string(buf[:n]) != "a\r" {
		t.Fatalf("read %q %v", buf[:n], e)
	}
	if len(waits) < 2 || !waits[0] || waits[1] {
		t.Fatalf("waits %v", waits)
	}
}

func TestDevTtyFillsOnlyTheBuffer(t *testing.T) {
	f, _ := mount(t, nil)
	f.Key = keySource("abc", nil)
	tty := openDev(t, f, "/dev/tty", osfs.ModeRead)
	buf := make([]byte, 2)
	if n, _ := f.Read(tty, buf); n != 2 || string(buf) != "ab" {
		t.Fatalf("read %d %q", n, buf)
	}
}

func TestDevTtyEndsAtZeroBytes(t *testing.T) {
	f, _ := mount(t, nil)
	tty := openDev(t, f, "/dev/tty", osfs.ModeRead)
	if n, e := f.Read(tty, make([]byte, 4)); n != 0 || e != osfs.OK {
		t.Fatalf("nil Key: %d %v", n, e)
	}
	f.Key = keySource("", nil)
	if n, e := f.Read(tty, make([]byte, 4)); n != 0 || e != osfs.OK {
		t.Fatalf("ended: %d %v", n, e)
	}
}

func TestDevTtyIgnoresRedirectedInput(t *testing.T) {
	f, dir := mount(t, nil)
	if err := os.WriteFile(dir+"/in.txt", []byte("file\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if e := f.RedirectIn("in.txt"); e != osfs.OK {
		t.Fatal(e)
	}
	f.Key = keySource("x", nil)
	tty := openDev(t, f, "/dev/tty", osfs.ModeRead)
	buf := make([]byte, 4)
	if n, _ := f.Read(tty, buf); string(buf[:n]) != "x" {
		t.Fatalf("read %q", buf[:n])
	}
}
