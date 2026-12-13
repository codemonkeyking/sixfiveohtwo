package monitor

import (
	"fmt"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// Monitor file requests (ADR 0062). A path stores ReqAssemble at $28 and
// RUN path stores ReqRun, then the monitor calls YIELD.
const (
	ReqAssemble = 11
	ReqRun      = 12

	// FirmwareBase is the first address A and RUN refuse to assemble into.
	FirmwareBase = 0xe400

	runFailed = 0xff
)

// RunHooks lets the launcher pace a RUN program and stop it. Start is
// called when the program starts and again after each key wait, Sync after
// each slice, Break before each slice (true stops the program), and Done
// when the program has returned.
type RunHooks interface {
	Start(cycles uint64)
	Sync(cycles uint64)
	Break() bool
	Done()
}

// Option configures a Host.
type Option func(*Host)

// WithRunHooks paces and breaks RUN programs through hooks.
func WithRunHooks(hooks RunHooks) Option {
	return func(h *Host) { h.hooks = hooks }
}

type runState struct {
	ctx     goCtx
	opts    cpu.RunOptions
	started bool
}

// assembleFile assembles the path after the command word into memory. It
// leaves memory unchanged and returns an error when the file does not
// assemble or writes at or above FirmwareBase.
func assembleFile(c *cpu.CPU, line string) (uint16, error) {
	path := restAfterCommand(strings.TrimSpace(line))
	if path == "" {
		return 0, fmt.Errorf("invalid command: %s", line)
	}
	saved := c.Memory
	origin, err := assemble.AssembleFile(c, path)
	if err != nil {
		c.Memory = saved
		return 0, err
	}
	for addr := FirmwareBase; addr <= 0xffff; addr++ {
		if c.Memory[addr] != saved[addr] {
			c.Memory = saved
			return 0, fmt.Errorf("assembly writes firmware at $%04X", addr)
		}
	}
	return origin, nil
}

func (h *Host) printLine(text string) {
	hosted := h.hosted()
	printChars(h.CPU, text, hosted)
	h.CPU.A = 0x0d
	computer.CallFromMemory(h.CPU, COUT, hosted)
}

func (h *Host) serviceAssemble(line string) {
	origin, err := assembleFile(h.CPU, line)
	if err != nil {
		h.printLine(err.Error())
	} else {
		h.printLine(fmt.Sprintf("$%04X", origin))
	}
	h.CPU.Memory[0x28] = 0
}

// serviceRun assembles the file and, when it assembled, starts the program
// as GO would; pump then runs it with stepRun.
func (h *Host) serviceRun(line string) {
	origin, err := assembleFile(h.CPU, line)
	if err != nil {
		h.printLine(err.Error())
		h.CPU.Memory[0x2d] = runFailed
		h.CPU.Memory[0x28] = 0
		return
	}
	h.CPU.Memory[0x29] = byte(origin)
	h.CPU.Memory[0x2a] = byte(origin >> 8)
	ctx := captureGo(h.CPU, h.shadow)
	h.CPU.Memory[0x28] = 0
	trace := h.hosted().Trace
	h.run = &runState{ctx: ctx, opts: cpu.RunOptions{
		Limit: GOSlice + 1,
		Slice: GOSlice,
		Pause: func(c *cpu.CPU) bool {
			trace(c)
			return c.PC == RDKEY && c.Memory[0x27] == 0
		},
	}}
	if h.hooks != nil {
		h.hooks.Start(h.CPU.Cycles)
	}
}

// stepRun runs the program one slice or one key further. It returns false
// when pump should return: no key is queued and pump must not wait, or the
// key source closed.
func (h *Host) stepRun(wait bool, waitKey func() (byte, bool)) bool {
	r := h.run
	c := h.CPU
	if h.hooks != nil && h.hooks.Break() {
		h.finishRun(cpu.Result{Stop: "break"})
		return true
	}
	var result cpu.Result
	if r.started {
		result = cpu.RunFromMemory(c, r.ctx.resume, r.opts)
	} else {
		r.started = true
		result = cpu.CallFromMemory(c, r.ctx.addr, r.opts)
	}
	if h.hooks != nil {
		h.hooks.Sync(c.Cycles)
	}
	switch {
	case result.Stop == "slice" && c.PC == r.ctx.resume:
		h.finishRun(cpu.Result{Stop: "rts"})
	case result.Stop == "slice":
	case result.Stop == "pause":
		if h.always && h.Screen != nil {
			h.Screen.Paint(c)
		}
		k, ok := h.takeKey()
		if !ok {
			if !wait {
				return false
			}
			if k, ok = waitKey(); !ok {
				h.closed = true
				return false
			}
		}
		FillKey(c, k)
		if h.hooks != nil {
			h.hooks.Start(c.Cycles)
		}
	default:
		h.finishRun(result)
	}
	return true
}

func (h *Host) finishRun(result cpu.Result) {
	h.shadow, _ = applyGoStop(h.CPU, h.run.ctx, result)
	h.run = nil
	if h.hooks != nil {
		h.hooks.Done()
	}
}
