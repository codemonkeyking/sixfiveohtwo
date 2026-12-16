package cc

import (
	"reflect"
	"testing"
)

func TestParseDepsKeepsEscapedSpaces(t *testing.T) {
	text := "a.o: /work/my\\ dir/a.c inc/b.h \\\n /work/my\\ dir/c.h\n.PHONY: x\n"
	want := []string{"/work/my dir/a.c", "/base/inc/b.h", "/work/my dir/c.h"}
	if got := parseDeps(text, "/base"); !reflect.DeepEqual(got, want) {
		t.Fatalf("got %q, want %q", got, want)
	}
}
