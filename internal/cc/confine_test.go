package cc_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cc"
)

// confined writes files under parent and returns parent and a cc65 confined
// to parent/root.
func confined(t *testing.T, files map[string]string) (string, func(cache string) ([]byte, error)) {
	t.Helper()
	parent := t.TempDir()
	for name, body := range files {
		p := filepath.Join(parent, name)
		if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
			t.Fatal(err)
		}
		if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	tc := toolchain(t)
	tc.Root = filepath.Join(parent, "root")
	return parent, func(cache string) ([]byte, error) {
		return tc.CompileCached(filepath.Join(tc.Root, "main.c"), cache)
	}
}

func refused(t *testing.T, image []byte, err error) {
	t.Helper()
	if !errors.Is(err, cc.ErrOutsideRoot) || image != nil {
		t.Fatalf("image=%d bytes err=%v", len(image), err)
	}
	if strings.Contains(err.Error(), "hunter2") {
		t.Fatalf("error quotes the outside file: %v", err)
	}
}

const main0 = "int main(void) { return 0; }\n"

func TestCompileAllowsRootAndSystemHeaders(t *testing.T) {
	_, compile := confined(t, map[string]string{
		"root/main.c":  "#include <stdio.h>\n#include \"sub/a.h\"\nint main(void) { puts(S); return 0; }\n",
		"root/sub/a.h": "#include \"../b.h\"\n",
		"root/b.h":     "#define S \"b\"\n",
	})
	if _, err := compile(t.TempDir()); err != nil {
		t.Fatal(err)
	}
}

func TestCompileRefusesIncludeOutsideRoot(t *testing.T) {
	for name, source := range map[string]string{
		"dot dot": "#include \"../out.h\"\n",
		"angle":   "#include <../../../../../../../../../../../../etc/hosts>\n",
		"macro":   "#define H \"../out.h\"\n#include H\n",
		"nested":  "#include \"sub/a.h\"\n",
		"newline": "#include \"x'\\\n/../../out.h\"\n",
	} {
		t.Run(name, func(t *testing.T) {
			_, compile := confined(t, map[string]string{
				"root/main.c":    source + main0,
				"root/sub/a.h":   "#include \"../../out.h\"\n",
				"root/x'\n/keep": "",
				"root/x'":        "",
				"out.h":          "hunter2 secret;\n",
			})
			image, err := compile(t.TempDir())
			refused(t, image, err)
		})
	}
}

func TestCompileRefusesSymlinksOutOfRoot(t *testing.T) {
	for name, link := range map[string][3]string{
		"header": {"out.h", "root/a.h", "#include \"a.h\"\n" + main0},
		"source": {"out.h", "root/main.c", ""},
		// ".." after a directory link leaves from the link's target.
		"dot dot": {"dir", "root/d", "#include \"d/../out.h\"\n" + main0},
	} {
		t.Run(name, func(t *testing.T) {
			files := map[string]string{"out.h": "hunter2 secret;\n", "dir/keep": "", "root/out.h": ""}
			if link[2] != "" {
				files["root/main.c"] = link[2]
			}
			parent, compile := confined(t, files)
			if err := os.Symlink(filepath.Join(parent, link[0]), filepath.Join(parent, link[1])); err != nil {
				t.Skip("symlinks unavailable")
			}
			image, err := compile(t.TempDir())
			refused(t, image, err)
		})
	}
}

func TestCachedImageIsRefusedOnceAHeaderPointsOutside(t *testing.T) {
	parent, compile := confined(t, map[string]string{
		"root/main.c": "#include \"a.h\"\n" + main0,
		"root/in.h":   "\n",
		"out.h":       "\n",
	})
	old := time.Now().Add(-time.Hour)
	if err := os.Chtimes(filepath.Join(parent, "out.h"), old, old); err != nil {
		t.Fatal(err)
	}
	link := filepath.Join(parent, "root", "a.h")
	if err := os.Symlink("in.h", link); err != nil {
		t.Skip("symlinks unavailable")
	}
	cache := t.TempDir()
	if _, err := compile(cache); err != nil {
		t.Fatal(err)
	}
	if err := os.Remove(link); err != nil {
		t.Fatal(err)
	}
	if err := os.Symlink(filepath.Join(parent, "out.h"), link); err != nil {
		t.Fatal(err)
	}
	image, err := compile(cache)
	refused(t, image, err)
}

func TestExamplesCompileConfined(t *testing.T) {
	root, err := filepath.Abs(filepath.Join("..", "..", "examples"))
	if err != nil {
		t.Fatal(err)
	}
	tc := toolchain(t)
	tc.Root = root
	sources, err := filepath.Glob(filepath.Join(root, "*.c"))
	if err != nil {
		t.Fatal(err)
	}
	bin, err := filepath.Glob(filepath.Join(root, "bin", "*.c"))
	if err != nil {
		t.Fatal(err)
	}
	for _, src := range append(sources, bin...) {
		if _, err := tc.Compile(src); err != nil {
			t.Errorf("%s: %v", src, err)
		}
	}
}
