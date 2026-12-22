package opcode

import "fmt"

const MemorySize = 0x10000
const goLimit = 1048576
const stackPage = 0x0100

// CPU is the NMOS 6502 processor state.
type CPU struct {
	A, X, Y, S       byte
	PC               uint16
	C, Z, I, D, V, N bool
	Cycles           uint64
	// HardwareBRK makes BRK take the interrupt sequence of an NMOS 6502:
	// push PC+2 and the status with B set, set I, and jump through $FFFE.
	// Off (the default), BRK is a one-byte stop (ADR 0009).
	HardwareBRK bool
	// IRQ reports whether a device holds the IRQ line. Nil means no device
	// can interrupt. RunFromMemory samples it before each instruction
	// (ADR 0113).
	IRQ func() bool
	// Halted is set by a device store that stopped the processor for a
	// while; RunFromMemory clears it (see RunOptions.Halts).
	Halted   bool
	Memory   [MemorySize]byte
	OnStore  func(addr uint16, value byte)
	MapLoad  func(addr uint16) (byte, bool)
	MapStore func(addr uint16, value byte) bool
}

// Load reads addr, using MapLoad when it handles the address.
func Load(c *CPU, addr uint16) byte {
	if c.MapLoad != nil {
		if value, ok := c.MapLoad(addr); ok {
			return value
		}
	}
	return c.Memory[addr]
}

// Store writes value at addr and notifies OnStore when set.
func Store(c *CPU, addr uint16, value byte) {
	if c.MapStore != nil && c.MapStore(addr, value) {
		if c.OnStore != nil {
			c.OnStore(addr, value)
		}
		return
	}
	c.Memory[addr] = value
	if c.OnStore != nil {
		c.OnStore(addr, value)
	}
}

// Row is one decode-table entry.
type Row struct {
	Bytes    int
	Cycles   int
	Execute  func(*CPU, uint16)
	Flow     bool
	Missing  string
	Mnemonic string
	Mode     string
}

var table [256]*Row

// Register adds an opcode. Duplicate opcodes panic.
func Register(op byte, row Row) {
	if table[op] != nil {
		panic(fmt.Sprintf("duplicate opcode $%02X", op))
	}
	copyRow := row
	table[op] = &copyRow
}

// Lookup returns the row for op, or nil.
func Lookup(op byte) *Row {
	return table[op]
}

// Count returns the number of registered opcodes.
func Count() int {
	n := 0
	for _, row := range table {
		if row != nil {
			n++
		}
	}
	return n
}

// New returns a reset processor.
func New() *CPU {
	return &CPU{S: 0xff}
}

func hexByte(value byte) string {
	return fmt.Sprintf("%02X", value)
}

func hexWord(value uint16) string {
	return fmt.Sprintf("%04X", value)
}
