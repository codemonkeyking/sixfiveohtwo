package monitor_test

import (
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"
)

// rmProgram removes gone.txt through request 26 and keeps ERRNO at $0300.
const rmProgram = `
OSREQ  = $93
YIELD  = $F7F0
PATHLO = $A0
PATHHI = $A1
* = $0800
  LDA #<gone
  STA PATHLO
  LDA #>gone
  STA PATHHI
  LDA #26
  STA OSREQ
  JSR YIELD
  LDA $A6
  STA $0300
  RTS
gone:
  .text "gone.txt"
  .byte 0
`

func TestShellRemoveRequest(t *testing.T) {
	s := newOS(t, map[string]string{"gone.txt": "x", "bin/req.asm": rmProgram})
	s.want("req", "req\n/$ ")
	if _, err := os.Stat(filepath.Join(s.dir, "gone.txt")); !os.IsNotExist(err) {
		t.Fatalf("gone.txt not removed: %v", err)
	}
	if s.m.CPU.Memory[0x300] != 0 {
		t.Fatalf("errno %d", s.m.CPU.Memory[0x300])
	}
}

func numbered(n int) string {
	var b strings.Builder
	for i := 1; i <= n; i++ {
		fmt.Fprintf(&b, "%d\n", i)
	}
	return b.String()
}

func TestShellRm(t *testing.T) {
	s := newOS(t, map[string]string{"a.txt": "x", "b.txt": "y", "bin/": ""})
	s.want("rm a.txt nope b.txt", "rm a.txt nope b.txt\nrm: nope: No such file or directory\n/$ ")
	for _, n := range []string{"a.txt", "b.txt"} {
		if _, err := os.Stat(filepath.Join(s.dir, n)); !os.IsNotExist(err) {
			t.Fatalf("%s left", n)
		}
	}
	s.want("rm bin", "rm bin\nrm: bin: Is a directory\n/$ ")
	s.want("rm", "rm\nrm: missing operand\n/$ ")
}

// renameAsm is a /bin program that calls SYSRENAME on a.txt -> b.txt and
// prints K on success or E and the error code.
const renameAsm = `* = $A000
  LDX #0
copy:
  LDA dest,X
  STA IOBUF,X
  BEQ go
  INX
  BNE copy
go:
  LDA #<src
  STA PATHPTR
  LDA #>src
  STA PATHPTRH
  JSR SYSRENAME
  BCS bad
  LDA #$4B ; K
  JSR KCOUT
  LDA #$0D
  JMP KCOUT
bad:
  CLC
  ADC #$30 ; digit
  PHA
  LDA #$45 ; E
  JSR KCOUT
  PLA
  JSR KCOUT
  LDA #$0D
  JMP KCOUT
src:
  .text "a.txt"
  .byte 0
dest:
  .text "b.txt"
  .byte 0
`

func TestShellRenameSyscall(t *testing.T) {
	inc := filepath.Dir(repoInclude(t))
	head := ".include \"" + filepath.Join(inc, "kernal.asm") + "\"\n.include \"" + filepath.Join(inc, "os.asm") + "\"\n"
	s := newOS(t, map[string]string{"a.txt": "hi", "bin/ren.asm": head + renameAsm})
	s.want("ren", "ren\nK\n/$ ")
	if s.file("b.txt") != "hi" {
		t.Fatal("b.txt not renamed")
	}
	s.want("ren", "ren\nE2\n/$ ")
}

func TestShellMv(t *testing.T) {
	s := newOS(t, map[string]string{"a.txt": "x", "docs/": "", "bin/": ""})
	s.want("mv a.txt b.txt", "mv a.txt b.txt\n/$ ")
	s.want("ls", "ls\nb.txt\nbin/\ndocs/\n/$ ")
	s.want("mv b.txt docs", "mv b.txt docs\n/$ ")
	s.want("ls docs", "ls docs\nb.txt\n/$ ")
	s.want("mv nope b.txt", "mv nope b.txt\nmv: nope: No such file or directory\n/$ ")
	s.want("mv docs docs/sub", "mv docs docs/sub\nmv: docs: Permission denied\n/$ ")
	s.want("mv a.txt", "mv a.txt\nmv: missing operand\n/$ ")
	s.want("mv", "mv\nmv: missing operand\n/$ ")
	s.want("mv a b c", "mv a b c\nmv: too many operands\n/$ ")
	if s.file("docs/b.txt") != "x" {
		t.Fatal("docs/b.txt")
	}
}

func TestShellMorePages(t *testing.T) {
	s := newOS(t, map[string]string{"long.txt": numbered(40)})
	got := s.enter("more long.txt")
	if !strings.HasSuffix(got, "23\n--More--") || strings.Contains(got, "24") {
		t.Fatalf("first page %q", got)
	}
	s.h.Keys("x\r")
	if got := s.out.String(); !strings.HasSuffix(got, "--More--        24\n--More--") {
		t.Fatalf("after Return %q", got)
	}
	s.h.Keys(" ")
	if got := s.out.String(); !strings.HasSuffix(got, "40\n/$ ") {
		t.Fatalf("after Space %q", got)
	}
	s.enter("more long.txt")
	s.h.Keys("q")
	got = s.out.String()
	if second := got[strings.LastIndex(got, "more long.txt"):]; !strings.HasSuffix(second, "--More--        /$ ") || strings.Contains(second, "24") {
		t.Fatalf("after q %q", got)
	}
	s.want("more nope", "more nope\nmore: nope: No such file or directory\n/$ ")
}

func TestShellRedirectAndPipe(t *testing.T) {
	s := newOS(t, map[string]string{"a": "xyz", "long.txt": numbered(30), "bin/": ""})
	s.want("ls bin > list.txt", "ls bin > list.txt\n/$ ")
	if got := s.file("list.txt"); got != "" {
		t.Fatalf("list.txt %q", got)
	}
	s.want("cat < a > b", "cat < a > b\n/$ ")
	if got := s.file("b"); got != "xyz" {
		t.Fatalf("b %q", got)
	}
	s.want("cat < nope.txt", "cat < nope.txt\nnope.txt: No such file or directory\n/$ ")
	s.want("cat a | cat | cat > c", "cat a | cat | cat > c\n/$ ")
	if got := s.file("c"); got != "xyz" {
		t.Fatalf("c %q", got)
	}
	if got := s.enter("cat long.txt | more"); !strings.HasSuffix(got, "23\n--More--") {
		t.Fatalf("pipe into more %q", got)
	}
	s.h.Keys("q")
	s.want("ls |", "ls |\nmissing command near |\n/$ ")
	s.want("ls > x | more", "ls > x | more\nmisplaced redirect\n/$ ")
	s.want("nope | more", "nope | more\nnope: command not found\n/$ ")
	s.want("cat a | rm", "cat a | rm\nrm: missing operand\n/$ ")
	s.want("ls", "ls\na\nb\nbin/\nc\nlist.txt\nlong.txt\n/$ ")
}

// unknownProgram makes request 99 and keeps ERRNO at $0300.
const unknownProgram = `
OSREQ  = $93
YIELD  = $F7F0
* = $0800
  LDA #0
  STA $A6
  LDA #99
  STA OSREQ
  JSR YIELD
  LDA $A6
  STA $0300
  RTS
`

func TestShellUnknownRequestIsENOSYS(t *testing.T) {
	s := newOS(t, map[string]string{"bin/unk.asm": unknownProgram})
	s.want("unk", "unk\n/$ ")
	if got := s.m.CPU.Memory[0x300]; got != 38 {
		t.Fatalf("errno %d, want 38 (ENOSYS)", got)
	}
}
