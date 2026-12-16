package assemble_test

import (
	"os"
	"path/filepath"
	"regexp"
	"testing"
)

// AGENTS.md and ADR 0074: `=` names in example and include files have at
// least four characters. FD in include/os.asm is the one recorded exception.
func TestExampleAndIncludeNamesHaveFourCharacters(t *testing.T) {
	short := regexp.MustCompile(`(?m)^([A-Za-z_][A-Za-z0-9_]{0,2})[ \t]*=`)
	var files []string
	for _, glob := range []string{"../../examples/*.asm", "../../examples/bin/*.asm", "../../include/*.asm"} {
		found, err := filepath.Glob(glob)
		if err != nil || len(found) == 0 {
			t.Fatalf("%s: %v %v", glob, found, err)
		}
		files = append(files, found...)
	}
	for _, f := range files {
		body, err := os.ReadFile(f)
		if err != nil {
			t.Fatal(err)
		}
		for _, m := range short.FindAllSubmatch(body, -1) {
			if filepath.Base(f) == "os.asm" && string(m[1]) == "FD" {
				continue
			}
			t.Errorf("%s: name %q has fewer than four characters", f, m[1])
		}
	}
}
