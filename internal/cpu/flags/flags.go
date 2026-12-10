package flags

import "github.com/codemonkeyking/sixtyfiveohtwo/internal/cpu/opcode"

func init() {
	r := opcode.Register
	r(0x18, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) { c.C = false }, Missing: "incomplete CLC", Mnemonic: "CLC", Mode: "imp"})
	r(0x38, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) { c.C = true }, Missing: "incomplete SEC", Mnemonic: "SEC", Mode: "imp"})
	r(0x58, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) { c.I = false }, Missing: "incomplete CLI", Mnemonic: "CLI", Mode: "imp"})
	r(0x78, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) { c.I = true }, Missing: "incomplete SEI", Mnemonic: "SEI", Mode: "imp"})
	r(0xb8, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) { c.V = false }, Missing: "incomplete CLV", Mnemonic: "CLV", Mode: "imp"})
	r(0xd8, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) { c.D = false }, Missing: "incomplete CLD", Mnemonic: "CLD", Mode: "imp"})
	r(0xf8, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) { c.D = true }, Missing: "incomplete SED", Mnemonic: "SED", Mode: "imp"})
}
