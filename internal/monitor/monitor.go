package monitor

import (
	"bufio"
	"fmt"
	"io"
	"os"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/tty"
)

const (
	MON     = 0xf000
	YIELD   = 0xf7f0
	RDKEY   = 0xfd0c
	COUT    = 0xfded
	CHROUT  = 0xffd2
	GOLimit = 1048576
	GOSlice = 8192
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
	c.Memory[0x28] = 0
	goStop := byte(0)
	if result.Stop == "brk" {
		goStop = 1
	}
	if result.Stop == "unknown" {
		goStop = 2
	}
	if result.Stop == "break" {
		goStop = 3
	}
	c.Memory[0x2d] = goStop
	c.Memory[0x2e] = result.Opcode
	writeShadow(c, shadow)
	return shadow, result
}

func restAfterCommand(trimmed string) string {
	i := strings.IndexFunc(trimmed, func(r rune) bool { return r == ' ' || r == '\t' })
	if i < 0 {
		return ""
	}
	return strings.TrimSpace(trimmed[i+1:])
}

func splitToken(text string) (token, rest string) {
	i := strings.IndexFunc(text, func(r rune) bool { return r == ' ' || r == '\t' })
	if i < 0 {
		return text, ""
	}
	return text[:i], strings.TrimSpace(text[i+1:])
}

func parseAddress(text string) (uint16, bool) {
	body := strings.TrimPrefix(strings.TrimSpace(text), "$")
	if len(body) < 1 || len(body) > 4 {
		return 0, false
	}
	var v uint64
	for _, ch := range body {
		v <<= 4
		switch {
		case ch >= '0' && ch <= '9':
			v |= uint64(ch - '0')
		case ch >= 'a' && ch <= 'f':
			v |= uint64(ch - 'a' + 10)
		case ch >= 'A' && ch <= 'F':
			v |= uint64(ch - 'A' + 10)
		default:
			return 0, false
		}
	}
	return uint16(v), true
}

func rangeLength(start, end uint16) int {
	if end >= start {
		return int(end) - int(start) + 1
	}
	return int(0x10000-int(start)) + int(end) + 1
}

func copyRange(c *cpu.CPU, start, end uint16) []byte {
	length := rangeLength(start, end)
	bytes := make([]byte, length)
	addr := start
	for i := 0; i < length; i++ {
		bytes[i] = c.Memory[addr]
		addr++
	}
	return bytes
}

func pokeBytes(c *cpu.CPU, addr uint16, bytes []byte) {
	at := addr
	for _, b := range bytes {
		c.Memory[at] = b
		at++
	}
}

func serviceSave(c *cpu.CPU, line string) error {
	token, rest := splitToken(restAfterCommand(line))
	dot := strings.Index(token, ".")
	start, ok1 := parseAddress(token[:dot])
	end, ok2 := parseAddress(token[dot+1:])
	if !ok1 || !ok2 {
		return fmt.Errorf("invalid command: %s", line)
	}
	return os.WriteFile(rest, copyRange(c, start, end), 0o644)
}

func serviceLoad(c *cpu.CPU, line string) error {
	token, rest := splitToken(restAfterCommand(line))
	address, ok := parseAddress(token)
	if !ok {
		return fmt.Errorf("invalid command: %s", line)
	}
	bytes, err := os.ReadFile(rest)
	if err != nil {
		return err
	}
	if len(bytes) == 0 {
		return fmt.Errorf("invalid command: %s", line)
	}
	pokeBytes(c, address, bytes)
	return nil
}

func printChars(c *cpu.CPU, text string, options computer.HostedOptions) {
	for i := 0; i < len(text); i++ {
		c.A = text[i] & 0x7f
		computer.CallFromMemory(c, COUT, options)
	}
}

func serviceDisassemble(c *cpu.CPU, options computer.HostedOptions) {
	start := wordAt(c, 0x29)
	end := wordAt(c, 0x2b)
	for _, line := range cpu.Disassemble(c, start, end) {
		printChars(c, line, options)
		c.A = 0x0d
		computer.CallFromMemory(c, COUT, options)
	}
}

func hexifyAsmOperand(operand string) string {
	var out strings.Builder
	hexDigit := func(ch byte) bool {
		return ch >= '0' && ch <= '9' || ch >= 'A' && ch <= 'F' || ch >= 'a' && ch <= 'f'
	}
	hexRun := func(ch byte) bool {
		return hexDigit(ch) || ch == '$'
	}
	i := 0
	bytes := []byte(operand)
	for i < len(bytes) {
		ch := bytes[i]
		if ch == '$' {
			out.WriteByte(ch)
			i++
			for i < len(bytes) && hexDigit(bytes[i]) {
				out.WriteByte(bytes[i])
				i++
			}
		} else if hexDigit(ch) && (i == 0 || !hexRun(bytes[i-1])) {
			out.WriteByte('$')
			for i < len(bytes) && hexDigit(bytes[i]) {
				out.WriteByte(bytes[i])
				i++
			}
		} else {
			out.WriteByte(ch)
			i++
		}
	}
	return out.String()
}

func payloadFromLine(line string) string {
	colon := strings.Index(line, ":")
	if colon == -1 {
		return strings.TrimSpace(line)
	}
	return strings.TrimSpace(line[colon+1:])
}

func serviceAssemble(c *cpu.CPU, line string, options computer.HostedOptions) {
	start := wordAt(c, 0x29)
	payload := payloadFromLine(line)
	inst := []byte{}
	if m := strings.TrimSpace(payload); len(m) >= 3 {
		parts := strings.Fields(payload)
		if len(parts) > 0 && len(parts[0]) == 3 {
			operand := ""
			if len(parts) > 1 {
				operand = hexifyAsmOperand(strings.Join(parts[1:], " "))
			}
			origin := fmt.Sprintf("%04X", start)
			source := "* = $" + origin + "\n" + strings.ToUpper(parts[0])
			if operand != "" {
				source += " " + operand
			}
			if _, err := assemble.Assemble(c, source); err != nil {
				c.Memory[0x1f] = 0
				printChars(c, "invalid command: "+line, options)
				c.A = 0x0d
				computer.CallFromMemory(c, COUT, options)
				return
			}
			listing := cpu.Disassemble(c, start, start)[0]
			hexPart := strings.TrimSpace(listing[7:17])
			for _, token := range strings.Fields(hexPart) {
				var v int
				_, _ = fmt.Sscanf(token, "%x", &v)
				inst = append(inst, byte(v))
			}
		}
	}
	if len(inst) == 0 {
		bytes, err := cpu.ParseHexBytes(payload)
		if err != nil || len(bytes) == 0 {
			c.Memory[0x1f] = 0
			printChars(c, "invalid command: "+line, options)
			c.A = 0x0d
			computer.CallFromMemory(c, COUT, options)
			return
		}
		pokeBytes(c, start, bytes)
		inst = bytes
	}
	next := start + uint16(len(inst))
	printChars(c, fmt.Sprintf("$%04X: %s", start, strings.ToUpper(fmt.Sprintf("% X", inst))), options)
	c.A = 0x0d
	computer.CallFromMemory(c, COUT, options)
	printChars(c, fmt.Sprintf("$%04X: ", next), options)
	c.Memory[0x20] = byte(next)
	c.Memory[0x21] = byte(next >> 8)
	c.Memory[0x1f] = 1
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
	CPU    *cpu.CPU
	Out    io.Writer
	Screen Screen
	shadow cpu.CPU
	keys   []byte
	closed bool
	full   bool
	always bool
	hooks  RunHooks
	tryKey KeyPoll
	run    *runState
}

func Attach(c *cpu.CPU, out io.Writer, opts ...Option) *Host {
	shadow := snapshot(c)
	writeShadow(c, shadow)
	c.PC = MON
	h := &Host{CPU: c, Out: out, shadow: shadow}
	for _, opt := range opts {
		opt(h)
	}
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

// FullScreen reports whether the editor has the screen.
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
		ReadKey: func() (byte, bool) {
			return h.takeKey()
		},
		Trace: func(state *cpu.CPU) {
			if !h.full && (state.PC == COUT || state.PC == CHROUT) {
				writeCout(h.Out, state.A)
			}
		},
	}
}

func (h *Host) pump(wait bool, waitKey func() (byte, bool)) {
	hosted := h.hosted()
	for !h.closed {
		if h.run != nil {
			if !h.stepRun(wait, waitKey) {
				return
			}
			continue
		}
		result := computer.RunHosted(h.CPU, 0xffff, hosted)
		if result.Stop == "pause" && h.CPU.PC == RDKEY {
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
			continue
		}
		if result.Stop != "pause" || h.CPU.PC != YIELD || h.CPU.Memory[0x28] == 0 {
			h.closed = true
			return
		}
		req := h.CPU.Memory[0x28]
		line := commandFromBuffer(h.CPU)
		switch req {
		case 4:
			h.closed = true
			return
		case 1:
			ctx := captureGo(h.CPU, h.shadow)
			goResult := cpu.CallFromMemory(h.CPU, ctx.addr, cpu.RunOptions{Limit: GOLimit})
			h.shadow, _ = applyGoStop(h.CPU, ctx, goResult)
		case 2:
			if err := serviceSave(h.CPU, line); err != nil {
				printChars(h.CPU, err.Error(), hosted)
				h.CPU.A = 0x0d
				computer.CallFromMemory(h.CPU, COUT, hosted)
			}
			h.CPU.Memory[0x28] = 0
		case 3:
			if err := serviceLoad(h.CPU, line); err != nil {
				printChars(h.CPU, err.Error(), hosted)
				h.CPU.A = 0x0d
				computer.CallFromMemory(h.CPU, COUT, hosted)
			}
			h.CPU.Memory[0x28] = 0
		case 5:
			serviceDisassemble(h.CPU, hosted)
			h.CPU.Memory[0x28] = 0
		case 6:
			serviceAssemble(h.CPU, line, hosted)
			h.CPU.Memory[0x28] = 0
		case ReqOpen:
			serviceOpen(h.CPU, line)
			h.CPU.Memory[0x28] = 0
		case ReqWrite:
			serviceWrite(h.CPU, line)
			h.CPU.Memory[0x28] = 0
		case ReqScreenOn:
			h.full = true
			if h.Screen != nil {
				h.Screen.Enter()
			}
			h.CPU.Memory[0x28] = 0
		case ReqAssemble:
			h.serviceAssemble(line)
		case ReqRun:
			h.serviceRun(line)
		case ReqScreenOff:
			h.full = false
			if h.Screen != nil {
				h.Screen.Leave()
			}
			h.CPU.Memory[0x28] = 0
		default:
			h.CPU.Memory[0x28] = 0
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
	host.Screen = ANSIScreen{Out: out}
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
// text page before every key wait. The text page starts blank in light
// gray on black so the monitor's CHROUT text is visible.
func StartWindow(c *cpu.CPU, readKey func() (byte, bool), screen Screen, opts ...Option) *Session {
	session := &Session{}
	c.Memory[0x26] = 0x70
	for i := 0; i < text.TextCells; i++ {
		c.Memory[text.TextBase+i] = ' '
		c.Memory[text.ColorBase+i] = 0x70
	}
	c.Memory[0x24] = 0
	c.Memory[0x25] = 0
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
