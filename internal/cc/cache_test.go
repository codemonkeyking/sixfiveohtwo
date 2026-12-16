package cc_test

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cc"
)

var marker = []byte("cached image")

// cacheFile returns the one saved image in dir.
func cacheFile(t *testing.T, dir string) string {
	t.Helper()
	files, err := filepath.Glob(filepath.Join(dir, "*.img"))
	if err != nil || len(files) != 1 {
		t.Fatalf("images in %s: %v %v", dir, files, err)
	}
	return files[0]
}

// mark overwrites the saved image with marker, so a hit returns marker and
// a recompile does not.
func mark(t *testing.T, dir string) {
	t.Helper()
	img := cacheFile(t, dir)
	if err := os.WriteFile(img, marker, 0o644); err != nil {
		t.Fatal(err)
	}
	future(t, img)
}

func future(t *testing.T, p string) {
	t.Helper()
	at := time.Now().Add(time.Hour)
	if err := os.Chtimes(p, at, at); err != nil {
		t.Fatal(err)
	}
}

func later(t *testing.T, p string) {
	t.Helper()
	at := time.Now().Add(2 * time.Hour)
	if err := os.Chtimes(p, at, at); err != nil {
		t.Fatal(err)
	}
}

func compiled(t *testing.T, image []byte) bool {
	t.Helper()
	return len(image) > 2 && image[0] == 0x00 && image[1] == 0x08
}

func TestCachedSecondRunSkipsCompiler(t *testing.T) {
	tc, cache := toolchain(t), t.TempDir()
	src := source(t, "a.c", "int main(void) { return 0; }\n")
	first, err := tc.CompileCached(src, cache)
	if err != nil || !compiled(t, first) {
		t.Fatalf("first: %v", err)
	}
	mark(t, cache)
	again, err := tc.CompileCached(src, cache)
	if err != nil || !bytes.Equal(again, marker) {
		t.Fatalf("second run recompiled: %q %v", again, err)
	}
}

func TestCachedSourceEditRecompiles(t *testing.T) {
	tc, cache := toolchain(t), t.TempDir()
	src := source(t, "a.c", "int main(void) { return 0; }\n")
	if _, err := tc.CompileCached(src, cache); err != nil {
		t.Fatal(err)
	}
	mark(t, cache)
	later(t, src)
	image, err := tc.CompileCached(src, cache)
	if err != nil || !compiled(t, image) {
		t.Fatalf("stale source reused: %q %v", image, err)
	}
	if got, _ := os.ReadFile(cacheFile(t, cache)); !compiled(t, got) {
		t.Fatalf("cache not replaced: %q", got)
	}
}

func TestCachedHeaderEditRecompiles(t *testing.T) {
	tc, cache := toolchain(t), t.TempDir()
	src := source(t, "main.c", "#include \"val.h\"\nint main(void) { return VAL; }\n")
	header := filepath.Join(filepath.Dir(src), "val.h")
	if err := os.WriteFile(header, []byte("#define VAL 7\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if _, err := tc.CompileCached(src, cache); err != nil {
		t.Fatal(err)
	}
	mark(t, cache)
	if again, _ := tc.CompileCached(src, cache); !bytes.Equal(again, marker) {
		t.Fatal("unchanged header recompiled")
	}
	later(t, header)
	image, err := tc.CompileCached(src, cache)
	if err != nil || !compiled(t, image) {
		t.Fatalf("stale header reused: %q %v", image, err)
	}
}

func TestCachedToolchainFileEditRecompiles(t *testing.T) {
	real := toolchain(t)
	dir := t.TempDir()
	for _, name := range []string{"bin", "share"} {
		if err := os.Symlink(filepath.Join(real.Dir, name), filepath.Join(dir, name)); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.CopyFS(filepath.Join(dir, "go65"), os.DirFS(filepath.Join(real.Dir, "go65"))); err != nil {
		t.Fatal(err)
	}
	tc, cache := cc.Toolchain{Dir: dir}, t.TempDir()
	src := source(t, "a.c", "int main(void) { return 0; }\n")
	if _, err := tc.CompileCached(src, cache); err != nil {
		t.Fatal(err)
	}
	mark(t, cache)
	later(t, filepath.Join(dir, "go65", "include", "go65.h"))
	image, err := tc.CompileCached(src, cache)
	if err != nil || !compiled(t, image) {
		t.Fatalf("stale go65.h reused: %q %v", image, err)
	}
}

func TestCachedFailureSavesNothingAndDropsOldImage(t *testing.T) {
	tc, cache := toolchain(t), t.TempDir()
	src := source(t, "bad.c", "int main(void) { return 0; }\n")
	if _, err := tc.CompileCached(src, cache); err != nil {
		t.Fatal(err)
	}
	mark(t, cache)
	if err := os.WriteFile(src, []byte("int main( {\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	later(t, src)
	image, err := tc.CompileCached(src, cache)
	if err == nil || !strings.HasPrefix(err.Error(), "bad.c(1): Error:") || image != nil {
		t.Fatalf("got %q, %v", image, err)
	}
	if files, _ := filepath.Glob(filepath.Join(cache, "*")); len(files) != 0 {
		t.Fatalf("cache holds %v", files)
	}
}

func TestCachedUnwritableCacheStillRuns(t *testing.T) {
	tc := toolchain(t)
	blocker := filepath.Join(t.TempDir(), "file")
	if err := os.WriteFile(blocker, nil, 0o644); err != nil {
		t.Fatal(err)
	}
	src := source(t, "a.c", "int main(void) { return 0; }\n")
	image, err := tc.CompileCached(src, filepath.Join(blocker, "cache"))
	if err != nil || !compiled(t, image) {
		t.Fatalf("%q %v", image, err)
	}
}

func TestCachedEmptyDirCompilesEveryTime(t *testing.T) {
	src := source(t, "a.c", "int main(void) { return 0; }\n")
	image, err := toolchain(t).CompileCached(src, "")
	if err != nil || !compiled(t, image) {
		t.Fatalf("%q %v", image, err)
	}
}

func TestCachedMissingToolchain(t *testing.T) {
	_, err := cc.Toolchain{Dir: "/nowhere"}.CompileCached("x.c", t.TempDir())
	if err == nil || err.Error() != "cc65 not found: /nowhere" {
		t.Fatalf("err = %v", err)
	}
}

func TestCachedMissingDependencyListIsStale(t *testing.T) {
	tc, cache := toolchain(t), t.TempDir()
	src := source(t, "a.c", "int main(void) { return 0; }\n")
	if _, err := tc.CompileCached(src, cache); err != nil {
		t.Fatal(err)
	}
	mark(t, cache)
	if err := os.Remove(strings.TrimSuffix(cacheFile(t, cache), ".img") + ".dep"); err != nil {
		t.Fatal(err)
	}
	image, err := tc.CompileCached(src, cache)
	if err != nil || !compiled(t, image) {
		t.Fatalf("%q %v", image, err)
	}
}

func TestCachedSourceRestoredToAnOlderTimeRecompiles(t *testing.T) {
	tc, cache := toolchain(t), t.TempDir()
	src := source(t, "a.c", "int main(void) { return 0; }\n")
	if _, err := tc.CompileCached(src, cache); err != nil {
		t.Fatal(err)
	}
	mark(t, cache)
	// a checkout puts back an older version: older than the cached image
	if err := os.WriteFile(src, []byte("int main(void) { return 1; }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	old := time.Now().Add(-48 * time.Hour)
	if err := os.Chtimes(src, old, old); err != nil {
		t.Fatal(err)
	}
	image, err := tc.CompileCached(src, cache)
	if err != nil || !compiled(t, image) {
		t.Fatalf("an older source reused the cached image: %q %v", image, err)
	}
}

func TestCachedDependencyListWithoutSourceIDIsStale(t *testing.T) {
	tc, cache := toolchain(t), t.TempDir()
	src := source(t, "a.c", "int main(void) { return 0; }\n")
	if _, err := tc.CompileCached(src, cache); err != nil {
		t.Fatal(err)
	}
	mark(t, cache)
	dep := strings.TrimSuffix(cacheFile(t, cache), ".img") + ".dep"
	if err := os.WriteFile(dep, []byte(src+"\n"), 0o644); err != nil { // the old format
		t.Fatal(err)
	}
	image, err := tc.CompileCached(src, cache)
	if err != nil || !compiled(t, image) {
		t.Fatalf("%q %v", image, err)
	}
}
