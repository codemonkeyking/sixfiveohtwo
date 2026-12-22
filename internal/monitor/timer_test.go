package monitor_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
)

// startIRQ starts a timer with an IRQ and no handler.
const startIRQ = "  LDA #200\n  STA $0892\n  LDA #0\n  STA $0893\n  LDA #3\n  STA $0890\n"

// halts starts a timer and halts n times.
func halts(n string) string {
	return "* = $A000\n  LDA #100\n  STA $0892\n  LDA #0\n  STA $0893\n  LDA #1\n  STA $0890\n  LDX #" + n +
		"\nlp:\n  STA $0896\n  DEX\n  BNE lp\n  RTS\n"
}

func TestShellHaltPacesPaintsAndTakesNoKey(t *testing.T) {
	hooks := &countHooks{}
	screen := &fakeScreen{}
	polled := 0
	s := newOS(t, map[string]string{"bin/nap.asm": halts("3")}, monitor.WithRunHooks(hooks),
		monitor.WithTryKey(func() (byte, bool, bool) { polled++; return 'q', true, false }))
	s.h.Screen = screen
	s.enter("mon")
	s.enter("X")
	syncs := hooks.syncs
	s.h.Keys("nap\rls\r")
	if hooks.syncs-syncs != 3 || polled != 0 {
		t.Fatalf("syncs %d polled %d", hooks.syncs-syncs, polled)
	}
	if !strings.Contains(s.out.String(), "bin/") {
		t.Fatalf("typed-ahead ls did not run: %q", s.out.String())
	}
}

func TestShellHaltPaintsAFullScreenProgram(t *testing.T) {
	screen := &fakeScreen{}
	s := newOS(t, map[string]string{"bin/full.asm": "* = $A000\n  LDA #1\n  JSR $D91B\n" +
		"  STA $0896\n  STA $0896\n  RTS\n"})
	s.h.Screen = screen
	s.enter("full")
	paints := strings.Count(strings.Join(screen.calls, " "), "paint")
	if paints < 2 {
		t.Fatalf("calls %v", screen.calls)
	}
}

func TestShellHaltingProgramBreaks(t *testing.T) {
	hooks := &countHooks{}
	s := newOS(t, map[string]string{"bin/doze.asm": "* = $A000\nlp:\n  STA $0896\n  JMP lp\n"}, monitor.WithRunHooks(hooks))
	hooks.breakAfter = 50
	if got := s.enter("doze"); !strings.HasSuffix(got, "doze: interrupted\n/$ ") {
		t.Fatalf("%q", got)
	}
}

func timerOff(t *testing.T, m *computer.Computer) {
	t.Helper()
	if ctl := cpu.Load(m.CPU, computer.TMRCtl); ctl != 0 || m.CPU.IRQ != nil {
		t.Fatalf("timer left on: ctl %02X", ctl)
	}
}

func TestShellTimerStopsWithTheProgram(t *testing.T) {
	hooks := &countHooks{}
	s := newOS(t, map[string]string{
		"bin/ret.asm":   "* = $A000\n" + startIRQ + "  RTS\n",
		"bin/loop.asm":  "* = $A000\n" + startIRQ + "lp:\n  JMP lp\n",
		"bin/crash.asm": "* = $A000\n" + startIRQ + "  .byte $02\n",
	}, monitor.WithRunHooks(hooks))
	reset := monitor.WithTimerReset(s.m.ResetTimer)
	reset(s.h)
	s.enter("ret")
	timerOff(t, s.m)
	s.enter("crash")
	timerOff(t, s.m)
	hooks.breakAfter = 3
	s.enter("loop")
	timerOff(t, s.m)
}

func TestMonitorTimerStopsAfterGO(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out strings.Builder
	h := monitor.Attach(m.CPU, &out, monitor.WithTimerReset(m.ResetTimer))
	h.Type("A00: A9 03 8D 90 08 60") // LDA #3, STA TMRCTL, RTS
	h.Type("G A00")
	timerOff(t, m)
}

// A character must not repeat when an IRQ lands on COUT.
func TestShellOutputUnderAFastIRQ(t *testing.T) {
	s := newOS(t, map[string]string{"bin/say.asm": "* = $A000\n  LDA #37\n  STA $0892\n  LDA #0\n  STA $0893\n" +
		"  STA $0899\n  LDA #3\n  STA $0890\n  CLI\n  LDX #0\nlp:\n  LDA msg,X\n  BEQ done\n  JSR $FDED\n  INX\n  BNE lp\n" +
		"done:\n  RTS\nmsg:\n  .text \"HELLOWORLD\"\n  .byte 0\n"})
	if got := s.enter("say"); got != "say\nHELLOWORLD/$ " && got != "say\nHELLOWORLD\n/$ " {
		t.Fatalf("%q", got)
	}
}
