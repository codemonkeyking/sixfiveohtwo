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
