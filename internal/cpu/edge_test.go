package cpu_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func TestDisassembleEveryAddressingMode(t *testing.T) {
	for _, tc := range []struct {
		bytes []byte
		want  string
	}{
		{[]byte{0xea}, "NOP"},
		{[]byte{0x0a}, "ASL A"},
		{[]byte{0xa9, 0x42}, "LDA #$42"},
		{[]byte{0xa5, 0x10}, "LDA $10"},
		{[]byte{0xb5, 0x10}, "LDA $10,X"},
		{[]byte{0xb6, 0x10}, "LDX $10,Y"},
		{[]byte{0xad, 0x34, 0x12}, "LDA $1234"},
		{[]byte{0xbd, 0x34, 0x12}, "LDA $1234,X"},
		{[]byte{0xb9, 0x34, 0x12}, "LDA $1234,Y"},
		{[]byte{0xa1, 0x10}, "LDA ($10,X)"},
		{[]byte{0xb1, 0x10}, "LDA ($10),Y"},
		{[]byte{0x6c, 0x34, 0x12}, "JMP ($1234)"},
		{[]byte{0xd0, 0x7f}, "BNE $0881"}, // forward: 0800 + 2 + 127
		{[]byte{0xd0, 0x80}, "BNE $0782"}, // backward: 0800 + 2 - 128
	} {
		c := cpu.New()
		copy(c.Memory[0x0800:], tc.bytes)
		lines := cpu.Disassemble(c, 0x0800, 0x0800)
		if len(lines) != 1 || !strings.HasSuffix(lines[0], tc.want) {
			t.Fatalf("% X: %q, want a line ending %q", tc.bytes, lines, tc.want)
		}
	}
}

func TestDisassembleWrapsAroundTheAddressSpace(t *testing.T) {
	c := cpu.New()
	for _, a := range []int{0xfffe, 0xffff, 0x0000, 0x0001} {
		c.Memory[a] = 0xea
	}
	lines := cpu.Disassemble(c, 0xfffe, 0x0001)
	if len(lines) != 4 || !strings.HasPrefix(lines[0], "$FFFE:") || !strings.HasPrefix(lines[3], "$0001:") {
		t.Fatalf("%q", lines)
	}
}

func TestDisassembleUnknownOpcodeIsData(t *testing.T) {
	c := cpu.New()
	c.Memory[0x0800] = 0x02
	lines := cpu.Disassemble(c, 0x0800, 0x0800)
	if len(lines) != 1 || !strings.HasSuffix(lines[0], ".BYTE $02") {
		t.Fatalf("%q", lines)
	}
}

func TestFormatStateShowsFlagsAndCycles(t *testing.T) {
	c := cpu.New()
	c.A, c.PC, c.Cycles = 0x80, 0x1234, 7
	c.N, c.Z = true, true
	if got := cpu.FormatState(c); got != "A=$80 N=1 Z=1 PC=$1234 CYC=7" {
		t.Fatalf("%q", got)
	}
	c.N, c.Z = false, false
	if got := cpu.FormatState(c); got != "A=$80 N=0 Z=0 PC=$1234 CYC=7" {
		t.Fatalf("%q", got)
	}
}

func TestParseHexBytesForms(t *testing.T) {
	got, err := cpu.ParseHexBytes("$41 0x42, 43\tFf")
	if err != nil || string(got) != "ABC\xff" {
		t.Fatalf("%q %v", got, err)
	}
	if got, err := cpu.ParseHexBytes("   "); err != nil || len(got) != 0 {
		t.Fatalf("blank: %q %v", got, err)
	}
	for _, bad := range []string{"123", "GG", "$", "4 5 xyz", "0x"} {
		if _, err := cpu.ParseHexBytes(bad); err == nil {
			t.Fatalf("%q accepted", bad)
		}
	}
}

func TestRotateTakesTheCarryIn(t *testing.T) {
	c := cpu.New()
	c.A, c.C = 0x40, true
	if err := cpu.ExecuteBytes(c, []byte{0x2a}); err != nil { // ROL A
		t.Fatal(err)
	}
	if c.A != 0x81 || c.C || !c.N {
		t.Fatalf("ROL: A=%02X C=%v N=%v", c.A, c.C, c.N)
	}
	c.A, c.C = 0x02, true
	if err := cpu.ExecuteBytes(c, []byte{0x6a}); err != nil { // ROR A
		t.Fatal(err)
	}
	if c.A != 0x81 || c.C || !c.N {
		t.Fatalf("ROR: A=%02X C=%v N=%v", c.A, c.C, c.N)
	}
	c.A, c.C = 0x01, false
	if err := cpu.ExecuteBytes(c, []byte{0x6a}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0 || !c.C || !c.Z {
		t.Fatalf("ROR to zero: A=%02X C=%v Z=%v", c.A, c.C, c.Z)
	}
}

func TestBranchCyclesBackwardAndAcrossAPage(t *testing.T) {
	c := cpu.New()
	c.PC = 0x0810
	c.Memory[0x0810], c.Memory[0x0811] = 0xd0, 0xf0 // BNE -16: back to $0802, same page
	if err := step(c); err != nil {
		t.Fatal(err)
	}
	if c.PC != 0x0802 || c.Cycles != 3 {
		t.Fatalf("same page: PC=%04X cycles=%d", c.PC, c.Cycles)
	}
	c = cpu.New()
	c.PC = 0x08f0
	c.Memory[0x08f0], c.Memory[0x08f1] = 0xd0, 0x20 // BNE +32: to $0912, next page
	if err := step(c); err != nil {
		t.Fatal(err)
	}
	if c.PC != 0x0912 || c.Cycles != 4 {
		t.Fatalf("page cross: PC=%04X cycles=%d", c.PC, c.Cycles)
	}
}

func TestStoreAndLoadGoThroughTheHooks(t *testing.T) {
	c := cpu.New()
	var seen []uint16
	c.OnStore = func(addr uint16, _ byte) { seen = append(seen, addr) }
	c.MapLoad = func(addr uint16) (byte, bool) { return 0x99, addr == 0x3000 }
	cpu.Store(c, 0x2000, 0x12)
	if c.Memory[0x2000] != 0x12 || len(seen) != 1 || seen[0] != 0x2000 {
		t.Fatalf("store: %02X %v", c.Memory[0x2000], seen)
	}
	if cpu.Load(c, 0x3000) != 0x99 || cpu.Load(c, 0x2000) != 0x12 {
		t.Fatal("load did not use MapLoad for 3000 and memory for 2000")
	}
}

func TestOpcodeCyclesOfUnknownOpcode(t *testing.T) {
	if _, ok := cpu.OpcodeCycles(0x02); ok {
		t.Fatal("undocumented opcode has cycles")
	}
	if n, ok := cpu.OpcodeCycles(0xea); !ok || n != 2 {
		t.Fatalf("NOP: %d %v", n, ok)
	}
}

// step runs the one instruction at PC through RunFromMemory.
func step(c *cpu.CPU) error {
	cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Slice: 1})
	return nil
}
