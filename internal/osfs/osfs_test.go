package osfs_test

import (
	"errors"
	"io/fs"
	"os"
	"path/filepath"
	"strings"
	"syscall"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func mount(t *testing.T, files map[string]string) (*osfs.FS, string) {
	t.Helper()
	dir := t.TempDir()
	for name, body := range files {
		p := filepath.Join(dir, name)
		if strings.HasSuffix(name, "/") {
			if err := os.MkdirAll(p, 0o755); err != nil {
				t.Fatal(err)
			}
			continue
		}
		if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	f, err := osfs.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = f.Close() })
	return f, dir
}

func TestOpenRejectsMissingAndFile(t *testing.T) {
	if _, err := osfs.Open(filepath.Join(t.TempDir(), "nope")); err == nil {
		t.Fatal("missing dir mounted")
	}
	file := filepath.Join(t.TempDir(), "f")
	if err := os.WriteFile(file, nil, 0o644); err != nil {
		t.Fatal(err)
	}
	if _, err := osfs.Open(file); err == nil || !strings.Contains(err.Error(), "not a directory") {
		t.Fatalf("err %v", err)
	}
}

func TestResolveStaysInsideRoot(t *testing.T) {
	f, _ := mount(t, map[string]string{"bin/": ""})
	if got := f.Resolve("../../.."); got != "/" {
		t.Fatalf("%q", got)
	}
	if e := f.Chdir("bin"); e != osfs.OK || f.Cwd() != "/bin" {
		t.Fatalf("%v %q", e, f.Cwd())
	}
	if got := f.Resolve("../x/./y"); got != "/x/y" {
		t.Fatalf("%q", got)
	}
	if e := f.Chdir("../../.."); e != osfs.OK || f.Cwd() != "/" {
		t.Fatalf("%v %q", e, f.Cwd())
	}
}

func TestSymlinkEscapeRefused(t *testing.T) {
	f, dir := mount(t, nil)
	outside := filepath.Join(t.TempDir(), "secret")
	if err := os.WriteFile(outside, []byte("x"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink(outside, filepath.Join(dir, "out")); err != nil {
		t.Skip(err)
	}
	if _, _, e := f.OpenFile("out", osfs.ModeRead); e == osfs.OK {
		t.Fatal("read through an escaping symlink")
	}
	if e := f.Chdir("out"); e == osfs.OK {
		t.Fatal("chdir through an escaping symlink")
	}
}

func TestReadBlocksAndEnd(t *testing.T) {
	f, _ := mount(t, map[string]string{"big": strings.Repeat("a", 300)})
	h, entry, e := f.OpenFile("big", osfs.ModeRead)
	if e != osfs.OK || entry.Size != 300 || entry.Dir {
		t.Fatalf("%v %+v", e, entry)
	}
	buf := make([]byte, 256)
	var counts []int
	for range 3 {
		n, e := f.Read(h, buf)
		if e != osfs.OK {
			t.Fatal(e)
		}
		counts = append(counts, n)
	}
	if counts[0] != 256 || counts[1] != 44 || counts[2] != 0 {
		t.Fatalf("%v", counts)
	}
	if e := f.CloseHandle(h); e != osfs.OK {
		t.Fatal(e)
	}
	if _, e := f.Read(h, buf); e != osfs.EBADF {
		t.Fatalf("closed read %v", e)
	}
}

func TestWriteAppendAndHandleLimit(t *testing.T) {
	f, dir := mount(t, nil)
	h, _, e := f.OpenFile("n.txt", osfs.ModeWrite)
	if e != osfs.OK {
		t.Fatal(e)
	}
	if e := f.Write(h, []byte("hello\n")); e != osfs.OK {
		t.Fatal(e)
	}
	f.CloseAll()
	h, entry, e := f.OpenFile("n.txt", osfs.ModeAppend)
	if e != osfs.OK || entry.Size != 6 {
		t.Fatalf("%v %+v", e, entry)
	}
	_ = f.Write(h, []byte("x"))
	f.CloseAll()
	got, _ := os.ReadFile(filepath.Join(dir, "n.txt"))
	if string(got) != "hello\nx" {
		t.Fatalf("%q", got)
	}
	for i := range osfs.Handles {
		if _, _, e := f.OpenFile("n.txt", osfs.ModeRead); e != osfs.OK {
			t.Fatalf("open %d: %v", i, e)
		}
	}
	if _, _, e := f.OpenFile("n.txt", osfs.ModeRead); e != osfs.EMFILE {
		t.Fatalf("fifth open %v", e)
	}
	if _, _, e := f.OpenFile("n.txt", 9); e != osfs.EMFILE {
		t.Fatalf("bad mode with no slot %v", e)
	}
	f.CloseAll()
	if _, _, e := f.OpenFile("n.txt", 9); e != osfs.EINVAL {
		t.Fatalf("bad mode %v", e)
	}
	if e := f.Write(0, []byte("x")); e != osfs.EBADF {
		t.Fatalf("closed write %v", e)
	}
}

func TestReadDirOrderAndErrors(t *testing.T) {
	f, _ := mount(t, map[string]string{"b.txt": "12345", "a/": ""})
	h, entry, e := f.OpenFile(".", osfs.ModeRead)
	if e != osfs.OK || !entry.Dir {
		t.Fatalf("%v %+v", e, entry)
	}
	var names []string
	for {
		entry, ok, e := f.ReadDir(h)
		if e != osfs.OK {
			t.Fatal(e)
		}
		if !ok {
			break
		}
		names = append(names, entry.Name)
		if entry.Name == "a" && !entry.Dir || entry.Name == "b.txt" && entry.Size != 5 {
			t.Fatalf("%+v", entry)
		}
	}
	if strings.Join(names, ",") != "a,b.txt" {
		t.Fatalf("%v", names)
	}
	buf := make([]byte, 4)
	if _, e := f.Read(h, buf); e != osfs.EISDIR {
		t.Fatalf("read dir %v", e)
	}
	if e := f.Write(h, buf); e != osfs.EISDIR {
		t.Fatalf("write dir %v", e)
	}
	file, _, _ := f.OpenFile("b.txt", osfs.ModeRead)
	if _, _, e := f.ReadDir(file); e != osfs.ENOTDIR {
		t.Fatalf("readdir file %v", e)
	}
	if _, _, e := f.ReadDir(3); e != osfs.EBADF {
		t.Fatalf("readdir closed %v", e)
	}
	if _, _, e := f.OpenFile("a", osfs.ModeWrite); e != osfs.EISDIR {
		t.Fatalf("write a dir %v", e)
	}
	if _, _, e := f.OpenFile("nope", osfs.ModeRead); e != osfs.ENOENT {
		t.Fatalf("missing %v", e)
	}
}

func TestChdirAndMkdir(t *testing.T) {
	f, _ := mount(t, map[string]string{"a.txt": "x"})
	if e := f.Chdir("a.txt"); e != osfs.ENOTDIR || f.Cwd() != "/" {
		t.Fatalf("%v %q", e, f.Cwd())
	}
	if e := f.Chdir("nope"); e != osfs.ENOENT {
		t.Fatalf("%v", e)
	}
	if e := f.Mkdir("src"); e != osfs.OK {
		t.Fatal(e)
	}
	if e := f.Mkdir("src"); e != osfs.EEXIST {
		t.Fatalf("again %v", e)
	}
	if e := f.Mkdir("/"); e != osfs.EEXIST {
		t.Fatalf("root %v", e)
	}
	if e := f.Mkdir("x/y"); e != osfs.ENOENT {
		t.Fatalf("no parent %v", e)
	}
	if e := f.Mkdir("a.txt/y"); e != osfs.ENOTDIR && e != osfs.ENOENT {
		t.Fatalf("under file %v", e)
	}
}

func TestExecBinaryAndAsm(t *testing.T) {
	f, _ := mount(t, map[string]string{
		"bin/hi":      string([]byte{0x00, 0xb0, 0xa9, 0x07, 0x60}),
		"bin/hi.asm":  "* = $A000\nRTS\n",
		"bin/as.asm":  "* = $A100\nLDA #1\nRTS\n",
		"bin/rom.asm": "* = $F000\nRTS\n",
		"bin/bad.asm": "* = $A000\nLDQ #1\n",
		"bin/romb":    string([]byte{0xff, 0xcf, 1, 2}),
		"bin/tiny":    string([]byte{0x00}),
		"bin/dir/":    "",
	})
	c := cpu.New()
	entry, e, _ := f.Exec(c, "hi")
	if e != osfs.OK || entry != 0xb000 || c.Memory[0xb000] != 0xa9 || c.Memory[0xa000] != 0 {
		t.Fatalf("binary %v $%04X", e, entry)
	}
	entry, e, _ = f.Exec(c, "as")
	if e != osfs.OK || entry != 0xa100 || c.Memory[0xa100] != 0xa9 {
		t.Fatalf("asm %v $%04X", e, entry)
	}
	if _, e, msg := f.Exec(c, "rom"); e != osfs.ENOEXEC || msg != "writes firmware at $F000" || c.Memory[0xf000] != 0 {
		t.Fatalf("rom %v %q", e, msg)
	}
	if _, e, msg := f.Exec(c, "romb"); e != osfs.ENOEXEC || msg != "writes firmware at $D000" {
		t.Fatalf("romb %v %q", e, msg)
	}
	if _, e, msg := f.Exec(c, "bad"); e != osfs.ENOEXEC || !strings.Contains(msg, "LDQ") {
		t.Fatalf("bad %v %q", e, msg)
	}
	if _, e, _ := f.Exec(c, "tiny"); e != osfs.ENOEXEC {
		t.Fatalf("tiny %v", e)
	}
	for _, name := range []string{"nope", "dir", ""} {
		if _, e, _ := f.Exec(c, name); e != osfs.ENOENT {
			t.Fatalf("%q %v", name, e)
		}
	}
}

func TestErrnoMapping(t *testing.T) {
	cases := []struct {
		err  error
		want osfs.Errno
	}{
		{nil, osfs.OK},
		{fs.ErrNotExist, osfs.ENOENT},
		{fs.ErrExist, osfs.EEXIST},
		{syscall.ENOTDIR, osfs.ENOTDIR},
		{syscall.EISDIR, osfs.EISDIR},
		{fs.ErrPermission, osfs.EACCES},
		{errors.New("path escapes from parent"), osfs.EACCES},
		{errors.New("disk on fire"), osfs.EIO},
	}
	for _, tc := range cases {
		if got := osfs.ErrnoOf(tc.err); got != tc.want {
			t.Fatalf("%v: %v want %v", tc.err, got, tc.want)
		}
	}
}

func TestListFollowsInsideSymlink(t *testing.T) {
	f, dir := mount(t, map[string]string{"real/": "", "real/x": "abc"})
	if err := os.Symlink("real", filepath.Join(dir, "link")); err != nil {
		t.Skip(err)
	}
	if err := os.Symlink("real/x", filepath.Join(dir, "flink")); err != nil {
		t.Skip(err)
	}
	h, _, e := f.OpenFile("/", osfs.ModeRead)
	if e != osfs.OK {
		t.Fatal(e)
	}
	got := map[string]osfs.Entry{}
	for {
		entry, ok, _ := f.ReadDir(h)
		if !ok {
			break
		}
		got[entry.Name] = entry
	}
	if !got["link"].Dir || got["link"].Size != 0 || got["flink"].Dir || got["flink"].Size != 3 {
		t.Fatalf("%+v", got)
	}
}

func TestExecByPath(t *testing.T) {
	inc, err := filepath.Abs("../../include/kernal.asm")
	if err != nil {
		t.Fatal(err)
	}
	f, dir := mount(t, map[string]string{
		"games/hi.asm":    ".include \"defs.asm\"\n* = $A100\nLDA #VALUE\nJSR KCOUT\nRTS\n",
		"tools/echo":      string([]byte{0x00, 0xb0, 0x60, 0xea}),
		"tools/echo.asm":  "* = $A000\nRTS\n",
		"bad.asm":         "* = $F000\nRTS\n",
		"badbin":          string([]byte{0x00, 0xf0, 0x60}),
		"hi.asm":          "* = $A000\nRTS\n",
		"bin/b.asm":       "* = $A200\nRTS\n",
		"games/notes.txt": "x",
	})
	f.IncludeDir = filepath.Dir(inc)
	relInc, err := filepath.Rel(filepath.Join(dir, "games"), inc)
	if err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "games", "defs.asm"), []byte(".include \""+filepath.ToSlash(relInc)+"\"\nVALUE = $48\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if e := f.Chdir("games"); e != osfs.OK {
		t.Fatal(e)
	}
	entry, e, msg := f.Exec(c, "./hi.asm")
	if e != osfs.OK || entry != 0xa100 || c.Memory[0xa101] != 0x48 {
		t.Fatalf("relative asm %v %q $%04X", e, msg, entry)
	}
	entry, e, _ = f.Exec(c, "/tools/echo")
	if e != osfs.OK || entry != 0xb000 || c.Memory[0xb000] != 0x60 {
		t.Fatalf("absolute binary %v $%04X", e, entry)
	}
	cases := []struct {
		name string
		e    osfs.Errno
		msg  string
	}{
		{"x/hi", osfs.ENOENT, "No such file or directory"},
		{"../bin", osfs.EISDIR, "Is a directory"},
		{"./notes.txt/x", osfs.ENOTDIR, "Not a directory"},
		{"../bad.asm", osfs.ENOEXEC, "writes firmware at $F000"},
		{"/badbin", osfs.ENOEXEC, "writes firmware at $F000"},
		{"hi.asm", osfs.ENOENT, ""},
	}
	if entry, e, _ := f.Exec(c, "b.asm"); e != osfs.OK || entry != 0xa200 || c.Memory[0xa200] != 0x60 {
		t.Fatalf("bin source by full name %v $%04X", e, entry)
	}
	for _, tc := range cases {
		if _, e, msg := f.Exec(c, tc.name); e != tc.e || msg != tc.msg {
			t.Fatalf("%s: %v %q", tc.name, e, msg)
		}
	}
	if c.Memory[0xf000] != 0 {
		t.Fatal("firmware range written")
	}
}

func TestErrnoMessage(t *testing.T) {
	for e, want := range map[osfs.Errno]string{
		osfs.ENOENT: "No such file or directory", osfs.ENOTDIR: "Not a directory", osfs.EISDIR: "Is a directory",
		osfs.EACCES: "Permission denied", osfs.EMFILE: "Too many open files", osfs.EIO: "I/O error",
	} {
		if got := e.Message(); got != want {
			t.Fatalf("%d: %q", e, got)
		}
	}
}

func TestLoadIsAlwaysAPath(t *testing.T) {
	f, _ := mount(t, map[string]string{"hi.asm": "* = $A100\nRTS\n", "bin/x.asm": "* = $A000\nRTS\n"})
	c := cpu.New()
	if entry, e, _ := f.Load(c, "hi.asm"); e != osfs.OK || entry != 0xa100 {
		t.Fatalf("hi.asm %v $%04X", e, entry)
	}
	for _, name := range []string{"x.asm", ""} {
		if _, e, msg := f.Load(c, name); e != osfs.ENOENT || msg != "No such file or directory" {
			t.Fatalf("%q: %v %q", name, e, msg)
		}
	}
}
