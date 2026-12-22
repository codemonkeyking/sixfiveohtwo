package monitor_test

import (
	"strings"
	"testing"
)

// queueProg builds a program that queues each line with SYSQUEUE, then runs
// tail (more assembly) before it returns.
func queueProg(lines []string, tail string) string {
	var b strings.Builder
	b.WriteString(".include \"@INC@/kernal.asm\"\n.include \"@INC@/os.asm\"\n* = $A000\n")
	for i := range lines {
		b.WriteString("  LDA #<l" + string(rune('a'+i)) + "\n  STA PATHPTR\n  LDA #>l" + string(rune('a'+i)) + "\n  STA PATHPTR+1\n  JSR SYSQUEUE\n")
	}
	b.WriteString(tail + "  RTS\n")
	for i, l := range lines {
		b.WriteString("l" + string(rune('a'+i)) + ":\n  .text \"" + l + "\"\n  .byte 0\n")
	}
	return b.String()
}

// queueFiles is the root for a queueing program: q.asm plus /bin/echo.
func queueFiles(t *testing.T, prog string) map[string]string {
	t.Helper()
	return map[string]string{"q.asm": prog, "bin/echo": string(binaryOf(t, "../../examples/bin/echo.asm"))}
}

func TestShellRunsQueuedLinesInOrder(t *testing.T) {
	s := newOS(t, queueFiles(t, queueProg([]string{"echo one", "echo two"}, "")))
	s.want("./q.asm", "./q.asm\necho one\none\necho two\ntwo\n/$ ")
}

func TestShellQueueStopsAfterNonzeroExit(t *testing.T) {
	s := newOS(t, queueFiles(t, queueProg([]string{"echo one", "echo two"}, "  LDA #1\n  STA EXITST\n")))
	s.want("./q.asm", "./q.asm\n/$ ")
	s.want("echo ok", "echo ok\nok\n/$ ")
}

func TestShellQueueStopsAfterAFailingLine(t *testing.T) {
	s := newOS(t, queueFiles(t, queueProg([]string{"nosuch", "echo two"}, "")))
	got := s.enter("./q.asm")
	if !strings.Contains(got, "nosuch: command not found") || strings.Contains(got, "two\n") {
		t.Fatalf("got %q", got)
	}
}

func TestShellQueueRefusesTheSeventeenthLine(t *testing.T) {
	loop := "  LDA #17\n  STA $3000\nmore:\n  LDA #<lz\n  STA PATHPTR\n  LDA #>lz\n  STA PATHPTR+1\n  JSR SYSQUEUE\n  DEC $3000\n  BNE more\n  BCC done\n  LDA #$46\n  JSR KCOUT\ndone:\n"
	prog := queueProg(nil, loop) + "lz:\n  .text \"echo x\"\n  .byte 0\n"
	s := newOS(t, queueFiles(t, prog))
	got := s.enter("./q.asm")
	if n := strings.Count(got, "echo x\nx\n"); n != 16 || !strings.HasPrefix(got, "./q.asm\nF") {
		t.Fatalf("%d lines ran, output %q", n, got)
	}
}

func TestShellQueueRefusesALongLine(t *testing.T) {
	long := strings.Repeat("x", 80)
	tail := "  BCC done\n  LDA #$46\n  JSR KCOUT\ndone:\n"
	s := newOS(t, queueFiles(t, queueProg([]string{long}, tail)))
	s.want("./q.asm", "./q.asm\nF\n/$ ")
	ok := strings.Repeat("x", 4)
	s = newOS(t, queueFiles(t, queueProg([]string{"echo " + ok}, "")))
	s.want("./q.asm", "./q.asm\necho xxxx\nxxxx\n/$ ")
}

func TestShellQueueWrapsAroundItsSlots(t *testing.T) {
	s := newOS(t, queueFiles(t, queueProg([]string{"echo one", "echo two"}, "")))
	for range 10 {
		s.want("./q.asm", "./q.asm\necho one\none\necho two\ntwo\n/$ ")
	}
}
