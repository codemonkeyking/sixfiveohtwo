package osfs_test

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// includeFixture is parent/{root/,sys/,outside.inc}; sys holds sys.inc.
func includeFixture(t *testing.T) (parent string, fsys *osfs.FS) {
	t.Helper()
	parent = t.TempDir()
	for _, d := range []string{"root", "sys"} {
		if err := os.Mkdir(filepath.Join(parent, d), 0o755); err != nil {
			t.Fatal(err)
		}
	}
	write := func(name, body string) {
		if err := os.WriteFile(filepath.Join(parent, name), []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	write("outside.inc", "OUTS = 1\n")
	write("sys/sys.inc", "SYSV = 2\n")
	write("root/local.inc", "LOCV = 3\n")
	f, err := osfs.Open(filepath.Join(parent, "root"))
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = f.Close() })
	f.IncludeDir = filepath.Join(parent, "sys")
	return parent, f
}

func loadAsm(t *testing.T, parent string, fsys *osfs.FS, include string) osfs.Errno {
	t.Helper()
	src := "* = $0A00\n.include \"" + include + "\"\n  RTS\n"
	if err := os.WriteFile(filepath.Join(parent, "root", "prog.asm"), []byte(src), 0o644); err != nil {
		t.Fatal(err)
	}
	_, e, _ := fsys.Load(cpu.New(), "/prog.asm")
	return e
}

func TestIncludeInsideRootAndSystemDirAllowed(t *testing.T) {
	parent, fsys := includeFixture(t)
	if e := loadAsm(t, parent, fsys, "local.inc"); e != osfs.OK {
		t.Fatalf("local include refused: %v", e)
	}
	if e := loadAsm(t, parent, fsys, "../sys/sys.inc"); e != osfs.OK {
		t.Fatalf("system include refused: %v", e)
	}
}

func TestIncludeCannotLeaveRoot(t *testing.T) {
	parent, fsys := includeFixture(t)
	for _, inc := range []string{"../outside.inc", filepath.Join(parent, "outside.inc")} {
		if e := loadAsm(t, parent, fsys, inc); e == osfs.OK {
			t.Fatalf("include %q outside the root and the system directory was accepted", inc)
		}
	}
}

func TestIncludeThroughSymlinkCannotLeaveRoot(t *testing.T) {
	parent, fsys := includeFixture(t)
	if err := os.Symlink(filepath.Join(parent, "outside.inc"), filepath.Join(parent, "root", "link.inc")); err != nil {
		t.Skip("symlinks unavailable")
	}
	if e := loadAsm(t, parent, fsys, "link.inc"); e == osfs.OK {
		t.Fatal("include through a symlink out of the root was accepted")
	}
}

func TestIncludeWithoutSystemDirStaysInRoot(t *testing.T) {
	parent, fsys := includeFixture(t)
	fsys.IncludeDir = ""
	if e := loadAsm(t, parent, fsys, "../sys/sys.inc"); e == osfs.OK {
		t.Fatal("system include accepted with no system directory")
	}
}

func TestIncludeFromTheRoot(t *testing.T) {
	parent, fsys := includeFixture(t)
	if err := os.MkdirAll(filepath.Join(parent, "root", "lib"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.MkdirAll(filepath.Join(parent, "root", "a", "b"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(parent, "root", "lib", "hi.inc"), []byte("HIVAL = $41\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	src := "* = $0A00\n.include \"/lib/hi.inc\"\n  LDA #HIVAL\n  RTS\n"
	if err := os.WriteFile(filepath.Join(parent, "root", "a", "b", "run.asm"), []byte(src), 0o644); err != nil {
		t.Fatal(err)
	}
	c := cpu.New()
	if _, e, msg := fsys.Load(c, "/a/b/run.asm"); e != osfs.OK || c.Memory[0x0A01] != 0x41 {
		t.Fatalf("root include %v %q $%02X", e, msg, c.Memory[0x0A01])
	}
}

func TestRootIncludeCannotLeaveRoot(t *testing.T) {
	parent, fsys := includeFixture(t)
	for _, inc := range []string{"/../outside.inc", "/a/../../outside.inc", "/nosuch.inc"} {
		if e := loadAsm(t, parent, fsys, inc); e == osfs.OK {
			t.Fatalf("root include %q was accepted", inc)
		}
	}
	// "/.." is "/", so this names root/outside.inc, which does not exist.
	if _, err := os.Stat(filepath.Join(parent, "root", "outside.inc")); err == nil {
		t.Fatal("fixture has root/outside.inc")
	}
}

// A program in the root reads the system includes as /include/name, where
// ../include/name from the root lands, unless the root has its own (ADR 0096).
func TestSystemIncludeReadableAsSlashInclude(t *testing.T) {
	parent, fsys := includeFixture(t)
	if err := os.MkdirAll(filepath.Join(parent, "sys", "sub"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(parent, "sys", "own.inc"), []byte("SYS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	read := func(p string) (string, osfs.Errno) {
		h, _, e := fsys.OpenFile(p, osfs.ModeRead)
		if e != osfs.OK {
			return "", e
		}
		defer fsys.CloseHandle(h)
		buf := make([]byte, osfs.BlockSize)
		n, e := fsys.Read(h, buf)
		return string(buf[:n]), e
	}
	for _, p := range []string{"/include/sys.inc", "../include/sys.inc", "/bin/../../include/sys.inc"} {
		if got, e := read(p); e != osfs.OK || got != "SYSV = 2\n" {
			t.Errorf("read %s = %q, %v", p, got, e)
		}
	}
	if err := os.MkdirAll(filepath.Join(parent, "root", "include"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(parent, "root", "include", "own.inc"), []byte("ROOT\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if got, e := read("/include/own.inc"); e != osfs.OK || got != "ROOT\n" {
		t.Errorf("the root's own file lost: %q, %v", got, e)
	}
	for _, p := range []string{"/include/nope.inc", "/include/sub", "/include/../outside.inc", "/include/"} {
		if _, e := read(p); e == osfs.OK {
			t.Errorf("read %s succeeded", p)
		}
	}
	fsys.IncludeDir = ""
	if _, e := read("/include/sys.inc"); e == osfs.OK {
		t.Error("read without IncludeDir succeeded")
	}
}
