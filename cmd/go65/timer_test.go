package main

import (
	"io"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
)

// A program that only halts must be paced and shown: each halt syncs the
// clock and flushes the screen, with no BRK and no key.
func TestRunHostedPacesAndFlushesOnHalt(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	// Show video mode each tick, then halt, forever.
	if _, err := assemble.Assemble(m.CPU, "* = $0A00\n  LDA #$E8\n  STA $0892\n  LDA #$03\n  STA $0893\n"+
		"  LDA #1\n  STA $0890\nlp:\n  LDA #0\n  STA $28\n  STA $0896\n  JMP lp\n"); err != nil {
		t.Fatal(err)
	}
	sink := &fakeWindow{}
	screen := newScreen(m, io.Discard)
	screen.Sink = sink
	sleeps := 0
	clk := clock.New()
	clk.Hz = 1000 // 1000-cycle ticks are far ahead of wall time
	clk.Sleep = func(time.Duration) { sleeps++ }

	if err := runHosted(m.CPU, strings.NewReader(""), clk, screen, 0x0a00, nil, 5000, nil); err != nil {
		t.Fatal(err)
	}
	if sleeps < 4 || len(sink.pages) < 4 {
		t.Fatalf("sleeps %d paints %d", sleeps, len(sink.pages))
	}
}
