package cc_test

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

// tools holds the cc65 builds of cpp, mcc and asm, made once.
var tools struct {
	sync.Once
	images map[string][]byte
	err    error
}

// native builds a C file inside the machine with cpp, mcc and asm, as cc does,
// and returns the load image. The headers beside it and examples/src come along.
func native(t *testing.T, src string) []byte {
	t.Helper()
	w := workshop(t, src)
	for _, line := range []string{"cpp bin/prog.c > prog.i", "mcc prog.i", "asm prog.asm"} {
		w.host.Type(line)
	}
	return w.image(t)
}

// shop is a machine at the shell prompt with the tools in /bin and a source in
// /bin/prog.c.
type shop struct {
	root string
	fs   *osfs.FS
	m    *computer.Computer
	host *monitor.Host
	out  *bytes.Buffer
}

// enter types a line and returns what the machine prints for it.
func (w *shop) enter(line string) string {
	start := w.out.Len()
	w.host.Type(line)
	return w.out.String()[start:]
}

// image returns the program that asm wrote.
func (w *shop) image(t *testing.T) []byte {
	t.Helper()
	b, err := os.ReadFile(filepath.Join(w.root, "prog"))
	if err != nil {
		t.Fatalf("no program:\n%s", strings.TrimSpace(w.out.String()))
	}
	return b
}

func workshop(t *testing.T, src string) *shop {
	t.Helper()
	chain := toolchain(t)
	tools.Do(func() {
		tools.images = map[string][]byte{}
		for _, name := range []string{"cpp", "mcc", "asm"} {
			path, err := filepath.Abs(filepath.Join("..", "..", "examples", "bin", name+".c"))
			if err == nil {
				tools.images[name], err = chain.Compile(path)
			}
			if err != nil {
				tools.err = err
				return
			}
		}
	})
	if tools.err != nil {
		t.Fatal(tools.err)
	}
	root := t.TempDir()
	testroot.Install(t, root)
	put := func(name string, body []byte) {
		t.Helper()
		p := filepath.Join(root, name)
		if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(p, body, 0o644); err != nil {
			t.Fatal(err)
		}
	}
	for name, image := range tools.images {
		put(filepath.Join("bin", name), image)
	}
	copyAll := func(pattern, dir string) {
		t.Helper()
		found, err := filepath.Glob(pattern)
		if err != nil {
			t.Fatal(err)
		}
		for _, f := range found {
			b, err := os.ReadFile(f)
			if err != nil {
				t.Fatal(err)
			}
			put(filepath.Join(dir, filepath.Base(f)), b)
		}
	}
	copyAll(filepath.Join("..", "..", "examples", "lib", "mcc", "*"), filepath.Join("lib", "mcc"))
	copyAll(filepath.Join(filepath.Dir(src), "*.h"), "bin")
	copyAll(filepath.Join("..", "..", "examples", "lib", "xmas", "*.h"), filepath.Join("lib", "xmas"))
	for _, dir := range []string{"asm", "cc", "mcc"} {
		copyAll(filepath.Join("..", "..", "examples", "src", dir, "*.c"), filepath.Join("src", dir))
	}
	body, err := os.ReadFile(src)
	if err != nil {
		t.Fatal(err)
	}
	put(filepath.Join("bin", "prog.c"), body)

	fsys, err := osfs.Open(root)
	if err != nil {
		t.Fatal(err)
	}
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	host := monitor.Attach(m.CPU, &out, monitor.WithFS(fsys), monitor.WithStart(monitor.Shell), monitor.WithBanks(m.Bank), monitor.WithPort(m))
	host.Keys("")
	return &shop{root: root, fs: fsys, m: m, host: host, out: &out}
}

// bothBuilds runs test on a C file built by cc65 and built inside the machine.
func bothBuilds(t *testing.T, test func(t *testing.T, image []byte), path ...string) {
	t.Helper()
	src, err := filepath.Abs(filepath.Join(path...))
	if err != nil {
		t.Fatal(err)
	}
	t.Run("cc65", func(t *testing.T) {
		image, err := toolchain(t).Compile(src)
		if err != nil {
			t.Fatal(err)
		}
		test(t, image)
	})
	t.Run("mcc", func(t *testing.T) {
		t.Parallel()
		test(t, native(t, src))
	})
}

// Every program that includes <go65.h> holds all of go65.asm, so it stays small.
func TestBindingsAreSmall(t *testing.T) {
	size := func(include string) int {
		t.Helper()
		return len(native(t, source(t, "size.c", include+"int main(void) { return 0; }\n")))
	}
	got := size("#include <go65.h>\n") - size("")
	t.Logf("%d bytes", got)
	if got < 1 || got > 1500 {
		t.Fatalf("go65.asm is %d bytes, want at most 1500", got)
	}
}
