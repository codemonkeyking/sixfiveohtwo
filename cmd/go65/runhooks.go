package main

import (
	"os"
	"os/signal"
	"sync/atomic"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
)

// runHooks paces a shell program at the -hz clock, flushes the
// window between slices, and stops the program on Ctrl+C: a terminal
// SIGINT while it runs, or the window's Ctrl+C through Interrupt.
type runHooks struct {
	clk     *clock.Clock
	screen  *display.Device
	audio   *audio
	cycles  uint64 // the session's -cycles limit, or 0
	typed   string // a line for the shell to run first, or ""
	sig     chan os.Signal
	brk     atomic.Bool
	running atomic.Bool
}

func (r *runHooks) Start(cycles uint64) {
	r.clk.Start(cycles)
	if !r.running.Swap(true) && r.sig != nil {
		signal.Notify(r.sig, os.Interrupt)
	}
}

func (r *runHooks) Sync(cycles uint64) {
	r.clk.Sync(cycles)
	r.audio.advance(cycles)
	if r.screen != nil {
		r.screen.Flush()
	}
}

func (r *runHooks) Break() bool {
	if r.sig != nil {
		select {
		case <-r.sig:
			return true
		default:
		}
	}
	return r.brk.Swap(false)
}

func (r *runHooks) Done() {
	r.running.Store(false)
	r.brk.Store(false)
	if r.sig != nil {
		signal.Stop(r.sig)
	}
}

// Interrupt asks a running program to stop. It reports false when no
// program is running, so the window's Ctrl+C quits as before.
func (r *runHooks) Interrupt() bool {
	if !r.running.Load() {
		return false
	}
	r.brk.Store(true)
	return true
}

// interrupter is a window whose Ctrl+C can be offered to a shell program.
type interrupter interface {
	SetInterrupt(func() bool)
}
