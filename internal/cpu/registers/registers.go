package registers

import "github.com/codemonkeyking/sixfiveohtwo/internal/cpu/opcode"

func init() {
	r := opcode.Register
	r(0xa9, opcode.Row{Bytes: 2, Cycles: 2, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadAccumulator(c, byte(operand))
	}, Missing: "incomplete LDA #oper (A9 needs an operand byte)", Mnemonic: "LDA", Mode: "imm"})
	r(0xa5, opcode.Row{Bytes: 2, Cycles: 3, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadAccumulator(c, opcode.Load(c, uint16(byte(operand))))
	}, Missing: "incomplete LDA zero page (A5 needs an operand byte)", Mnemonic: "LDA", Mode: "zp"})
	r(0xad, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadAccumulator(c, opcode.Load(c, operand))
	}, Missing: "incomplete LDA absolute (AD needs two operand bytes)", Mnemonic: "LDA", Mode: "abs"})
	r(0x85, opcode.Row{Bytes: 2, Cycles: 3, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, uint16(byte(operand)), c.A)
	}, Missing: "incomplete STA zero page (85 needs an operand byte)", Mnemonic: "STA", Mode: "zp"})
	r(0x8d, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, operand, c.A)
	}, Missing: "incomplete STA absolute (8D needs two operand bytes)", Mnemonic: "STA", Mode: "abs"})
	r(0xa2, opcode.Row{Bytes: 2, Cycles: 2, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadRegister(c, "x", byte(operand))
	}, Missing: "incomplete LDX #oper (A2 needs an operand byte)", Mnemonic: "LDX", Mode: "imm"})
	r(0xa6, opcode.Row{Bytes: 2, Cycles: 3, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadRegister(c, "x", opcode.Load(c, uint16(byte(operand))))
	}, Missing: "incomplete LDX zero page (A6 needs an operand byte)", Mnemonic: "LDX", Mode: "zp"})
	r(0xae, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadRegister(c, "x", opcode.Load(c, operand))
	}, Missing: "incomplete LDX absolute (AE needs two operand bytes)", Mnemonic: "LDX", Mode: "abs"})
	r(0xa0, opcode.Row{Bytes: 2, Cycles: 2, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadRegister(c, "y", byte(operand))
	}, Missing: "incomplete LDY #oper (A0 needs an operand byte)", Mnemonic: "LDY", Mode: "imm"})
	r(0xa4, opcode.Row{Bytes: 2, Cycles: 3, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadRegister(c, "y", opcode.Load(c, uint16(byte(operand))))
	}, Missing: "incomplete LDY zero page (A4 needs an operand byte)", Mnemonic: "LDY", Mode: "zp"})
	r(0xac, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadRegister(c, "y", opcode.Load(c, operand))
	}, Missing: "incomplete LDY absolute (AC needs two operand bytes)", Mnemonic: "LDY", Mode: "abs"})
	r(0x86, opcode.Row{Bytes: 2, Cycles: 3, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, uint16(byte(operand)), c.X)
	}, Missing: "incomplete STX zero page (86 needs an operand byte)", Mnemonic: "STX", Mode: "zp"})
	r(0x8e, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, operand, c.X)
	}, Missing: "incomplete STX absolute (8E needs two operand bytes)", Mnemonic: "STX", Mode: "abs"})
	r(0x84, opcode.Row{Bytes: 2, Cycles: 3, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, uint16(byte(operand)), c.Y)
	}, Missing: "incomplete STY zero page (84 needs an operand byte)", Mnemonic: "STY", Mode: "zp"})
	r(0x8c, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, operand, c.Y)
	}, Missing: "incomplete STY absolute (8C needs two operand bytes)", Mnemonic: "STY", Mode: "abs"})
	r(0xb5, opcode.Row{Bytes: 2, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadAccumulator(c, opcode.Load(c, uint16(opcode.ZeroPageIndexed(operand, c.X))))
	}, Missing: "incomplete LDA zero page,X (B5 needs an operand byte)", Mnemonic: "LDA", Mode: "zpx"})
	r(0x95, opcode.Row{Bytes: 2, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, uint16(opcode.ZeroPageIndexed(operand, c.X)), c.A)
	}, Missing: "incomplete STA zero page,X (95 needs an operand byte)", Mnemonic: "STA", Mode: "zpx"})
	r(0xb4, opcode.Row{Bytes: 2, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadRegister(c, "y", opcode.Load(c, uint16(opcode.ZeroPageIndexed(operand, c.X))))
	}, Missing: "incomplete LDY zero page,X (B4 needs an operand byte)", Mnemonic: "LDY", Mode: "zpx"})
	r(0x94, opcode.Row{Bytes: 2, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, uint16(opcode.ZeroPageIndexed(operand, c.X)), c.Y)
	}, Missing: "incomplete STY zero page,X (94 needs an operand byte)", Mnemonic: "STY", Mode: "zpx"})
	r(0xb6, opcode.Row{Bytes: 2, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.LoadRegister(c, "x", opcode.Load(c, uint16(opcode.ZeroPageIndexed(operand, c.Y))))
	}, Missing: "incomplete LDX zero page,Y (B6 needs an operand byte)", Mnemonic: "LDX", Mode: "zpy"})
	r(0x96, opcode.Row{Bytes: 2, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		opcode.Store(c, uint16(opcode.ZeroPageIndexed(operand, c.Y)), c.X)
	}, Missing: "incomplete STX zero page,Y (96 needs an operand byte)", Mnemonic: "STX", Mode: "zpy"})
	r(0xbd, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.AbsoluteIndexed(c, operand, c.X, true)
		opcode.LoadAccumulator(c, opcode.Load(c, addr))
	}, Missing: "incomplete LDA absolute,X (BD needs two operand bytes)", Mnemonic: "LDA", Mode: "absx"})
	r(0xb9, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.AbsoluteIndexed(c, operand, c.Y, true)
		opcode.LoadAccumulator(c, opcode.Load(c, addr))
	}, Missing: "incomplete LDA absolute,Y (B9 needs two operand bytes)", Mnemonic: "LDA", Mode: "absy"})
	r(0xbe, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.AbsoluteIndexed(c, operand, c.Y, true)
		opcode.LoadRegister(c, "x", opcode.Load(c, addr))
	}, Missing: "incomplete LDX absolute,Y (BE needs two operand bytes)", Mnemonic: "LDX", Mode: "absy"})
	r(0xbc, opcode.Row{Bytes: 3, Cycles: 4, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.AbsoluteIndexed(c, operand, c.X, true)
		opcode.LoadRegister(c, "y", opcode.Load(c, addr))
	}, Missing: "incomplete LDY absolute,X (BC needs two operand bytes)", Mnemonic: "LDY", Mode: "absx"})
	r(0x9d, opcode.Row{Bytes: 3, Cycles: 5, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.AbsoluteIndexed(c, operand, c.X, false)
		opcode.Store(c, addr, c.A)
	}, Missing: "incomplete STA absolute,X (9D needs two operand bytes)", Mnemonic: "STA", Mode: "absx"})
	r(0x99, opcode.Row{Bytes: 3, Cycles: 5, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.AbsoluteIndexed(c, operand, c.Y, false)
		opcode.Store(c, addr, c.A)
	}, Missing: "incomplete STA absolute,Y (99 needs two operand bytes)", Mnemonic: "STA", Mode: "absy"})
	r(0xa1, opcode.Row{Bytes: 2, Cycles: 6, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.ReadWordZeroPage(c, opcode.ZeroPageIndexed(operand, c.X))
		opcode.LoadAccumulator(c, opcode.Load(c, addr))
	}, Missing: "incomplete LDA (indirect,X) (A1 needs an operand byte)", Mnemonic: "LDA", Mode: "indx"})
	r(0x81, opcode.Row{Bytes: 2, Cycles: 6, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.ReadWordZeroPage(c, opcode.ZeroPageIndexed(operand, c.X))
		opcode.Store(c, addr, c.A)
	}, Missing: "incomplete STA (indirect,X) (81 needs an operand byte)", Mnemonic: "STA", Mode: "indx"})
	r(0xb1, opcode.Row{Bytes: 2, Cycles: 5, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.AbsoluteIndexed(c, opcode.ReadWordZeroPage(c, byte(operand)), c.Y, true)
		opcode.LoadAccumulator(c, opcode.Load(c, addr))
	}, Missing: "incomplete LDA (indirect),Y (B1 needs an operand byte)", Mnemonic: "LDA", Mode: "indy"})
	r(0x91, opcode.Row{Bytes: 2, Cycles: 6, Execute: func(c *opcode.CPU, operand uint16) {
		addr := opcode.AbsoluteIndexed(c, opcode.ReadWordZeroPage(c, byte(operand)), c.Y, false)
		opcode.Store(c, addr, c.A)
	}, Missing: "incomplete STA (indirect),Y (91 needs an operand byte)", Mnemonic: "STA", Mode: "indy"})
	r(0x8a, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.LoadRegister(c, "a", c.X)
	}, Missing: "incomplete TXA", Mnemonic: "TXA", Mode: "imp"})
	r(0x98, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.LoadRegister(c, "a", c.Y)
	}, Missing: "incomplete TYA", Mnemonic: "TYA", Mode: "imp"})
	r(0x9a, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) {
		c.S = c.X
	}, Missing: "incomplete TXS", Mnemonic: "TXS", Mode: "imp"})
	r(0xa8, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.LoadRegister(c, "y", c.A)
	}, Missing: "incomplete TAY", Mnemonic: "TAY", Mode: "imp"})
	r(0xaa, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.LoadRegister(c, "x", c.A)
	}, Missing: "incomplete TAX", Mnemonic: "TAX", Mode: "imp"})
	r(0xba, opcode.Row{Bytes: 1, Cycles: 2, Execute: func(c *opcode.CPU, _ uint16) {
		opcode.LoadRegister(c, "x", c.S)
	}, Missing: "incomplete TSX", Mnemonic: "TSX", Mode: "imp"})
}
