package cc_test

import (
	"maps"
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"
)

var (
	comment  = regexp.MustCompile(`(?s)/\*.*?\*/`)
	macro    = regexp.MustCompile(`(?m)^#define[ \t]+(\w+(?:\([^)]*\))?)[ \t]*(.*)$`)
	proto    = regexp.MustCompile(`(?m)^[a-z][^;{}#]*?\b(\w+)\([^;]*\);`)
	spaces   = regexp.MustCompile(`\s+`)
	ccOnly   = regexp.MustCompile(`^(GO65_H|SYS\w+|OS_(PATHPTR|FD|OMODE|COUNT|DFLAG|IOBUF|CWDBUF))$`) // for go65_sys
	ccOnlyFn = "go65_sys"
)

func header(t *testing.T, path ...string) string {
	t.Helper()
	b, err := os.ReadFile(filepath.Join(append([]string{"..", ".."}, path...)...))
	if err != nil {
		t.Fatal(err)
	}
	return comment.ReplaceAllString(string(b), "")
}

func macros(text string) map[string]string {
	out := map[string]string{}
	for _, m := range macro.FindAllStringSubmatch(text, -1) {
		if !ccOnly.MatchString(m[1]) {
			out[m[1]] = strings.TrimSpace(spaces.ReplaceAllString(m[2], " "))
		}
	}
	return out
}

func prototypes(text string) map[string]string {
	out := map[string]string{}
	for _, m := range proto.FindAllStringSubmatch(text, -1) {
		if m[1] != ccOnlyFn {
			out[m[1]] = spaces.ReplaceAllString(strings.ReplaceAll(m[0], "__fastcall__ ", ""), " ")
		}
	}
	return out
}

func same(t *testing.T, what string, host, native map[string]string) {
	t.Helper()
	if len(host) == 0 {
		t.Fatalf("no %s found", what)
	}
	if maps.Equal(host, native) {
		return
	}
	for name, v := range host {
		if native[name] != v {
			t.Errorf("%s %s: cc65 has %q, mcc has %q", what, name, v, native[name])
		}
	}
	for name, v := range native {
		if _, ok := host[name]; !ok {
			t.Errorf("%s %s: only mcc has it: %q", what, name, v)
		}
	}
}

// A C source sees the same names from both compilers (ADR 0123).
func TestMccHeadersMatchTheCC65Ones(t *testing.T) {
	host := header(t, "include", "go65.h")
	same(t, "macro", macros(host), macros(header(t, "examples", "lib", "mcc", "go65.def")))
	native := prototypes(header(t, "examples", "lib", "mcc", "go65.h"))
	same(t, "function", prototypes(host), native)
	same(t, "tool function", prototypes(header(t, "include", "go65sys.h")), prototypes(header(t, "examples", "lib", "mcc", "go65sys.h")))

	// Every function has its code.
	asm := header(t, "examples", "lib", "mcc", "go65.asm") + header(t, "examples", "lib", "mcc", "go65sys.asm")
	for name := range native {
		if !strings.Contains(asm, "\nF_"+name+":") {
			t.Errorf("go65.asm has no F_%s", name)
		}
	}
}
