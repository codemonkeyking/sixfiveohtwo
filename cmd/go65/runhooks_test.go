package main

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"syscall"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
)

func TestRunHooksPaceAndFlush(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var slept time.Duration
	clk := &clock.Clock{Hz: 1000, Sleep: func(d time.Duration) { slept += d }}
	var out bytes.Buffer
	sink := &fakeWindow{}
	screen := display.NewDevice(m.CPU, &out)
	screen.Sink = sink
	h := &runHooks{clk: clk, screen: screen}
	screen.OnStore(0x0400, 'A')
	h.Start(0)
	h.Sync(500)
	if slept < 400*time.Millisecond {
		t.Fatalf("slept %v", slept)
	}
	if len(sink.pages) == 0 {
		t.Fatal("no flush")
	}
	h.Done()
}

func TestRunHooksInterruptOnlyWhileRunning(t *testing.T) {
	h := &runHooks{clk: clock.New()}
	if h.Interrupt() || h.Break() {
		t.Fatal("interrupt with nothing running")
	}
	h.Start(0)
	if !h.Interrupt() || !h.Break() || h.Break() {
		t.Fatal("interrupt did not break once")
	}
	h.Interrupt()
	h.Done()
	if h.Break() || h.Interrupt() {
		t.Fatal("break survived Done")
	}
}

func TestRunHooksSignalBreaks(t *testing.T) {
	h := &runHooks{clk: clock.New(), sig: make(chan os.Signal, 1)}
	h.Start(0)
	h.Start(0)
	if err := syscall.Kill(os.Getpid(), syscall.SIGINT); err != nil {
		t.Fatal(err)
	}
	deadline := time.Now().Add(2 * time.Second)
	for !h.Break() {
		if time.Now().After(deadline) {
			t.Fatal("SIGINT did not break")
		}
		time.Sleep(10 * time.Millisecond)
	}
	h.Done()
	if h.Break() {
		t.Fatal("break after Done")
	}
}

// A window Ctrl+C during RUN stops the program and the session goes on.
func TestMonitorRunBreaksFromWindowInterrupt(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	path := filepath.Join(t.TempDir(), "spin.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nspin:\n  JMP spin\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	clk := clock.New()
	clk.Hz = 0
	h := &runHooks{clk: clk}
	var out bytes.Buffer
	host := monitor.Attach(m.CPU, &out, monitor.WithRunHooks(h))
	host.Type("")
	go func() {
		for !h.running.Load() {
			time.Sleep(time.Millisecond)
		}
		h.Interrupt()
	}()
	host.Type("RUN " + path)
	if !strings.HasSuffix(out.String(), "\n* ") || h.running.Load() {
		t.Fatalf("%q", out.String())
	}
}
