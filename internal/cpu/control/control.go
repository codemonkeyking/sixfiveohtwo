package control

import "github.com/codemonkeyking/sixfiveohtwo/internal/cpu/opcode"

func init() {
	r := opcode.Register
	r(0x00, opcode.Row{Bytes: 1, Cycles: 7, Flow: true, Execute: func(c *opcode.CPU, _ uint16) {
		if !c.HardwareBRK {
			c.PC++
			return
		}
		ret := c.PC + 2
		opcode.Push(c, byte(ret>>8))
		opcode.Push(c, byte(ret))
		opcode.Push(c, opcode.PackStatus(c))
		c.I = true
		c.PC = uint16(opcode.Load(c, 0xfffe)) | uint16(opcode.Load(c, 0xffff))<<8
	}, Missing: "incomplete BRK", Mnemonic: "BRK", Mode: "imp"})
	r(0x08, opcode.Row{Bytes: 1, Cycles: 3, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.Push(c, opcode.PackStatus(c))
	}, Missing: "incomplete PHP", Mnemonic: "PHP", Mode: "imp"})
	r(0x20, opcode.Row{Bytes: 3, Cycles: 6, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		ret := c.PC + 2
		opcode.Push(c, byte(ret>>8))
		opcode.Push(c, byte(ret))
		c.PC = operand
	}, Missing: "incomplete JSR", Mnemonic: "JSR", Mode: "abs"})
	r(0x28, opcode.Row{Bytes: 1, Cycles: 4, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.UnpackStatus(c, opcode.Pull(c))
	}, Missing: "incomplete PLP", Mnemonic: "PLP", Mode: "imp"})
	r(0x40, opcode.Row{Bytes: 1, Cycles: 6, Flow: true, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.UnpackStatus(c, opcode.Pull(c))
		low := opcode.Pull(c)
		high := opcode.Pull(c)
		c.PC = uint16(high)<<8 | uint16(low)
	}, Missing: "incomplete RTI", Mnemonic: "RTI", Mode: "imp"})
	r(0x48, opcode.Row{Bytes: 1, Cycles: 3, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.Push(c, c.A)
	}, Missing: "incomplete PHA", Mnemonic: "PHA", Mode: "imp"})
	r(0x4c, opcode.Row{Bytes: 3, Cycles: 3, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		c.PC = operand
	}, Missing: "incomplete JMP absolute", Mnemonic: "JMP", Mode: "abs"})
	r(0x60, opcode.Row{Bytes: 1, Cycles: 6, Flow: true, Execute: func(c *opcode.CPU, _ uint16) {
		low := opcode.Pull(c)
		high := opcode.Pull(c)
		c.PC = uint16(high)<<8 | uint16(low) + 1
	}, Missing: "incomplete RTS", Mnemonic: "RTS", Mode: "imp"})
	r(0x68, opcode.Row{Bytes: 1, Cycles: 4, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.LoadAccumulator(c, opcode.Pull(c))
	}, Missing: "incomplete PLA", Mnemonic: "PLA", Mode: "imp"})
	r(0x6c, opcode.Row{Bytes: 3, Cycles: 5, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		c.PC = opcode.ReadWordSamePage(c, operand)
	}, Missing: "incomplete JMP indirect", Mnemonic: "JMP", Mode: "ind"})
	r(0xea, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(*opcode.CPU, uint16) {}, Missing: "incomplete NOP", Mnemonic: "NOP", Mode: "imp"})
}
