package osfs_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// tools are the /bin images native mode needs for an assembly source.
const image = "\x00\x0a\x60"

var tools = map[string]string{"bin/run": image, "bin/cc": image, "bin/asm": image}

func withTools(files map[string]string, more ...string) map[string]string {
	out := map[string]string{}
	for k, v := range tools {
		out[k] = v
	}
	for _, m := range more {
		out[m] = image
	}
	for k, v := range files {
		out[k] = v
	}
	return out
}

func TestNativeExecHandsBackASource(t *testing.T) {
	f, _ := mount(t, withTools(map[string]string{"bin/hi.asm": "* = $0B00\n  RTS\n", "a/b.asm": "RTS\n"}))
	f.NativeBuild = true
	c := cpu.New()
	if _, e, msg := f.Exec(c, "hi"); e != osfs.EBUILD || msg != "/bin/hi.asm" {
		t.Fatalf("hi: e=%v msg=%q", e, msg)
	}
	if _, e, msg := f.Exec(c, "a/b.asm"); e != osfs.EBUILD || msg != "/a/b.asm" {
		t.Fatalf("path: e=%v msg=%q", e, msg)
	}
	if c.Memory[0x0B00] != 0 {
		t.Fatal("native mode assembled on the host")
	}
}

func TestNativeExecCNeedsCppAndMcc(t *testing.T) {
	f, _ := mount(t, withTools(map[string]string{"bin/hi.c": "int main(void){return 0;}"}))
	f.NativeBuild = true
	f.Compile = fakeCompiler([]byte{0x00, 0x0a, 0x60}, nil, new(string))
	c := cpu.New()
	if _, e, msg := f.Exec(c, "hi"); e != osfs.OK || msg != "" {
		t.Fatalf("without cpp and mcc: e=%v msg=%q", e, msg)
	}
	g, _ := mount(t, withTools(map[string]string{"bin/hi.c": "x"}, "bin/cpp", "bin/mcc"))
	g.NativeBuild = true
	if _, e, msg := g.Exec(cpu.New(), "hi"); e != osfs.EBUILD || msg != "/bin/hi.c" {
		t.Fatalf("with tools: e=%v msg=%q", e, msg)
	}
}

func TestNativeExecFallsBackWithoutTools(t *testing.T) {
	f, _ := mount(t, map[string]string{"bin/hi.asm": "* = $0B00\n  RTS\n", "bin/asm": image})
	f.NativeBuild = true
	c := cpu.New()
	entry, e, _ := f.Exec(c, "hi")
	if e != osfs.OK || entry != 0x0B00 {
		t.Fatalf("entry=%04X e=%v", entry, e)
	}
}

func TestNativeExecLoadsBinariesAndKeepsMisses(t *testing.T) {
	f, _ := mount(t, withTools(map[string]string{"bin/hi": "\x00\x0b\x60", "bin/hi.asm": "RTS\n"}))
	f.NativeBuild = true
	c := cpu.New()
	if entry, e, _ := f.Exec(c, "hi"); e != osfs.OK || entry != 0x0B00 {
		t.Fatalf("binary: entry=%04X e=%v", entry, e)
	}
	if _, e, msg := f.Exec(c, "nope"); e != osfs.ENOENT || msg != "" {
		t.Fatalf("miss: e=%v msg=%q", e, msg)
	}
	if _, e, _ := f.Exec(c, "bin/asm"); e == osfs.EBUILD {
		t.Fatal("a tool image was handed back")
	}
}

func TestHostModeIgnoresNativeTools(t *testing.T) {
	f, _ := mount(t, withTools(map[string]string{"bin/hi.asm": "* = $0B00\n  RTS\n"}))
	entry, e, _ := f.Exec(cpu.New(), "hi")
	if e != osfs.OK || entry != 0x0B00 {
		t.Fatalf("entry=%04X e=%v", entry, e)
	}
}

func TestLoadStaysOnTheHost(t *testing.T) {
	f, _ := mount(t, withTools(map[string]string{"x.asm": "* = $0B00\n  RTS\n"}))
	f.NativeBuild = true
	if entry, e, _ := f.Load(cpu.New(), "x.asm"); e != osfs.OK || entry != 0x0B00 {
		t.Fatalf("entry=%04X e=%v", entry, e)
	}
}

func TestNativeExecNeedsLoadableTools(t *testing.T) {
	for _, bad := range []string{"\x00\xd0\xea", "\x00\x0a", "\xff\x00\x60", "\x00\xf0"} {
		g, _ := mount(t, withTools(map[string]string{"bin/hi.asm": "* = $0B00\n  RTS\n", "bin/run": bad}))
		g.NativeBuild = true
		if _, e, _ := g.Exec(cpu.New(), "hi"); e == osfs.EBUILD {
			t.Fatalf("run image %q counted as installed", bad)
		}
	}
	good, _ := mount(t, withTools(map[string]string{"bin/hi.asm": "x", "bin/run": "\x00\x0a\x60"}))
	good.NativeBuild = true
	if _, e, _ := good.Exec(cpu.New(), "hi"); e != osfs.EBUILD {
		t.Fatalf("loadable image: e=%v", e)
	}
}

// The startup screen is built by the host, as the shell is (ADR 0129).
func TestNativeExecBuildsTheStartupScreenOnTheHost(t *testing.T) {
	src := "* = $0B00\n  RTS\n"
	f, _ := mount(t, withTools(map[string]string{"bin/splash.asm": src, "bin/hi.asm": src, "splash.asm": src}))
	f.NativeBuild = true
	for _, name := range []string{"splash", "/bin/splash.asm"} {
		if entry, e, _ := f.Exec(cpu.New(), name); e != osfs.OK || entry != 0x0B00 {
			t.Errorf("%s: entry=%04X e=%v", name, entry, e)
		}
	}
	for _, name := range []string{"hi", "/splash.asm"} {
		if _, e, _ := f.Exec(cpu.New(), name); e != osfs.EBUILD {
			t.Errorf("%s: e=%v", name, e)
		}
	}
}
