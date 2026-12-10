package branches

import "github.com/codemonkeyking/sixtyfiveohtwo/internal/cpu/opcode"

func init() {
	r := opcode.Register
	r(0x10, opcode.Row{Bytes: 2, Cycles: 2, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Branch(c, operand, !c.N)
	}, Missing: "incomplete BPL (10 needs an operand byte)", Mnemonic: "BPL", Mode: "rel"})
	r(0x30, opcode.Row{Bytes: 2, Cycles: 2, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Branch(c, operand, c.N)
	}, Missing: "incomplete BMI (30 needs an operand byte)", Mnemonic: "BMI", Mode: "rel"})
	r(0x50, opcode.Row{Bytes: 2, Cycles: 2, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Branch(c, operand, !c.V)
	}, Missing: "incomplete BVC (50 needs an operand byte)", Mnemonic: "BVC", Mode: "rel"})
	r(0x70, opcode.Row{Bytes: 2, Cycles: 2, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Branch(c, operand, c.V)
	}, Missing: "incomplete BVS (70 needs an operand byte)", Mnemonic: "BVS", Mode: "rel"})
	r(0x90, opcode.Row{Bytes: 2, Cycles: 2, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Branch(c, operand, !c.C)
	}, Missing: "incomplete BCC (90 needs an operand byte)", Mnemonic: "BCC", Mode: "rel"})
	r(0xb0, opcode.Row{Bytes: 2, Cycles: 2, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Branch(c, operand, c.C)
	}, Missing: "incomplete BCS (B0 needs an operand byte)", Mnemonic: "BCS", Mode: "rel"})
	r(0xd0, opcode.Row{Bytes: 2, Cycles: 2, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Branch(c, operand, !c.Z)
	}, Missing: "incomplete BNE (D0 needs an operand byte)", Mnemonic: "BNE", Mode: "rel"})
	r(0xf0, opcode.Row{Bytes: 2, Cycles: 2, Flow: true, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Branch(c, operand, c.Z)
	}, Missing: "incomplete BEQ (F0 needs an operand byte)", Mnemonic: "BEQ", Mode: "rel"})
}
