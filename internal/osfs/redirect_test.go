package osfs_test

import (
	"os"
	"path/filepath"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func readHost(t *testing.T, dir, name string) string {
	t.Helper()
	b, err := os.ReadFile(filepath.Join(dir, name))
	if err != nil {
		t.Fatal(err)
	}
	return string(b)
}

func TestRemove(t *testing.T) {
	f, dir := mount(t, map[string]string{"a.txt": "x", "bin/": ""})
	if e := f.Remove("a.txt"); e != osfs.OK {
		t.Fatalf("remove: %v", e)
	}
	if _, err := os.Stat(filepath.Join(dir, "a.txt")); !os.IsNotExist(err) {
		t.Fatalf("a.txt still there: %v", err)
	}
	if e := f.Remove("a.txt"); e != osfs.ENOENT {
		t.Fatalf("missing: %v", e)
	}
	if e := f.Remove("bin"); e != osfs.EISDIR {
		t.Fatalf("dir: %v", e)
	}
	if e := f.Remove("../x"); e != osfs.ENOENT && e != osfs.EACCES {
		t.Fatalf("outside: %v", e)
	}
}

func TestRename(t *testing.T) {
	f, dir := mount(t, map[string]string{"a.txt": "hi", "old.txt": "old", "docs/": "", "c.txt": "c"})
	host := func(name string) string { return filepath.Join(dir, filepath.FromSlash(name)) }
	if e := f.Rename("a.txt", "b.txt"); e != osfs.OK {
		t.Fatalf("rename: %v", e)
	}
	if _, err := os.Stat(host("a.txt")); !os.IsNotExist(err) {
		t.Fatalf("a.txt still there: %v", err)
	}
	if b, _ := os.ReadFile(host("b.txt")); string(b) != "hi" {
		t.Fatalf("b.txt = %q", b)
	}
	if e := f.Rename("b.txt", "old.txt"); e != osfs.OK {
		t.Fatalf("replace: %v", e)
	}
	if b, _ := os.ReadFile(host("old.txt")); string(b) != "hi" {
		t.Fatalf("old.txt = %q", b)
	}
	if e := f.Rename("old.txt", "docs"); e != osfs.OK {
		t.Fatalf("into dir: %v", e)
	}
	if _, err := os.Stat(host("docs/old.txt")); err != nil {
		t.Fatalf("docs/old.txt: %v", err)
	}
	if e := f.Rename("old.txt", "x.txt"); e != osfs.ENOENT {
		t.Fatalf("missing: %v", e)
	}
	if _, err := os.Stat(host("x.txt")); !os.IsNotExist(err) {
		t.Fatalf("x.txt created: %v", err)
	}
	if e := f.Rename("c.txt", "c.txt"); e != osfs.OK {
		t.Fatalf("same name: %v", e)
	}
	for _, tc := range []struct {
		src, dst string
		want     osfs.Errno
	}{
		{"docs", "c.txt", osfs.EISDIR},
		{"docs", "docs/sub", osfs.EACCES},
		{"docs", "docs", osfs.EACCES},
		{"/", "r", osfs.EACCES},
		{"c.txt", "/dev/x", osfs.EACCES},
		{"/dev/stdin", "s", osfs.EACCES},
	} {
		if e := f.Rename(tc.src, tc.dst); e != tc.want {
			t.Fatalf("%s -> %s: %v, want %v", tc.src, tc.dst, e, tc.want)
		}
	}
	if b, _ := os.ReadFile(host("c.txt")); string(b) != "c" {
		t.Fatalf("c.txt = %q", b)
	}
	if _, err := os.Stat(host("docs/old.txt")); err != nil {
		t.Fatalf("docs changed: %v", err)
	}
}

func TestRedirectOutAndIn(t *testing.T) {
	f, dir := mount(t, map[string]string{"in.txt": "ab\n", "bin/": ""})
	if out, in := f.Redirects(); out || in {
		t.Fatal("redirected at mount")
	}
	f.Put('z')
	if f.Get() != 0x04 {
		t.Fatal("get without redirect")
	}
	if e := f.RedirectOut("out.txt"); e != osfs.OK {
		t.Fatalf("out: %v", e)
	}
	if e := f.RedirectIn("in.txt"); e != osfs.OK {
		t.Fatalf("in: %v", e)
	}
	if out, in := f.Redirects(); !out || !in {
		t.Fatal("not redirected")
	}
	f.Put('h')
	f.Put(0x0d)
	got := []byte{f.Get(), f.Get(), f.Get(), f.Get(), f.Get()}
	if string(got) != "ab\r\x04\x04" {
		t.Fatalf("input %q", got)
	}
	f.CloseAll()
	if out, in := f.Redirects(); out || in {
		t.Fatal("still redirected after CloseAll")
	}
	if s := readHost(t, dir, "out.txt"); s != "h\n" {
		t.Fatalf("out.txt %q", s)
	}
	if e := f.RedirectIn("nope"); e != osfs.ENOENT {
		t.Fatalf("missing in: %v", e)
	}
	if e := f.RedirectIn("bin"); e != osfs.EISDIR {
		t.Fatalf("dir in: %v", e)
	}
	if e := f.RedirectOut("bin"); e != osfs.EISDIR {
		t.Fatalf("dir out: %v", e)
	}
	if e := f.RedirectOut("no/such/file"); e != osfs.ENOENT {
		t.Fatalf("bad parent: %v", e)
	}
}

func TestRedirectKeepsHandlesFree(t *testing.T) {
	f, _ := mount(t, map[string]string{"in.txt": "a"})
	_ = f.RedirectOut("o.txt")
	_ = f.RedirectIn("in.txt")
	for i := 0; i < osfs.Handles; i++ {
		if _, _, e := f.OpenFile("h.txt", osfs.ModeWrite); e != osfs.OK {
			t.Fatalf("handle %d: %v", i, e)
		}
	}
}

func tempNames(t *testing.T, dir string) []string {
	t.Helper()
	m, err := filepath.Glob(filepath.Join(dir, "go65-pipe-*"))
	if err != nil {
		t.Fatal(err)
	}
	return m
}

func TestPipeStages(t *testing.T) {
	f, dir := mount(t, nil)
	f.TempDir = t.TempDir()
	if e := f.PipeIn(); e != osfs.EBADF {
		t.Fatalf("pipe in with nothing written: %v", e)
	}
	// Stage 1 writes "hi".
	if e := f.PipeOut(); e != osfs.OK {
		t.Fatal(e)
	}
	f.Put('h')
	f.Put('i')
	f.StageDone()
	if n := len(tempNames(t, f.TempDir)); n != 1 {
		t.Fatalf("pipe files after stage 1: %d", n)
	}
	// Stage 2 copies it into a second pipe.
	if e := f.PipeIn(); e != osfs.OK {
		t.Fatal(e)
	}
	_ = f.PipeOut()
	for b := f.Get(); b != 0x04; b = f.Get() {
		f.Put(b)
	}
	f.StageDone()
	if n := len(tempNames(t, f.TempDir)); n != 1 {
		t.Fatalf("pipe files after stage 2: %d", n)
	}
	// Stage 3 writes it to a file in the root.
	_ = f.PipeIn()
	_ = f.RedirectOut("b.txt")
	for b := f.Get(); b != 0x04; b = f.Get() {
		f.Put(b)
	}
	f.StageDone()
	f.CloseAll()
	if s := readHost(t, dir, "b.txt"); s != "hi" {
		t.Fatalf("b.txt %q", s)
	}
	if n := len(tempNames(t, f.TempDir)); n != 0 {
		t.Fatalf("pipe files left: %d", n)
	}
	if n := len(tempNames(t, dir)); n != 0 {
		t.Fatal("pipe file inside the root")
	}
}

func TestCloseAllDropsUnreadPipes(t *testing.T) {
	f, _ := mount(t, nil)
	f.TempDir = t.TempDir()
	_ = f.PipeOut()
	f.Put('x')
	f.StageDone()
	_ = f.PipeOut() // a stage stopped while writing
	f.Put('y')
	f.CloseAll()
	if n := len(tempNames(t, f.TempDir)); n != 0 {
		t.Fatalf("pipe files left: %d", n)
	}
	f.TempDir = filepath.Join(f.TempDir, "missing")
	if e := f.PipeOut(); e != osfs.EIO {
		t.Fatalf("bad temp dir: %v", e)
	}
}

func TestStat(t *testing.T) {
	f, dir := mount(t, map[string]string{"a.txt": "hello", "bin/": ""})
	at := time.Unix(1_700_000_000, 0)
	if err := os.Chtimes(filepath.Join(dir, "a.txt"), at, at); err != nil {
		t.Fatal(err)
	}
	e, errno := f.Stat("a.txt")
	if errno != osfs.OK || e.Dir || e.Size != 5 || e.Mtime != at.Unix() {
		t.Fatalf("a.txt: %+v %v", e, errno)
	}
	if e, errno = f.Stat("bin"); errno != osfs.OK || !e.Dir {
		t.Fatalf("bin: %+v %v", e, errno)
	}
	if _, errno = f.Stat("missing"); errno != osfs.ENOENT {
		t.Fatalf("missing: %v", errno)
	}
	if e, errno = f.Stat("/dev"); errno != osfs.OK || !e.Dir || e.Mtime != 0 {
		t.Fatalf("/dev: %+v %v", e, errno)
	}
	if e, errno = f.Stat("/dev/stdout"); errno != osfs.OK || e.Dir || e.Mtime != 0 {
		t.Fatalf("/dev/stdout: %+v %v", e, errno)
	}
}

func TestTheOutputFileCannotBeRead(t *testing.T) {
	f, dir := mount(t, map[string]string{"a": "x", "all": "old"})
	if err := os.Link(filepath.Join(dir, "all"), filepath.Join(dir, "same")); err != nil {
		t.Fatal(err)
	}
	if e := f.RedirectOut("all"); e != osfs.OK {
		t.Fatal(e)
	}
	for name, want := range map[string]osfs.Errno{"all": osfs.EBUSY, "./all": osfs.EBUSY, "same": osfs.EBUSY, "a": osfs.OK} {
		if _, _, e := f.OpenFile(name, osfs.ModeRead); e != want {
			t.Errorf("%s: %v, want %v", name, e, want)
		}
	}
	f.StageDone()
	if _, _, e := f.OpenFile("all", osfs.ModeRead); e != osfs.OK {
		t.Fatalf("after the stage: %v", e)
	}
}
