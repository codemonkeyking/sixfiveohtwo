package cpu

import (
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu/opcode"

	_ "github.com/codemonkeyking/sixfiveohtwo/internal/cpu/branches"
	_ "github.com/codemonkeyking/sixfiveohtwo/internal/cpu/control"
	_ "github.com/codemonkeyking/sixfiveohtwo/internal/cpu/flags"
	_ "github.com/codemonkeyking/sixfiveohtwo/internal/cpu/math"
	_ "github.com/codemonkeyking/sixfiveohtwo/internal/cpu/registers"
)

// CPU is the public processor.
type CPU = opcode.CPU

// Result is a GO stop.
type Result = opcode.Result

// RunOptions configures RunFromMemory.
type RunOptions = opcode.RunOptions

func New() *CPU {
	return opcode.New()
}

func ExecuteBytes(c *CPU, bytes []byte) error {
	return opcode.ExecuteBytes(c, bytes)
}

func CallFromMemory(c *CPU, addr uint16, options RunOptions) Result {
	return opcode.CallFromMemory(c, addr, options)
}

func RunFromMemory(c *CPU, resume uint16, options RunOptions) Result {
	return opcode.RunFromMemory(c, resume, options)
}

func FormatState(c *CPU) string {
	return opcode.FormatState(c)
}

func Disassemble(c *CPU, start, end uint16) []string {
	return opcode.Disassemble(c, start, end)
}

func ParseHexBytes(line string) ([]byte, error) {
	return opcode.ParseHexBytes(line)
}

func OpcodeCount() int {
	return opcode.Count()
}

// OpcodeCycles returns the registered base cycle cost for op.
func OpcodeCycles(op byte) (int, bool) {
	row := opcode.Lookup(op)
	if row == nil {
		return 0, false
	}
	return row.Cycles, true
}

func Store(c *CPU, addr uint16, value byte) {
	opcode.Store(c, addr, value)
}

func Load(c *CPU, addr uint16) byte {
	return opcode.Load(c, addr)
}
