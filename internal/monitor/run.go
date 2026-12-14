package monitor

import (
	"fmt"
	"path/filepath"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

// Monitor file requests (ADR 0062). A path stores ReqAssemble at $93 and
// RUN path stores ReqRun, then the monitor calls YIELD.
const (
	ReqAssemble = 11
	ReqRun      = 12

	runFailed = 0xff

	ctrlC       = 0x03
	paletteSize = text.PaletteSlots * text.PaletteEntryBytes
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

// KeyPoll reads a key without waiting: ready is false when none is
// pending, and halt is true when the source closed or the key is Ctrl+C.
type KeyPoll func() (b byte, ready bool, halt bool)

// WithTryKey lets a RUN program take a pending key at each BRK.
func WithTryKey(poll KeyPoll) Option {
	return func(h *Host) { h.tryKey = poll }
}

// WithTitle reports the name of each file A or RUN assembles: its base
// name without the extension. The window uses it as its title.
func WithTitle(title func(name string)) Option {
	return func(h *Host) { h.title = title }
}

// Option configures a Host.
type Option func(*Host)

// WithBanks gives the host the computer's aux banks (bank 1 is the text
// bank), for the palette restore, terminal paints, and n/ monitor lines.
func WithBanks(bank func(n int) *[65536]byte) Option {
	return func(h *Host) { h.bank = bank }
}

// textBank is the text bank, or a scratch bank when none was given.
func (h *Host) textBank() *[65536]byte {
	if h.bank != nil {
		if b := h.bank(1); b != nil {
			return b
		}
	}
	if h.scratch == nil {
		h.scratch = new([65536]byte)
	}
	return h.scratch
}

// WithRunHooks paces and breaks RUN programs through hooks.
func WithRunHooks(hooks RunHooks) Option {
	return func(h *Host) { h.hooks = hooks }
}

type runState struct {
	ctx     goCtx
	opts    cpu.RunOptions
	started bool
	framed  bool
	palette [paletteSize]byte
}

// assembleFile assembles the path the monitor left after the command word
// into memory. It leaves memory unchanged and returns an error when the
// file does not assemble or writes firmware.
func assembleFile(c *cpu.CPU, line string) (uint16, error) {
	path := pathArg(c)
	if path == "" {
		return 0, fmt.Errorf("invalid command: %s", line)
	}
	saved := c.Memory
	origin, err := assemble.AssembleFile(c, path)
	if err != nil {
		c.Memory = saved
		return 0, err
	}
	if addr, bad := computer.FirstFirmwareChange(&saved, &c.Memory); bad {
		c.Memory = saved
		return 0, fmt.Errorf("assembly writes firmware at $%04X", addr)
	}
	return origin, nil
}

// named reports a file that assembled to the WithTitle callback.
func (h *Host) named() {
	if h.title == nil {
		return
	}
	path := pathArg(h.CPU)
	h.title(strings.TrimSuffix(filepath.Base(path), filepath.Ext(path)))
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
		h.named()
		h.printLine(fmt.Sprintf("$%04X", origin))
	}
	h.CPU.Memory[computer.ReqByte] = 0
}

// serviceRun assembles the file and, when it assembled, starts the program
// as GO would; pump then runs it with stepRun.
func (h *Host) serviceRun(line string) {
	origin, err := assembleFile(h.CPU, line)
	if err != nil {
		h.printLine(err.Error())
		h.CPU.Memory[0x2d] = runFailed
		h.CPU.Memory[computer.ReqByte] = 0
		return
	}
	h.named()
	h.CPU.Memory[0x29] = byte(origin)
	h.CPU.Memory[0x2a] = byte(origin >> 8)
	ctx := captureGo(h.CPU, h.shadow)
	h.CPU.Memory[computer.ReqByte] = 0
	trace := h.hosted().Trace
	h.run = &runState{ctx: ctx, opts: cpu.RunOptions{
		Limit: GOSlice + 1,
		Slice: GOSlice,
		Pause: func(c *cpu.CPU) bool {
			trace(c)
			return c.PC == KeyWait && c.Memory[0x27] == 0
		},
	}}
	tb := h.textBank()
	copy(h.run.palette[:], tb[text.PaletteBase:text.PaletteBase+paletteSize])
	if h.hooks != nil {
		h.hooks.Start(h.CPU.Cycles)
	}
}

// pollKey takes a queued key, else asks tryKey without waiting.
func (h *Host) pollKey() (b byte, ready bool, halt bool) {
	if k, ok := h.takeKey(); ok {
		return k, true, k == ctrlC
	}
	if h.tryKey == nil {
		return 0, false, false
	}
	b, ready, halt = h.tryKey()
	b = normalizeKey(b)
	return b, ready, halt || ready && b == ctrlC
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
	// After its first BRK a program draws in frames, so pace and paint only
	// at BRK and at the end, as go65 path does, never in mid-frame.
	if result.Stop == "brk" {
		r.framed = true
	}
	midFrame := r.framed && result.Stop == "slice" && c.PC != r.ctx.resume
	if h.hooks != nil && !midFrame {
		h.hooks.Sync(c.Cycles)
	}
	switch {
	case result.Stop == "slice" && c.PC == r.ctx.resume:
		h.finishRun(cpu.Result{Stop: "rts"})
	case result.Stop == "slice":
	case result.Stop == "brk":
		// BRK ends a frame, as in go65 path: show the page, latch a
		// pending key, and continue after the BRK.
		if h.always && h.Screen != nil {
			h.Screen.Paint(c)
		}
		k, ready, halt := h.pollKey()
		if halt {
			h.finishRun(cpu.Result{Stop: "break"})
			return true
		}
		if ready {
			FillKey(c, k)
		} else if !wait {
			return false
		}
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
	tb := h.textBank()
	copy(tb[text.PaletteBase:text.PaletteBase+paletteSize], h.run.palette[:])
	// A key the program left latched must not become monitor input.
	h.CPU.Memory[0x27] = 0
	h.shadow, _ = applyGoStop(h.CPU, h.run.ctx, result)
	h.run = nil
	if h.hooks != nil {
		h.hooks.Done()
	}
}
