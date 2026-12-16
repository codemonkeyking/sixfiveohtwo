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
	src := "* = $0800\n.include \"" + include + "\"\n  RTS\n"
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
