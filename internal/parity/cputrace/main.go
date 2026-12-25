// Command cputrace is the Go side of `make parity` (ADR 0133). It puts the
// processor through a fixed set of cases and prints one digest for each block
// of them. crates/cpu/examples/cputrace.rs does the same in Rust, and
// scripts/parity.sh compares the two. The programs must stay alike, line by
// line: the same blocks, draws from the generator, and case texts.
//
//	cputrace                     print the digest of every block
//	cputrace -rom file           with the functional test, one instruction at a time
//	cputrace [-rom file] -block name    print the cases of one block in full
package main

import (
	"bufio"
	"flag"
	"fmt"
	"os"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const (
	opCases      = 2000
	streamBlocks = 20
	streamCases  = 1000
	runBlocks    = 40
	runCases     = 100
	textBlocks   = 20
	textCases    = 500
	romBlock     = 65536
	romLimit     = 100_000_000
)

// random is splitmix64.
type random struct{ state uint64 }

func (r *random) next() uint64 {
	r.state += 0x9e3779b97f4a7c15
	z := r.state
	z = (z ^ z>>30) * 0xbf58476d1ce4e5b9
	z = (z ^ z>>27) * 0x94d049bb133111eb
	return z ^ z>>31
}

func (r *random) below(n uint64) uint64 { return r.next() % n }

const (
	fnvBasis = 0xcbf29ce484222325
	fnvPrime = 0x100000001b3
)

// digest is 64-bit FNV-1a.
func digest(h uint64, data []byte) uint64 {
	for _, b := range data {
		h = (h ^ uint64(b)) * fnvPrime
	}
	return h
}

// trace collects the cases of the blocks. With only set it prints that block
// in full; otherwise it prints a digest of each.
type trace struct {
	out  *bufio.Writer
	only string
	n    int
}

// printf keeps quiet about errors: the writer remembers the first, and main
// asks for it at the end.
func (t *trace) printf(format string, args ...any) {
	_, _ = fmt.Fprintf(t.out, format, args...)
}

// block runs f unless another block was asked for. The generator is seeded
// by the name, so a block gives the same cases by itself.
func (t *trace) block(name string, f func(r *random, line func(string))) {
	if t.only != "" && t.only != name {
		return
	}
	t.n++
	h := uint64(fnvBasis)
	f(&random{digest(fnvBasis, []byte(name))}, func(s string) {
		if t.only != "" {
			t.printf("%s\n", s)
		}
		h = digest(h, []byte(s+"\n"))
	})
	if t.only == "" {
		t.printf("%s: %016X\n", name, h)
	}
}

// device records each access with the cycle total, and does to the processor
// what the devices of the machine do.
type device struct {
	log     strings.Builder
	irq     bool
	irqFrom uint64
}

func (d *device) note(kind byte, addr uint16, value byte, cycles uint64) {
	fmt.Fprintf(&d.log, " %c%04X=%02X@%d", kind, addr, value, cycles)
}

func (d *device) attach(c *cpu.CPU) {
	c.MapLoad = func(addr uint16) (byte, bool) {
		value := c.Memory[addr]
		if addr>>8 == 0xd0 {
			value = byte(addr) ^ byte(c.Cycles)
		}
		d.note('r', addr, value, c.Cycles)
		return value, true
	}
	c.MapStore = func(addr uint16, value byte) bool {
		d.note('w', addr, value, c.Cycles)
		switch {
		case addr>>8 != 0xd0:
			c.Memory[addr] = value
		case addr&3 == 0:
			c.Cycles += uint64(value)
		case addr&3 == 1:
			c.Halted = true
		case addr&3 == 2:
			for i := 0x3000; i < 0x3010; i++ {
				c.Memory[i] = value
			}
		}
		return true
	}
	if d.irq {
		c.IRQ = func() bool { return c.Cycles >= d.irqFrom }
	}
}

func detach(c *cpu.CPU) { c.MapLoad, c.MapStore, c.IRQ = nil, nil, nil }

func state(c *cpu.CPU) string {
	flags := []byte("nvhdizc")
	for i, on := range []bool{c.N, c.V, c.Halted, c.D, c.I, c.Z, c.C} {
		if on {
			flags[i] -= 'a' - 'A'
		}
	}
	return fmt.Sprintf("A=%02X X=%02X Y=%02X S=%02X PC=%04X %s CYC=%d", c.A, c.X, c.Y, c.S, c.PC, flags, c.Cycles)
}

// scramble sets registers and flags.
func scramble(c *cpu.CPU, r *random) {
	v := r.next()
	c.A, c.X, c.Y, c.S = byte(v), byte(v>>8), byte(v>>16), byte(v>>24)
	c.PC = uint16(v >> 32)
	c.C, c.Z, c.I, c.D = v>>48&1 != 0, v>>49&1 != 0, v>>50&1 != 0, v>>51&1 != 0
	c.HardwareBRK, c.Halted = v>>52&1 != 0, false
	c.V, c.N = v>>53&1 != 0, v>>54&1 != 0
	c.Cycles = r.below(100000)
}

func fill(c *cpu.CPU, r *random) {
	for i := 0; i < len(c.Memory); i += 8 {
		v := r.next()
		for j := range 8 {
			c.Memory[i+j] = byte(v >> (8 * j))
		}
	}
}

func memoryLine(c *cpu.CPU) string {
	return fmt.Sprintf("memory %016X", digest(fnvBasis, c.Memory[:]))
}

func legal() []byte {
	var ops []byte
	for op := range 256 {
		if _, ok := cpu.OpcodeCycles(byte(op)); ok {
			ops = append(ops, byte(op))
		}
	}
	return ops
}

func opcodes(line func(string)) {
	line(fmt.Sprintf("%d opcodes", cpu.OpcodeCount()))
	for op := range 256 {
		if n, ok := cpu.OpcodeCycles(byte(op)); ok {
			line(fmt.Sprintf("%02X %d cycles", op, n))
		}
	}
}

type corner struct {
	name  string
	pc    uint16
	x, y  byte
	s     byte
	bytes []byte
	poke  []uint16 // address and value in turn
}

var corners = []corner{
	{"JMP (xxFF)", 0x0800, 0, 0, 0xff, []byte{0x6c, 0xff, 0x11}, []uint16{0x11ff, 0x34, 0x1100, 0x12, 0x1200, 0x99}},
	{"JMP (FFFF)", 0x0800, 0, 0, 0xff, []byte{0x6c, 0xff, 0xff}, []uint16{0xffff, 0x34, 0xff00, 0x12, 0x0000, 0x99}},
	{"LDA (FF),Y", 0x0800, 0, 2, 0xff, []byte{0xb1, 0xff}, []uint16{0x00ff, 0xff, 0x0000, 0x30, 0x0100, 0x40, 0x3101, 0x55}},
	{"LDA (FF,X)", 0x0800, 0, 0, 0xff, []byte{0xa1, 0xff}, []uint16{0x00ff, 0x10, 0x0000, 0x30, 0x3010, 0x66}},
	{"LDA (80,X) wrap", 0x0800, 0x90, 0, 0xff, []byte{0xa1, 0x80}, []uint16{0x0010, 0x10, 0x0011, 0x30, 0x3010, 0x77}},
	{"LDA FF,X wrap", 0x0800, 2, 0, 0xff, []byte{0xb5, 0xff}, []uint16{0x0001, 0x88, 0x0101, 0x99}},
	{"LDX FF,Y wrap", 0x0800, 0, 2, 0xff, []byte{0xb6, 0xff}, []uint16{0x0001, 0x88, 0x0101, 0x99}},
	{"LDA FFFF,X wrap", 0x0800, 2, 0, 0xff, []byte{0xbd, 0xff, 0xff}, []uint16{0x0001, 0x42}},
	{"STA FFFF,Y wrap", 0x0800, 0, 2, 0xff, []byte{0x99, 0xff, 0xff}, nil},
	{"opcode at FFFF", 0xffff, 0, 0, 0xff, []byte{0xad, 0x34, 0x12}, []uint16{0x1234, 0x81}},
	{"operand at FFFF", 0xfffe, 0, 0, 0xff, []byte{0xad, 0x34, 0x12}, []uint16{0x1234, 0x81}},
	{"branch back over 0000", 0x0000, 0, 0, 0xff, []byte{0xd0, 0x80}, nil},
	{"branch on over FFFF", 0xfff0, 0, 0, 0xff, []byte{0xd0, 0x7f}, nil},
	{"branch from page end", 0x08fe, 0, 0, 0xff, []byte{0xd0, 0xfd}, nil},
	{"JSR at S=00", 0x0800, 0, 0, 0x00, []byte{0x20, 0x00, 0x09}, nil},
	{"JSR over its stack", 0x01fd, 0, 0, 0xff, []byte{0x20, 0x00, 0x09}, nil},
	{"RTS at S=FF", 0x0800, 0, 0, 0xff, []byte{0x60}, []uint16{0x0100, 0xff, 0x0101, 0xff, 0x0200, 0x12}},
	{"RTI at S=FE", 0x0800, 0, 0, 0xfe, []byte{0x40}, []uint16{0x01ff, 0xc3, 0x0100, 0x34, 0x0101, 0x12}},
	{"BRK", 0x0800, 0, 0, 0x01, []byte{0x00}, []uint16{0xfffe, 0x34, 0xffff, 0x12}},
	{"INC D001", 0x0800, 0, 0, 0xff, []byte{0xee, 0x01, 0xd0}, nil},
	{"DEC D000", 0x0800, 0, 0, 0xff, []byte{0xce, 0x00, 0xd0}, nil},
	{"STX D002", 0x0800, 7, 0, 0xff, []byte{0x8e, 0x02, 0xd0}, nil},
}

func cornerCases(line func(string)) {
	for _, k := range corners {
		for _, hardware := range []bool{false, true} {
			c := cpu.New()
			c.PC, c.X, c.Y, c.S, c.HardwareBRK = k.pc, k.x, k.y, k.s, hardware
			for i, b := range k.bytes {
				c.Memory[k.pc+uint16(i)] = b
			}
			for i := 0; i < len(k.poke); i += 2 {
				c.Memory[k.poke[i]] = byte(k.poke[i+1])
			}
			line(k.name + ": " + step(c, &device{}))
			line(memoryLine(c))
		}
	}
}

// step runs the instruction at PC, on the device if there is one.
func step(c *cpu.CPU, d *device) string {
	log := ""
	if d != nil {
		d.attach(c)
	}
	res := cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Slice: 1, Halts: true})
	if d != nil {
		log = d.log.String()
		detach(c)
	}
	return fmt.Sprintf("%s %02X %s%s", res.Stop, res.Opcode, state(c), log)
}

// arithmetic tries every operand of ADC or SBC, in binary and decimal.
func arithmetic(op byte, decimal, carry bool, line func(string)) {
	c := cpu.New()
	for a := range 256 {
		for m := range 256 {
			c.A, c.D, c.C, c.PC = byte(a), decimal, carry, 0
			if err := cpu.ExecuteBytes(c, []byte{op, byte(m)}); err != nil {
				line(err.Error())
				return
			}
			line(fmt.Sprintf("%02X,%02X: %s", a, m, state(c)))
		}
	}
}

func oneOpcode(op byte, r *random, line func(string)) {
	c := cpu.New()
	fill(c, r)
	for i := range opCases {
		scramble(c, r)
		v := r.next()
		c.Memory[c.PC] = op
		c.Memory[c.PC+1] = byte(v)
		c.Memory[c.PC+2] = byte(v >> 8)
		from := state(c)
		var d *device
		if i%2 == 1 {
			d = &device{}
		}
		line(fmt.Sprintf("%d: %02X %02X %02X %s -> %s", i, op, byte(v), byte(v>>8), from, step(c, d)))
	}
	line(memoryLine(c))
}

func streams(ops []byte, r *random, line func(string)) {
	c := cpu.New()
	fill(c, r)
	for i := range streamCases {
		scramble(c, r)
		n := r.below(8)
		bytes := make([]byte, 0, 8)
		for range n {
			v := r.next()
			if v>>8%16 == 0 {
				bytes = append(bytes, byte(v))
			} else {
				bytes = append(bytes, ops[v>>16%uint64(len(ops))])
			}
		}
		from := state(c)
		result := "ok"
		if err := cpu.ExecuteBytes(c, bytes); err != nil {
			result = err.Error()
		}
		line(fmt.Sprintf("%d: %s %s -> %s %s", i, hex(bytes), from, result, state(c)))
	}
	line(memoryLine(c))
}

func hex(bytes []byte) string {
	var s strings.Builder
	for _, b := range bytes {
		fmt.Fprintf(&s, "%02X", b)
	}
	return s.String()
}

func programs(ops []byte, r *random, line func(string)) {
	c := cpu.New()
	for i := range runCases {
		for j := 0; j < len(c.Memory); j += 4 {
			v := r.next()
			for k := range 4 {
				c.Memory[j+k] = ops[v>>(16*k)&0xffff%uint64(len(ops))]
			}
		}
		// One undocumented byte in most programs.
		at := r.below(65536)
		c.Memory[at] = byte(r.next())
		scramble(c, r)
		d := &device{}
		v := r.next()
		d.irq, d.irqFrom = v&1 != 0, c.Cycles+v>>8%400
		v = r.next()
		options := cpu.RunOptions{Limit: int(v>>8%300) + 1, Halts: v&1 != 0}
		if v&2 != 0 {
			options.Slice = int(v>>24%100) + 1
		}
		v = r.next()
		breakAt, pauseAt := byte(v>>8), byte(v>>16)
		if v&1 != 0 {
			options.Break = func(c *cpu.CPU) bool {
				fmt.Fprintf(&d.log, " b%04X", c.PC)
				return byte(c.PC) == breakAt
			}
		}
		if v&2 != 0 {
			options.Pause = func(c *cpu.CPU) bool {
				fmt.Fprintf(&d.log, " p%04X", c.PC)
				return byte(c.PC) == pauseAt
			}
		}
		from := state(c)
		d.attach(c)
		var res cpu.Result
		v = r.next()
		if v&1 != 0 {
			res = cpu.CallFromMemory(c, uint16(v>>16), options)
		} else {
			res = cpu.RunFromMemory(c, uint16(v>>16), options)
		}
		detach(c)
		line(fmt.Sprintf("%d: %s -> %s %02X %s%s", i, from, res.Stop, res.Opcode, state(c), d.log.String()))
		line(memoryLine(c))
	}
}

var pieces = []string{" ", ",", "\t", "$", "0x", "0X", "x", "0", "1", "9", "a", "F", "42", "fF", "g", "-", "é", "\n", "\r"}

func texts(r *random, line func(string)) {
	c := cpu.New()
	fill(c, r)
	for range textCases {
		scramble(c, r)
		line(cpu.FormatState(c))
		v := r.next()
		start := uint16(v)
		for _, s := range cpu.Disassemble(c, start, start+uint16(v>>16%40)) {
			line(s)
		}
		var text strings.Builder
		n := r.below(8)
		for range n {
			text.WriteString(pieces[r.below(uint64(len(pieces)))])
		}
		shown := strings.NewReplacer("\n", "\\n", "\r", "\\r", "\t", "\\t")
		if bytes, err := cpu.ParseHexBytes(text.String()); err != nil {
			line(shown.Replace(text.String() + " -> " + err.Error()))
		} else {
			line(shown.Replace(text.String()) + " -> " + hex(bytes))
		}
	}
	for _, s := range cpu.Disassemble(c, 0x0001, 0x0000) {
		line(s)
	}
}

// functional runs Klaus Dormann's test an instruction at a time. Its blocks
// follow each other, so one block by itself means running up to it.
func functional(t *trace, rom []byte) {
	c := cpu.New()
	c.HardwareBRK = true
	copy(c.Memory[:], rom)
	c.PC = 0x0400
	h := uint64(fnvBasis)
	for steps := 1; steps <= romLimit; steps++ {
		pc := c.PC
		res := cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Slice: 1})
		name := ""
		if t.only != "" || steps%romBlock == 0 || c.PC == pc || res.Stop == "unknown" {
			name = fmt.Sprintf("rom %d", (steps-1)/romBlock)
		}
		if t.only != "" && t.only == name {
			t.printf("%d: %04X %s %s\n", steps, pc, res.Stop, state(c))
		}
		v := uint64(c.PC) | uint64(c.A)<<16 | uint64(c.X)<<24 | uint64(c.Y)<<32 | uint64(c.S)<<40
		for i, on := range []bool{c.N, c.V, c.D, c.I, c.Z, c.C} {
			if on {
				v |= 1 << (48 + i)
			}
		}
		h = (h ^ v) * fnvPrime
		h = (h ^ h>>32 ^ c.Cycles) * fnvPrime
		done := c.PC == pc || res.Stop == "unknown"
		if t.only == "" && (steps%romBlock == 0 || done) {
			t.printf("%s: %016X\n", name, h)
			t.n++
		}
		if done {
			if t.only == "" {
				t.printf("rom end: PC=%04X %d instructions %d cycles %s\n", c.PC, steps, c.Cycles, memoryLine(c))
				t.n++
			}
			return
		}
	}
	t.printf("rom end: no trap\n")
}

func run(t *trace, rom []byte) {
	t.block("opcodes", func(_ *random, line func(string)) { opcodes(line) })
	t.block("corners", func(_ *random, line func(string)) { cornerCases(line) })
	for _, op := range []byte{0x69, 0xe9} {
		for v := range 4 {
			name := fmt.Sprintf("arithmetic %02X %d", op, v)
			t.block(name, func(_ *random, line func(string)) { arithmetic(op, v&2 != 0, v&1 != 0, line) })
		}
	}
	for op := range 256 {
		t.block(fmt.Sprintf("op %02X", op), func(r *random, line func(string)) { oneOpcode(byte(op), r, line) })
	}
	ops := legal()
	for i := range streamBlocks {
		t.block(fmt.Sprintf("bytes %d", i), func(r *random, line func(string)) { streams(ops, r, line) })
	}
	for i := range runBlocks {
		t.block(fmt.Sprintf("run %d", i), func(r *random, line func(string)) { programs(ops, r, line) })
	}
	for i := range textBlocks {
		t.block(fmt.Sprintf("text %d", i), func(r *random, line func(string)) { texts(r, line) })
	}
	if rom != nil && (t.only == "" || strings.HasPrefix(t.only, "rom ")) {
		functional(t, rom)
	}
	// The comparison asks for this line, so a trace cut short is not taken
	// for a whole one.
	if t.only == "" {
		t.printf("end: %d blocks\n", t.n)
	}
}

func main() {
	romPath := flag.String("rom", "", "the functional test binary")
	only := flag.String("block", "", "print the cases of this block in full")
	flag.Parse()
	var rom []byte
	if *romPath != "" {
		data, err := os.ReadFile(*romPath)
		if err != nil || len(data) != cpuMemory {
			fmt.Fprintf(os.Stderr, "cputrace: %s: %d bytes, want %d: %v\n", *romPath, len(data), cpuMemory, err)
			os.Exit(1)
		}
		rom = data
	}
	t := &trace{out: bufio.NewWriter(os.Stdout), only: *only}
	run(t, rom)
	if err := t.out.Flush(); err != nil {
		fmt.Fprintln(os.Stderr, "cputrace:", err)
		os.Exit(1)
	}
}

const cpuMemory = 0x10000
