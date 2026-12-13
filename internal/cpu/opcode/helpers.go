package opcode

func LoadRegister(c *CPU, name string, value byte) {
	b := value
	switch name {
	case "a":
		c.A = b
	case "x":
		c.X = b
	default:
		c.Y = b
	}
	c.N = b&0x80 != 0
	c.Z = b == 0
}

func LoadAccumulator(c *CPU, value byte) {
	LoadRegister(c, "a", value)
}

func ZeroPageIndexed(operand uint16, index byte) byte {
	return byte(operand) + index
}

func AbsoluteIndexed(c *CPU, base uint16, index byte, extraOnCross bool) uint16 {
	start := base
	addr := start + uint16(index)
	if extraOnCross && start>>8 != addr>>8 {
		c.Cycles++
	}
	return addr
}

func ReadWordZeroPage(c *CPU, addr byte) uint16 {
	lo := addr
	hi := addr + 1
	return uint16(Load(c, uint16(lo))) | uint16(Load(c, uint16(hi)))<<8
}

// ADC adds value and carry into A. With D set it follows NMOS 6502 decimal
// mode (ADR 0057): A and C are BCD-corrected, Z comes from the binary sum,
// and N and V come from the intermediate result before the high-nibble fix.
func ADC(c *CPU, value byte) {
	if c.D {
		decimalADC(c, value)
		return
	}
	binaryADC(c, value)
}

func binaryADC(c *CPU, value byte) {
	sum := uint16(c.A) + uint16(value)
	if c.C {
		sum++
	}
	result := byte(sum)
	c.V = (c.A^result)&(value^result)&0x80 != 0
	c.C = sum > 0xff
	LoadAccumulator(c, result)
}

// SBC subtracts value and the borrow (inverted carry) from A. With D set A is
// BCD-corrected while N, V, Z, and C keep their binary values, as on NMOS.
func SBC(c *CPU, value byte) {
	a := c.A
	borrow := 0
	if !c.C {
		borrow = 1
	}
	binaryADC(c, ^value)
	if !c.D {
		return
	}
	lo := int(a&0x0f) - int(value&0x0f) - borrow
	if lo < 0 {
		lo = ((lo - 0x06) & 0x0f) - 0x10
	}
	full := int(a&0xf0) - int(value&0xf0) + lo
	if full < 0 {
		full -= 0x60
	}
	c.A = byte(full)
}

// decimalADC follows sequences 1 and 2 of Bruce Clark's "Decimal Mode in
// NMOS 6500 series" (6502.org, appendix A).
func decimalADC(c *CPU, value byte) {
	a := c.A
	carry := 0
	if c.C {
		carry = 1
	}
	lo := int(a&0x0f) + int(value&0x0f) + carry
	if lo >= 0x0a {
		lo = ((lo + 0x06) & 0x0f) + 0x10
	}
	signed := int(int8(a&0xf0)) + int(int8(value&0xf0)) + lo
	full := int(a&0xf0) + int(value&0xf0) + lo
	if full >= 0xa0 {
		full += 0x60
	}
	c.Z = byte(int(a)+int(value)+carry) == 0
	c.N = signed&0x80 != 0
	c.V = signed < -128 || signed > 127
	c.C = full >= 0x100
	c.A = byte(full)
}

func Compare(c *CPU, left, value byte) {
	result := left - value
	c.C = left >= value
	c.N = result&0x80 != 0
	c.Z = result == 0
}

func ALUAddress(c *CPU, operand uint16, mode string, extraOnCross bool) uint16 {
	switch mode {
	case "zp":
		return operand & 0xff
	case "zpx":
		return uint16(ZeroPageIndexed(operand, c.X))
	case "abs":
		return operand
	case "absx":
		return AbsoluteIndexed(c, operand, c.X, extraOnCross)
	case "absy":
		return AbsoluteIndexed(c, operand, c.Y, extraOnCross)
	case "indx":
		return ReadWordZeroPage(c, ZeroPageIndexed(operand, c.X))
	default:
		return AbsoluteIndexed(c, ReadWordZeroPage(c, byte(operand)), c.Y, extraOnCross)
	}
}

func ReadAlu(c *CPU, operand uint16, mode string, extraOnCross bool) byte {
	if mode == "imm" {
		return byte(operand)
	}
	return Load(c, ALUAddress(c, operand, mode, extraOnCross))
}

func ReadModifyWrite(c *CPU, operand uint16, mode string, transform func(*CPU, byte) byte) byte {
	addr := ALUAddress(c, operand, mode, false)
	result := transform(c, Load(c, addr))
	Store(c, addr, result)
	return result
}

func setNZ(c *CPU, value byte) byte {
	c.N = value&0x80 != 0
	c.Z = value == 0
	return value
}

func AndOp(c *CPU, value byte) {
	LoadAccumulator(c, c.A&value)
}

func OraOp(c *CPU, value byte) {
	LoadAccumulator(c, c.A|value)
}

func EorOp(c *CPU, value byte) {
	LoadAccumulator(c, c.A^value)
}

func BitTest(c *CPU, value byte) {
	c.N = value&0x80 != 0
	c.V = value&0x40 != 0
	c.Z = c.A&value == 0
}

func ASLByte(c *CPU, value byte) byte {
	c.C = value&0x80 != 0
	return setNZ(c, value<<1)
}

func LSRByte(c *CPU, value byte) byte {
	c.C = value&0x01 != 0
	return setNZ(c, value>>1)
}

func ROLByte(c *CPU, value byte) byte {
	carryIn := byte(0)
	if c.C {
		carryIn = 1
	}
	c.C = value&0x80 != 0
	return setNZ(c, value<<1|carryIn)
}

func RORByte(c *CPU, value byte) byte {
	carryIn := byte(0)
	if c.C {
		carryIn = 0x80
	}
	c.C = value&0x01 != 0
	return setNZ(c, value>>1|carryIn)
}

func INCByte(c *CPU, value byte) byte {
	return setNZ(c, value+1)
}

func DECByte(c *CPU, value byte) byte {
	return setNZ(c, value-1)
}

func signedOffset(operand uint16) int {
	b := byte(operand)
	if b >= 0x80 {
		return int(b) - 0x100
	}
	return int(b)
}

func Branch(c *CPU, operand uint16, taken bool) {
	next := c.PC + 2
	target := uint16(int(next) + signedOffset(operand))
	if !taken {
		c.PC = next
		return
	}
	c.PC = target
	c.Cycles++
	if next>>8 != target>>8 {
		c.Cycles++
	}
}

func Push(c *CPU, value byte) {
	c.Memory[stackPage+uint16(c.S)] = value
	c.S--
}

func Pull(c *CPU) byte {
	c.S++
	return c.Memory[stackPage+uint16(c.S)]
}

func PackStatus(c *CPU) byte {
	status := byte(0x30)
	if c.C {
		status |= 0x01
	}
	if c.Z {
		status |= 0x02
	}
	if c.I {
		status |= 0x04
	}
	if c.D {
		status |= 0x08
	}
	if c.V {
		status |= 0x40
	}
	if c.N {
		status |= 0x80
	}
	return status
}

func UnpackStatus(c *CPU, value byte) {
	c.C = value&0x01 != 0
	c.Z = value&0x02 != 0
	c.I = value&0x04 != 0
	c.D = value&0x08 != 0
	c.V = value&0x40 != 0
	c.N = value&0x80 != 0
}

func ReadWordSamePage(c *CPU, addr uint16) uint16 {
	high := addr&0xff00 | uint16(byte(addr)+1)
	return uint16(Load(c, addr)) | uint16(Load(c, high))<<8
}

func ApplyRead(mode string, extra bool, apply func(*CPU, byte)) func(*CPU, uint16) {
	return func(c *CPU, operand uint16) {
		apply(c, ReadAlu(c, operand, mode, extra))
	}
}

func ApplyCompare(register, mode string, extra bool) func(*CPU, uint16) {
	return func(c *CPU, operand uint16) {
		var left byte
		switch register {
		case "x":
			left = c.X
		case "y":
			left = c.Y
		default:
			left = c.A
		}
		Compare(c, left, ReadAlu(c, operand, mode, extra))
	}
}

func ApplyRmw(mode string, transform func(*CPU, byte) byte) func(*CPU, uint16) {
	return func(c *CPU, operand uint16) {
		ReadModifyWrite(c, operand, mode, transform)
	}
}

func ApplyAcc(transform func(*CPU, byte) byte) func(*CPU, uint16) {
	return func(c *CPU, _ uint16) {
		c.A = transform(c, c.A)
	}
}
