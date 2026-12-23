package monitor_test

import (
	"bytes"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// startOS runs a whole session on input that ends, as piped input does.
func startOS(t *testing.T, files map[string]string, input string, opts ...monitor.Option) (*computer.Computer, string) {
	t.Helper()
	dir := newOS(t, files).dir
	fsys, err := osfs.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	opts = append([]monitor.Option{monitor.WithFS(fsys), monitor.WithStart(monitor.Shell), monitor.WithPort(m)}, opts...)
	monitor.Start(m.CPU, strings.NewReader(input), &out, opts...)
	return m, out.String()
}

// untilKey counts frames at $3000 until a key comes, then says so.
const untilKey = "* = $A000\nlp:\n  INC $3000\n  BRK\n  LDA $27\n  BPL lp\n  LDA #0\n  STA $27\n  LDA #'K'\n  JMP $FDED\n"

func TestCycleLimitEndsASessionInAProgram(t *testing.T) {
	for name, src := range map[string]string{
		"spins": "* = $A000\nlp:\n  JMP lp\n",
		"polls": untilKey,
		"halts": "* = $A000\nlp:\n  STA $0896\n  JMP lp\n",
	} {
		m, out := startOS(t, map[string]string{"bin/p.asm": src}, "p\n", monitor.WithCycleLimit(3_000_000))
		if c := m.CPU.Cycles; c < 3_000_000 || c > 3_200_000 {
			t.Errorf("%s: stopped at %d cycles", name, c)
		}
		if strings.Contains(out, "interrupted") || !strings.HasSuffix(out, "p\n") {
			t.Errorf("%s: %q", name, out)
		}
	}
}

func TestInputEndStopsAProgramOnlyWithoutALimit(t *testing.T) {
	files := map[string]string{"bin/p.asm": untilKey}
	if _, out := startOS(t, files, "p\n"); !strings.Contains(out, "p: interrupted") {
		t.Fatalf("no limit: %q", out)
	}
	m, out := startOS(t, files, "p\n", monitor.WithCycleLimit(1_000_000))
	if strings.Contains(out, "interrupted") || strings.Contains(out, "K") {
		t.Fatalf("limit: %q", out)
	}
	if m.CPU.Memory[0x3000] == 0 {
		t.Fatal("the program did not run")
	}
}

func TestLimitedSessionEndsAtAKeyWait(t *testing.T) {
	m, out := startOS(t, map[string]string{"bin/p.asm": "* = $A000\n  RTS\n"}, "p\n", monitor.WithCycleLimit(1<<40))
	if !strings.HasSuffix(out, "/$ ") || m.CPU.Cycles > 1<<30 {
		t.Fatalf("%d cycles, %q", m.CPU.Cycles, out)
	}
}

func TestLimitedSessionKeepsKeysAndCtrlC(t *testing.T) {
	files := map[string]string{"bin/p.asm": untilKey}
	if _, out := startOS(t, files, "p\nx", monitor.WithCycleLimit(1<<40)); !strings.Contains(out, "K") {
		t.Fatalf("key: %q", out)
	}
	if _, out := startOS(t, files, "p\n\x03", monitor.WithCycleLimit(1<<40)); !strings.Contains(out, "p: interrupted") {
		t.Fatalf("Ctrl+C: %q", out)
	}
}
