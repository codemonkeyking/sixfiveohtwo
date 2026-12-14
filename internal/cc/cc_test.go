package cc_test

import (
	"errors"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cc"
)

// toolchain is the cc65 build `make cc65 clib` leaves in tools/cc65.
func toolchain(t *testing.T) cc.Toolchain {
	t.Helper()
	dir, err := filepath.Abs(filepath.Join("..", "..", "tools", "cc65"))
	if err != nil {
		t.Fatal(err)
	}
	tc := cc.Toolchain{Dir: dir}
	if err := tc.Check(); err != nil {
		t.Fatalf("%v (run make cc65 clib)", err)
	}
	return tc
}

func source(t *testing.T, name, body string) string {
	t.Helper()
	p := filepath.Join(t.TempDir(), name)
	if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	return p
}

func TestCompileHelloStartsWithLoadAddress(t *testing.T) {
	src, err := filepath.Abs(filepath.Join("..", "..", "examples", "hello.c"))
	if err != nil {
		t.Fatal(err)
	}
	image, err := toolchain(t).Compile(src)
	if err != nil {
		t.Fatal(err)
	}
	if len(image) < 3 || image[0] != 0x00 || image[1] != 0x08 {
		t.Fatalf("image starts % X", image[:min(4, len(image))])
	}
}

func TestCompileLeavesNoFilesBesideSource(t *testing.T) {
	src := source(t, "quiet.c", "int main(void) { return 0; }\n")
	if _, err := toolchain(t).Compile(src); err != nil {
		t.Fatal(err)
	}
	entries, err := os.ReadDir(filepath.Dir(src))
	if err != nil {
		t.Fatal(err)
	}
	if len(entries) != 1 {
		t.Fatalf("%d files beside the source", len(entries))
	}
}

func TestCompileResolvesLocalIncludes(t *testing.T) {
	src := source(t, "main.c", "#include \"val.h\"\nint main(void) { return VAL; }\n")
	if err := os.WriteFile(filepath.Join(filepath.Dir(src), "val.h"), []byte("#define VAL 7\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if _, err := toolchain(t).Compile(src); err != nil {
		t.Fatal(err)
	}
}

func TestCompileSyntaxError(t *testing.T) {
	src := source(t, "bad.c", "int main( {\n")
	_, err := toolchain(t).Compile(src)
	if err == nil || !strings.HasPrefix(err.Error(), "bad.c(1): Error:") {
		t.Fatalf("err = %v", err)
	}
}

func TestCompileTooLarge(t *testing.T) {
	src := source(t, "big.c", "static char big[0xC000];\nint main(void) { return big[0]; }\n")
	_, err := toolchain(t).Compile(src)
	if err == nil || !strings.Contains(err.Error(), "MAIN") {
		t.Fatalf("err = %v", err)
	}
}

func TestCompileMissingToolchain(t *testing.T) {
	_, err := cc.Toolchain{Dir: "/nowhere"}.Compile("x.c")
	if !errors.Is(err, cc.ErrNotFound) || err.Error() != "cc65 not found: /nowhere" {
		t.Fatalf("err = %v", err)
	}
}

func TestCompileMissingSource(t *testing.T) {
	_, err := toolchain(t).Compile(filepath.Join(t.TempDir(), "none.c"))
	if err == nil {
		t.Fatal("no error")
	}
}
