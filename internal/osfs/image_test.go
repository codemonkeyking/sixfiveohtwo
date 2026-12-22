package osfs_test

import (
	"errors"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

func TestBuildImagePlainAndExtended(t *testing.T) {
	if got := osfs.BuildImage(0x0a00, []byte{1, 2}, 0x0a00, nil); string(got) != "\x00\x0a\x01\x02" {
		t.Fatalf("plain % X", got)
	}
	segs := []assemble.Segment{{N: 0, Bytes: []byte{7}}, {N: 3, Bytes: []byte{8, 9}}}
	want := "\xff\xff\x00\x0a\x02\x00\x01\x0a\x01\x02\x02\x00\x01\x00\x07\x03\x02\x00\x08\x09"
	if got := osfs.BuildImage(0x0a00, []byte{1, 2}, 0x0a01, segs); string(got) != want {
		t.Fatalf("extended % X", got)
	}
	if got := osfs.BuildImage(0x0a00, []byte{1}, 0x0a00, segs); got[0] != 0xff {
		t.Fatalf("segments need the extended form: % X", got)
	}
}

// readAll reads the file at p through the handle API, as the file device does.
func readAll(t *testing.T, f *osfs.FS, p string) []byte {
	t.Helper()
	h, entry, e := f.OpenFile(p, osfs.ModeRead)
	if e != osfs.OK {
		t.Fatalf("open %s: %v", p, e)
	}
	var out []byte
	buf := make([]byte, osfs.BlockSize)
	for {
		n, e := f.Read(h, buf)
		if e != osfs.OK || n == 0 {
			break
		}
		out = append(out, buf[:n]...)
	}
	if int(entry.Size) != len(out) {
		t.Fatalf("%s: size %d, read %d", p, entry.Size, len(out))
	}
	f.CloseHandle(h)
	return out
}

func TestNativeLoadStagesASourceAsDevImage(t *testing.T) {
	f, _ := mount(t, map[string]string{
		"hi.asm": "* = $0A00\n  LDA #1\n  RTS\n",
		"ov.asm": "* = $0A00\n  RTS\n.overlay 1\n  NOP\n",
	})
	f.NativeLoad = true
	c := cpu.New()
	before := c.Memory
	if _, e, msg := f.Exec(c, "/hi.asm"); e != osfs.EIMAGE || msg != osfs.ImageStage {
		t.Fatalf("%v %q", e, msg)
	}
	if c.Memory != before {
		t.Fatal("Exec wrote memory")
	}
	if got := readAll(t, f, osfs.ImageStage); string(got) != "\x00\x0a\xa9\x01\x60" {
		t.Fatalf("image % X", got)
	}
	if _, e, msg := f.Load(c, "/ov.asm"); e != osfs.EIMAGE || msg != osfs.ImageStage {
		t.Fatalf("%v %q", e, msg)
	}
	if got := readAll(t, f, osfs.ImageStage); string(got) != "\xff\xff\x00\x0a\x01\x00\x00\x0a\x60\x01\x01\x01\x00\xea" {
		t.Fatalf("overlay image % X", got)
	}
}

func TestNativeLoadNamesABinaryByPath(t *testing.T) {
	f, _ := mount(t, map[string]string{"bin/x": "\x00\x0a\x60"})
	f.NativeLoad = true
	if _, e, msg := f.Exec(cpu.New(), "x"); e != osfs.EIMAGE || msg != "/bin/x" {
		t.Fatalf("%v %q", e, msg)
	}
}

func TestNativeLoadStagesCompiledC(t *testing.T) {
	f, _ := mount(t, map[string]string{"a.c": "int main(void){return 0;}"})
	f.NativeLoad = true
	if _, e, msg := f.Load(cpu.New(), "/a.c"); e != osfs.ENOEXEC || msg != "no C compiler" {
		t.Fatalf("%v %q", e, msg)
	}
	var asked string
	f.Compile = fakeCompiler([]byte{0x00, 0x0a, 0x60}, nil, &asked)
	if _, e, msg := f.Load(cpu.New(), "/a.c"); e != osfs.EIMAGE || msg != osfs.ImageStage {
		t.Fatalf("%v %q", e, msg)
	}
	if got := readAll(t, f, osfs.ImageStage); string(got) != "\x00\x0a\x60" {
		t.Fatalf("image % X", got)
	}
	f.Compile = fakeCompiler(nil, errors.New("boom"), &asked)
	if _, e, msg := f.Load(cpu.New(), "/a.c"); e != osfs.ENOEXEC || msg != "boom" {
		t.Fatalf("%v %q", e, msg)
	}
}

func TestNativeLoadReportsHostBuildErrors(t *testing.T) {
	f, _ := mount(t, map[string]string{
		"bad.asm": "* = $0A00\n  BOGUS\n",
		"fw.asm":  "* = $F000\n  RTS\n",
		"os.asm":  "* = $0200\n  RTS\n",
		"nil.asm": "; nothing\n",
	})
	f.NativeLoad = true
	for name, want := range map[string]string{
		"/fw.asm":  "writes firmware at $F000",
		"/os.asm":  "writes OS memory at $0200",
		"/nil.asm": "not an executable",
	} {
		if _, e, msg := f.Load(cpu.New(), name); e != osfs.ENOEXEC || msg != want {
			t.Fatalf("%s: %v %q", name, e, msg)
		}
	}
	if _, e, _ := f.Load(cpu.New(), "/bad.asm"); e != osfs.ENOEXEC {
		t.Fatalf("bad: %v", e)
	}
}

func TestDevImageIsReadOnlyAndHidden(t *testing.T) {
	f, _ := mount(t, nil)
	if _, _, e := f.OpenFile("/dev/image", osfs.ModeWrite); e != osfs.EACCES {
		t.Fatalf("write: %v", e)
	}
	if got := readAll(t, f, "/dev/image"); len(got) != 0 {
		t.Fatalf("empty store reads % X", got)
	}
	h, _, _ := f.OpenFile("/dev", osfs.ModeRead)
	for {
		e, ok, _ := f.ReadDir(h)
		if !ok {
			break
		}
		if e.Name == "image" {
			t.Fatal("image is listed in /dev")
		}
	}
}
