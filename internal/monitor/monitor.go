package monitor

import (
	"bufio"
	"fmt"
	"io"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/tty"
)

const (
	MON     = 0xf000
	COLDCLR = 0xd109
	YIELD   = 0xf7f0
	RDKEY   = 0xfd0c
	KeyWait = computer.KeyWait
	COUT    = 0xfded
	CHROUT  = 0xffd2
	GOLimit = 1048576
	// MonSlice bounds one run of the resident monitor between host checks,
	// so a listing of any length never reaches HostLimit.
	MonSlice = 1 << 20
)

func hexByte(value byte) string {
	return fmt.Sprintf("%02X", value)
}

func snapshot(c *cpu.CPU) cpu.CPU {
	copyCPU := *c
	return copyCPU
}

func restore(c *cpu.CPU, shadow cpu.CPU) {
	mem := c.Memory
	*c = shadow
	c.Memory = mem
}

func writeShadow(c *cpu.CPU, shadow cpu.CPU) {
	c.Memory[0x2f] = shadow.A
	if shadow.N {
		c.Memory[0x30] = 1
	} else {
		c.Memory[0x30] = 0
	}
	if shadow.Z {
		c.Memory[0x31] = 1
	} else {
		c.Memory[0x31] = 0
	}
	c.Memory[0x32] = byte(shadow.PC)
	c.Memory[0x33] = byte(shadow.PC >> 8)
	c.Memory[0x34] = byte(shadow.Cycles)
	c.Memory[0x35] = byte(shadow.Cycles >> 8)
	c.Memory[0x36] = byte(shadow.Cycles >> 16)
}

func commandFromBuffer(c *cpu.CPU) string {
	length := int(c.Memory[0x3b])
	var b strings.Builder
	for i := 0; i < length; i++ {
		b.WriteByte(c.Memory[0x0200+i])
	}
	return b.String()
}

func writeCout(out io.Writer, value byte) {
	if value == 0x0d {
		_, _ = io.WriteString(out, "\n")
		return
	}
	_, _ = out.Write([]byte{value})
}

func wordAt(c *cpu.CPU, addr uint16) uint16 {
	return uint16(c.Memory[addr]) | uint16(c.Memory[addr+1])<<8
}

type goCtx struct {
	addr       uint16
	afterYield uint16
	monS       byte
	resume     uint16
	shadow     cpu.CPU
	stackSave  [256]byte
}

func captureGo(c *cpu.CPU, shadow cpu.CPU) goCtx {
	addr := wordAt(c, 0x29)
	monS := c.S
	retLow := c.Memory[0x0100+uint16((monS+1)&0xff)]
	retHigh := c.Memory[0x0100+uint16((monS+2)&0xff)]
	afterYield := (uint16(retLow) | uint16(retHigh)<<8) + 1
	var stackSave [256]byte
	copy(stackSave[:], c.Memory[0x0100:0x0200])
	restore(c, shadow)
	return goCtx{addr: addr, afterYield: afterYield, monS: monS, resume: c.PC, shadow: shadow, stackSave: stackSave}
}

func applyGoStop(c *cpu.CPU, ctx goCtx, result cpu.Result) (cpu.CPU, cpu.Result) {
	shadow := ctx.shadow
	shadow.A, shadow.C, shadow.Cycles = c.A, c.C, c.Cycles
	shadow.D, shadow.I, shadow.N = c.D, c.I, c.N
	shadow.PC, shadow.S, shadow.V = c.PC, c.S, c.V
	shadow.X, shadow.Y, shadow.Z = c.X, c.Y, c.Z
	copy(c.Memory[0x0100:0x0200], ctx.stackSave[:])
	c.S = ctx.monS + 2
	c.PC = ctx.afterYield
	c.Memory[computer.ReqByte] = 0
	goStop := byte(0)
	if result.Stop == "brk" {
		goStop = 1
	}
	if result.Stop == "unknown" {
		goStop = 2
	}
	if result.Stop == "break" || result.Stop == "limit" {
		goStop = 3
	}
	c.Memory[0x2d] = goStop
	c.Memory[0x2e] = result.Opcode
	writeShadow(c, shadow)
	return shadow, result
}

func printChars(c *cpu.CPU, text string, options computer.HostedOptions) {
	for i := 0; i < len(text); i++ {
		c.A = text[i] & 0x7f
		computer.CallFromMemory(c, COUT, options)
	}
}

// ClearPage runs the monitor extension's COLDCLR: PACKCOL = $70, the page
// blanked in that color, and the cursor homed. Registers are kept.
func ClearPage(c *cpu.CPU) {
	shadow := snapshot(c)
	cpu.CallFromMemory(c, COLDCLR, cpu.RunOptions{Limit: computer.HostLimit})
	restore(c, shadow)
}

func FillKey(c *cpu.CPU, key byte) {
	c.Memory[0x27] = key | 0x80
}

func ParsesMonitorCommands() bool {
	return false
}

type Session struct {
	closed bool
}

func (s *Session) Close() {
	s.closed = true
}

// Host types keys into the resident monitor without a TTY.
type Host struct {
	CPU     *cpu.CPU
	Out     io.Writer
	Screen  Screen
	shadow  cpu.CPU
	keys    []byte
	closed  bool
	full    bool
	always  bool
	hooks   RunHooks
	tryKey  KeyPoll
	title   func(name string)
	fs      *osfs.FS
	prog    string
	bank    func(n int) *[65536]byte
	scratch *[65536]byte
	port    Port
	pipe    *pipeline
	queue   []string // lines a program queued for the shell (ADR 0095)
}

func Attach(c *cpu.CPU, out io.Writer, opts ...Option) *Host {
	shadow := snapshot(c)
	writeShadow(c, shadow)
	c.PC = MON
	h := &Host{CPU: c, Out: out, shadow: shadow}
	for _, opt := range opts {
		opt(h)
	}
	h.wirePort()
	return h
}

func normalizeKey(b byte) byte {
	code := b & 0x7f
	if code == 0x0a {
		return 0x0d
	}
	return code
}

func (h *Host) Type(line string) {
	for i := 0; i < len(line); i++ {
		h.keys = append(h.keys, normalizeKey(line[i]))
	}
	if len(line) == 0 || line[len(line)-1] != '\n' && line[len(line)-1] != '\r' {
		h.keys = append(h.keys, 0x0d)
	}
	h.pump(false, nil)
}

// Keys feeds raw terminal bytes to the session without adding Return,
// translating arrow sequences the way a terminal session does.
func (h *Host) Keys(raw string) {
	h.keys = append(h.keys, TranslateKeys([]byte(raw))...)
	h.pump(false, nil)
}

// FullScreen reports whether a full-screen program (vi) has the screen.
func (h *Host) FullScreen() bool { return h.full }

func (h *Host) A() byte        { return h.shadow.A }
func (h *Host) X() byte        { return h.shadow.X }
func (h *Host) Y() byte        { return h.shadow.Y }
func (h *Host) PC() uint16     { return h.shadow.PC }
func (h *Host) Cycles() uint64 { return h.shadow.Cycles }

func (h *Host) takeKey() (byte, bool) {
	if len(h.keys) == 0 {
		return 0, false
	}
	k := h.keys[0]
	h.keys = h.keys[1:]
	return k, true
}

func (h *Host) hosted() computer.HostedOptions {
	return computer.HostedOptions{
		Limit: computer.HostLimit,
		Slice: MonSlice,
		ReadKey: func() (byte, bool) {
			return h.takeKey()
		},
		Trace: func(state *cpu.CPU) {
			if !h.full && (state.PC == COUT || state.PC == CHROUT) && !h.outRedirected() {
				writeCout(h.Out, state.A)
			}
		},
	}
}

func (h *Host) pump(wait bool, waitKey func() (byte, bool)) {
	hosted := h.hosted()
	for !h.closed {
		result := computer.RunHosted(h.CPU, 0xffff, hosted)
		if result.Stop == "slice" {
			if h.prog != "" && h.hooks != nil && h.hooks.Break() {
				h.stopProgram("interrupted")
			}
			continue
		}
		if result.Stop == "pause" && h.CPU.PC == KeyWait {
			if (h.full || h.always) && h.Screen != nil {
				h.Screen.Paint(h.CPU)
			}
			k, ok := h.takeKey()
			if !ok {
				if !wait {
					return
				}
				k, ok = waitKey()
				if !ok {
					return
				}
			}
			FillKey(h.CPU, k)
			if h.prog != "" && h.hooks != nil {
				h.hooks.Start(h.CPU.Cycles)
			}
			continue
		}
		if h.prog != "" && result.Stop != "pause" {
			if !h.stepProgram(result, wait) {
				return
			}
			continue
		}
		if result.Stop != "pause" || h.CPU.PC != YIELD || h.CPU.Memory[computer.ReqByte] == 0 {
			h.closed = true
			return
		}
		req := h.CPU.Memory[computer.ReqByte]
		line := commandFromBuffer(h.CPU)
		switch req {
		case 4:
			if h.fs != nil {
				// Monitor X or Q entered from the shell's mon: back to the shell.
				h.CPU.Memory[computer.ReqByte] = 0
				h.CPU.PC = ShellWarm
				continue
			}
			h.closed = true
			return
		case ReqShellExit:
			h.closed = true
			return
		case 1:
			ctx := captureGo(h.CPU, h.shadow)
			goResult := cpu.CallFromMemory(h.CPU, ctx.addr, cpu.RunOptions{Limit: GOLimit})
			h.shadow, _ = applyGoStop(h.CPU, ctx, goResult)
		case ReqScreenOn:
			h.setFull(true)
			h.CPU.Memory[computer.ReqByte] = 0
		case ReqScreenOff:
			h.setFull(false)
			h.CPU.Memory[computer.ReqByte] = 0
		case ReqBank:
			h.serviceBank(line)
		default:
			if req >= ReqOpenFile && req <= ReqScreen || req == ReqLoad || req >= ReqRemove && req <= ReqQueue {
				h.serviceOS(req)
			} else {
				h.CPU.Memory[osErrno] = byte(osfs.ENOSYS)
			}
			h.CPU.Memory[computer.ReqByte] = 0
		}
	}
}

func Start(c *cpu.CPU, in io.Reader, out io.Writer, opts ...Option) *Session {
	session := &Session{}
	restore := tty.Raw(in)
	defer restore()
	keys := make(chan byte, 256)
	poll := func() (byte, bool, bool) {
		select {
		case k, ok := <-keys:
			return k, ok, !ok
		default:
			return 0, false, false
		}
	}
	host := Attach(c, out, append([]Option{WithTryKey(poll)}, opts...)...)
	host.Screen = ANSIScreen{Out: out, Text: host.textBank()}
	go func() {
		reader := bufio.NewReader(in)
		for {
			k, err := readKey(reader)
			if err != nil {
				close(keys)
				return
			}
			keys <- k
		}
	}()
	host.pump(true, func() (byte, bool) {
		k, ok := <-keys
		if !ok {
			session.closed = true
		}
		return k, ok
	})
	session.closed = host.closed
	return session
}

// StartWindow runs the monitor session on a text window: keys come from
// readKey, nothing is traced to an output stream, and screen paints the
// text page before every key wait. The firmware's COLDCLR blanks the page
// in light gray on black first so the monitor's CHROUT text is visible.
func StartWindow(c *cpu.CPU, readKey func() (byte, bool), screen Screen, opts ...Option) *Session {
	session := &Session{}
	ClearPage(c)
	host := Attach(c, io.Discard, opts...)
	host.Screen = screen
	host.always = true
	host.pump(true, func() (byte, bool) {
		k, ok := readKey()
		if !ok {
			session.closed = true
		}
		return normalizeKey(k), ok
	})
	session.closed = host.closed
	return session
}
