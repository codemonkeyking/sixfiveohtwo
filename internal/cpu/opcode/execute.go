package opcode

import "fmt"

type instruction struct {
	copies  []byte
	opcode  byte
	operand uint16
	row     *Row
}

func operandFromCopies(copies []byte) uint16 {
	if len(copies) < 2 {
		return 0
	}
	if len(copies) == 2 {
		return uint16(copies[1])
	}
	return uint16(copies[1]) | uint16(copies[2])<<8
}

func OperandFromMemory(c *CPU, pc uint16, bytes int) uint16 {
	if bytes < 2 {
		return 0
	}
	lo := Load(c, pc+1)
	if bytes == 2 {
		return uint16(lo)
	}
	hi := Load(c, pc+2)
	return uint16(lo) | uint16(hi)<<8
}

func decode(bytes []byte) ([]instruction, error) {
	var instructions []instruction
	i := 0
	for i < len(bytes) {
		op := bytes[i]
		row := Lookup(op)
		if row == nil {
			return nil, fmt.Errorf("unimplemented opcode $%s", hexByte(op))
		}
		if i+row.Bytes > len(bytes) {
			return nil, fmt.Errorf("%s", row.Missing)
		}
		copies := append([]byte(nil), bytes[i:i+row.Bytes]...)
		instructions = append(instructions, instruction{
			copies:  copies,
			opcode:  op,
			operand: operandFromCopies(copies),
			row:     row,
		})
		i += row.Bytes
	}
	return instructions, nil
}

func applyInstruction(c *CPU, row *Row, operand uint16, pc uint16) {
	row.Execute(c, operand)
	c.Cycles += uint64(row.Cycles)
	if !row.Flow {
		c.PC = pc + uint16(row.Bytes)
	}
}

// ExecuteBytes decodes then runs a byte stream. On decode error the CPU is unchanged.
func ExecuteBytes(c *CPU, bytes []byte) error {
	instructions, err := decode(bytes)
	if err != nil {
		return err
	}
	for _, inst := range instructions {
		pc := c.PC
		for index, value := range inst.copies {
			c.Memory[pc+uint16(index)] = value
		}
		applyInstruction(c, inst.row, inst.operand, pc)
	}
	return nil
}

// Result is a GO stop.
type Result struct {
	Opcode byte
	Stop   string
}

type RunOptions struct {
	Limit int
	Slice int
	// Halts asks for a "halt" stop after an instruction that set
	// CPU.Halted, so the host can pace the program. Without it the run
	// goes on.
	Halts bool
	Break func(*CPU) bool
	Pause func(*CPU) bool
}

func (o RunOptions) limit() int {
	if o.Limit == 0 {
		return goLimit
	}
	return o.Limit
}

// CallFromMemory pushes a fake return and runs until resume.
func CallFromMemory(c *CPU, addr uint16, options RunOptions) Result {
	resume := c.PC
	ret := resume - 1
	Push(c, byte(ret>>8))
	Push(c, byte(ret))
	c.PC = addr
	return RunFromMemory(c, resume, options)
}

const (
	statusB   = 0x10
	irqCycles = 7
)

// Interrupt pushes ret and status, sets I, and loads PC from $FFFE.
func Interrupt(c *CPU, ret uint16, status byte) {
	Push(c, byte(ret>>8))
	Push(c, byte(ret))
	Push(c, status)
	c.I = true
	c.PC = uint16(Load(c, 0xfffe)) | uint16(Load(c, 0xffff))<<8
}

// RunFromMemory executes from PC until RTS to resume, BRK, unknown, pause, break, halt, slice, or limit.
// An asserted IRQ is taken between instructions and counts as a step.
// A program that runs Limit instructions without another stop ends with Stop "limit".
func RunFromMemory(c *CPU, resume uint16, options RunOptions) Result {
	limit := options.limit()
	steps := 0
	for steps < limit {
		if steps > 0 && c.PC == resume {
			return Result{Stop: "rts"}
		}
		// Before Break and Pause, so they see each address once.
		if c.IRQ != nil && !c.I && c.IRQ() {
			Interrupt(c, c.PC, PackStatus(c)&^statusB)
			c.Cycles += irqCycles
			steps++
			continue
		}
		pc := c.PC
		if options.Break != nil && options.Break(c) {
			return Result{Opcode: Load(c, pc), Stop: "break"}
		}
		if options.Pause != nil && options.Pause(c) {
			return Result{Opcode: Load(c, pc), Stop: "pause"}
		}
		op := Load(c, pc)
		row := Lookup(op)
		if row == nil {
			return Result{Opcode: op, Stop: "unknown"}
		}
		operand := OperandFromMemory(c, pc, row.Bytes)
		applyInstruction(c, row, operand, pc)
		if op == 0x00 && !c.HardwareBRK {
			return Result{Opcode: op, Stop: "brk"}
		}
		steps++
		if c.Halted {
			c.Halted = false
			if options.Halts && c.PC != resume {
				return Result{Stop: "halt"}
			}
		}
		if options.Slice != 0 && steps >= options.Slice {
			if c.PC == resume {
				return Result{Stop: "rts"}
			}
			return Result{Stop: "slice"}
		}
	}
	return Result{Stop: "limit"}
}
