package opcode

import (
	"fmt"
	"strings"
)

func FormatState(c *CPU) string {
	n, z := 0, 0
	if c.N {
		n = 1
	}
	if c.Z {
		z = 1
	}
	return fmt.Sprintf("A=$%s N=%d Z=%d PC=$%s CYC=%d", hexByte(c.A), n, z, hexWord(c.PC), c.Cycles)
}

func hexOperand(value uint16, width int) string {
	if width > 2 {
		return "$" + hexWord(value)
	}
	return "$" + hexByte(byte(value))
}

func formatOperand(mode string, operand uint16, pc uint16, bytes int) string {
	switch mode {
	case "imp":
		return ""
	case "acc":
		return " A"
	case "imm":
		return " #" + hexOperand(operand, 2)
	case "zp":
		return " " + hexOperand(operand, 2)
	case "zpx":
		return " " + hexOperand(operand, 2) + ",X"
	case "zpy":
		return " " + hexOperand(operand, 2) + ",Y"
	case "abs":
		return " " + hexOperand(operand, 4)
	case "absx":
		return " " + hexOperand(operand, 4) + ",X"
	case "absy":
		return " " + hexOperand(operand, 4) + ",Y"
	case "indx":
		return " (" + hexOperand(operand, 2) + ",X)"
	case "indy":
		return " (" + hexOperand(operand, 2) + "),Y"
	case "ind":
		return " (" + hexOperand(operand, 4) + ")"
	case "rel":
		offset := int(operand)
		if operand >= 0x80 {
			offset = int(operand) - 256
		}
		target := uint16(int(pc) + bytes + offset)
		return " " + hexOperand(target, 4)
	default:
		return ""
	}
}

func listingBytes(copies []byte) string {
	parts := make([]string, len(copies))
	for i, value := range copies {
		parts[i] = hexByte(value)
	}
	return fmt.Sprintf("%-10s", strings.Join(parts, " "))
}

func listingLine(addr uint16, copies []byte, text string) string {
	return fmt.Sprintf("$%s: %s%s", hexWord(addr), listingBytes(copies), text)
}

func dataLine(c *CPU, addr uint16) string {
	value := c.Memory[addr]
	return listingLine(addr, []byte{value}, ".BYTE $"+hexByte(value))
}

func inListingRange(addr, start, end uint16) bool {
	if start <= end {
		return addr >= start && addr <= end
	}
	return addr >= start || addr <= end
}

func Disassemble(c *CPU, start, end uint16) []string {
	origin := start
	last := end
	var lines []string
	addr := origin
	steps := 0
	for inListingRange(addr, origin, last) && steps < MemorySize {
		op := c.Memory[addr]
		row := Lookup(op)
		if row == nil || row.Mnemonic == "" || row.Mode == "" {
			lines = append(lines, dataLine(c, addr))
			addr++
		} else {
			copies := make([]byte, row.Bytes)
			for i := 0; i < row.Bytes; i++ {
				copies[i] = c.Memory[addr+uint16(i)]
			}
			operand := operandFromCopies(copies)
			text := row.Mnemonic + formatOperand(row.Mode, operand, addr, row.Bytes)
			lines = append(lines, listingLine(addr, copies, text))
			addr += uint16(row.Bytes)
		}
		steps++
		if addr == origin {
			break
		}
	}
	return lines
}

func ParseHexBytes(line string) ([]byte, error) {
	fields := strings.FieldsFunc(strings.TrimSpace(line), func(r rune) bool {
		return r == ' ' || r == ',' || r == '\t'
	})
	var out []byte
	for _, token := range fields {
		if token == "" {
			continue
		}
		text := token
		if strings.HasPrefix(text, "$") {
			text = text[1:]
		} else if strings.HasPrefix(strings.ToLower(text), "0x") {
			text = text[2:]
		}
		if len(text) < 1 || len(text) > 2 {
			return nil, fmt.Errorf("invalid byte: %s", token)
		}
		for _, ch := range text {
			if (ch < '0' || ch > '9') && (ch < 'a' || ch > 'f') && (ch < 'A' || ch > 'F') {
				return nil, fmt.Errorf("invalid byte: %s", token)
			}
		}
		var value int
		_, err := fmt.Sscanf(text, "%x", &value)
		if err != nil {
			return nil, fmt.Errorf("invalid byte: %s", token)
		}
		out = append(out, byte(value))
	}
	return out, nil
}
