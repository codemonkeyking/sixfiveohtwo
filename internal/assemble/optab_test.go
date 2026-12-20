package assemble

import (
	"os"
	"regexp"
	"strconv"
	"strings"
	"testing"
)

// TestOptabMatchesAssembler keeps examples/src/asm/optab.c, the opcode table
// of the in-machine assembler (ADR 0096), equal to the encoder tables here:
// the same mnemonics, and in every addressing mode the same opcode or none.
func TestOptabMatchesAssembler(t *testing.T) {
	body, err := os.ReadFile("../../examples/src/asm/optab.c")
	if err != nil {
		t.Fatal(err)
	}
	text := string(body)
	namesMatch := regexp.MustCompile(`mnames\[\] = "([A-Z]+)";`).FindStringSubmatch(text)
	if namesMatch == nil {
		t.Fatal("optab.c has no mnames string")
	}
	names := namesMatch[1]
	if len(names)%3 != 0 {
		t.Fatalf("mnames has %d letters, not a multiple of 3", len(names))
	}
	tables := []map[string]byte{implied, acc, imm, zp, zpx, zpy, abs, absx, absy, indx, indy, rel}
	known := map[string]bool{"JMP": true, "JSR": true}
	for _, table := range tables {
		for name := range table {
			known[name] = true
		}
	}
	if len(names)/3 != len(known) {
		t.Errorf("optab.c has %d mnemonics, the assembler %d", len(names)/3, len(known))
	}
	arrayMatch := regexp.MustCompile(`(?s)optab\[\] = \{(.*?)\n\};`).FindStringSubmatch(text)
	if arrayMatch == nil {
		t.Fatal("optab.c has no optab array")
	}
	var values []int
	cleaned := regexp.MustCompile(`/\*.*?\*/`).ReplaceAllString(arrayMatch[1], "")
	for _, field := range strings.FieldsFunc(cleaned, func(r rune) bool { return r == ',' || r == ' ' || r == '\n' }) {
		v, err := strconv.Atoi(field)
		if err != nil {
			t.Fatalf("optab value %q: %v", field, err)
		}
		values = append(values, v)
	}
	if len(values) != len(names)/3*12 {
		t.Fatalf("optab has %d values for %d mnemonics", len(values), len(names)/3)
	}
	for i := 0; i < len(names); i += 3 {
		name := names[i : i+3]
		row := values[i/3*12 : i/3*12+12]
		for col, table := range tables {
			want := 255
			if op, ok := table[name]; ok {
				want = int(op)
			}
			if row[col] != want {
				t.Errorf("%s column %d: optab.c has %d, the assembler %d", name, col, row[col], want)
			}
		}
	}
}
