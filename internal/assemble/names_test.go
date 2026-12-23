package assemble_test

import (
	"os"
	"path/filepath"
	"regexp"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// `=` names may have any length (ADR 0124), but A is the accumulator as an
// operand, so a file that others include must not define it. The assembler
// itself refuses the name of an instruction.
func TestExampleAndIncludeNamesAreUsable(t *testing.T) {
	accumulator := regexp.MustCompile(`(?m)^A[ \t]*=`)
	for _, glob := range []string{"../../examples/*.asm", "../../examples/bin/*.asm", "../../examples/lib/mcc/*.asm", "../../include/*.asm"} {
		found, err := filepath.Glob(glob)
		if err != nil || len(found) == 0 {
			t.Fatalf("%s: %v %v", glob, found, err)
		}
		for _, f := range found {
			body, err := os.ReadFile(f)
			if err != nil {
				t.Fatal(err)
			}
			if accumulator.Match(body) {
				t.Errorf("%s defines A", f)
			}
		}
	}
}

func TestShortNames(t *testing.T) {
	c := cpu.New()
	if _, err := assemble.Assemble(c, "* = $0B00\nHFG = $1B\nhbg = $1C\nN = 5\n  LDA #N\n  STA HFG\n  LDX hbg\n"); err != nil {
		t.Fatal(err)
	}
	if got, want := string(c.Memory[0x0B00:0x0B06]), "\xA9\x05\x85\x1B\xA6\x1C"; got != want {
		t.Fatalf("% X, want % X", got, want)
	}
}

func TestAnInstructionIsNoName(t *testing.T) {
	for _, name := range []string{"LDA", "lda", "BCC", "RTS", "ASL", "JMP", "STX"} {
		_, err := assemble.Assemble(cpu.New(), name+" = 5\n")
		if err == nil || !strings.Contains(err.Error(), name+" = 5") || !strings.Contains(err.Error(), "instruction") {
			t.Errorf("%s: %v", name, err)
		}
	}
}
