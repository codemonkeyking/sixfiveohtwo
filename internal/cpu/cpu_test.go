package cpu_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func TestExecuteUnknownLeavesState(t *testing.T) {
	c := cpu.New()
	c.A = 0x11
	c.PC = 0x0800
	c.Cycles = 7
	err := cpu.ExecuteBytes(c, []byte{0x02})
	if err == nil || !strings.Contains(err.Error(), "$02") {
		t.Fatalf("error %v", err)
	}
	if c.A != 0x11 || c.PC != 0x0800 || c.Cycles != 7 || c.Memory[0x0800] != 0 {
		t.Fatalf("processor mutated: A=%02X PC=%04X CYC=%d mem=%02X", c.A, c.PC, c.Cycles, c.Memory[0x0800])
	}
}

func TestMemoryWrapOnStore(t *testing.T) {
	c := cpu.New()
	c.A = 0x42
	if err := cpu.ExecuteBytes(c, []byte{0x8d, 0xff, 0xff}); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0xffff] != 0x42 {
		t.Fatalf("got %02X", c.Memory[0xffff])
	}
	if c.PC != 3 {
		t.Fatalf("pc %04X", c.PC)
	}
}

func TestStoreNotifiesOnSTA(t *testing.T) {
	c := cpu.New()
	var gotAddr uint16
	var gotValue byte
	var n int
	c.OnStore = func(addr uint16, value byte) {
		n++
		gotAddr = addr
		gotValue = value
	}
	c.A = 0x41
	if err := cpu.ExecuteBytes(c, []byte{0x8d, 0x00, 0x04}); err != nil {
		t.Fatal(err)
	}
	if n != 1 || gotAddr != 0x0400 || gotValue != 0x41 {
		t.Fatalf("n=%d addr=%04X val=%02X", n, gotAddr, gotValue)
	}
}

func TestLDADoesNotNotifyStore(t *testing.T) {
	c := cpu.New()
	n := 0
	c.OnStore = func(uint16, byte) { n++ }
	c.Memory[0x0400] = 0x42
	if err := cpu.ExecuteBytes(c, []byte{0xad, 0x00, 0x04}); err != nil {
		t.Fatal(err)
	}
	if n != 0 || c.A != 0x42 {
		t.Fatalf("n=%d A=%02X", n, c.A)
	}
}

func TestMapStoreSkipsMain(t *testing.T) {
	c := cpu.New()
	var saw uint16
	c.MapStore = func(addr uint16, value byte) bool {
		if addr == 0x2000 {
			saw = uint16(value)
			return true
		}
		return false
	}
	c.A = 0xaa
	if err := cpu.ExecuteBytes(c, []byte{0x8d, 0x00, 0x20}); err != nil {
		t.Fatal(err)
	}
	if saw != 0xaa {
		t.Fatalf("map %04X", saw)
	}
	if c.Memory[0x2000] != 0 {
		t.Fatalf("main %02X", c.Memory[0x2000])
	}
}

func TestMapLoadReadsAux(t *testing.T) {
	c := cpu.New()
	c.MapLoad = func(addr uint16) (byte, bool) {
		if addr == 0x2000 {
			return 0x5a, true
		}
		return 0, false
	}
	c.Memory[0x2000] = 0x11
	if err := cpu.ExecuteBytes(c, []byte{0xad, 0x00, 0x20}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0x5a {
		t.Fatalf("A %02X", c.A)
	}
}

func TestLDAImmediate(t *testing.T) {
	c := cpu.New()
	if err := cpu.ExecuteBytes(c, []byte{0xa9, 0x42}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0x42 || c.Z || !c.N == false && c.A&0x80 != 0 {
		t.Fatalf("A=%02X Z=%v N=%v", c.A, c.Z, c.N)
	}
	if c.N {
		t.Fatal("N should be clear")
	}
}

func TestLDAZeroSetsZ(t *testing.T) {
	c := cpu.New()
	if err := cpu.ExecuteBytes(c, []byte{0xa9, 0x00}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0 || !c.Z || c.N {
		t.Fatalf("A=%02X Z=%v N=%v", c.A, c.Z, c.N)
	}
}

func TestIndexedSTAAndLDA(t *testing.T) {
	c := cpu.New()
	c.Memory[0x10] = 0x80
	c.X = 0x01
	if err := cpu.ExecuteBytes(c, []byte{0xa9, 0x99, 0x95, 0x10}); err != nil {
		t.Fatal(err)
	}
	if c.Memory[0x11] != 0x99 {
		t.Fatalf("mem %02X", c.Memory[0x11])
	}
}

func TestTransfers(t *testing.T) {
	c := cpu.New()
	if err := cpu.ExecuteBytes(c, []byte{0xa9, 0x07, 0xaa, 0xa8}); err != nil {
		t.Fatal(err)
	}
	if c.X != 0x07 || c.Y != 0x07 {
		t.Fatalf("X=%02X Y=%02X", c.X, c.Y)
	}
}

func TestLegalOpcodeCountAndExecute(t *testing.T) {
	if cpu.OpcodeCount() != 151 {
		t.Fatalf("count %d", cpu.OpcodeCount())
	}
	for op := 0; op < 256; op++ {
		c := cpu.New()
		bytes := []byte{byte(op), 0, 0}
		err := cpu.ExecuteBytes(c, bytes)
		if err != nil {
			if !strings.Contains(err.Error(), "unimplemented") && !strings.Contains(err.Error(), "incomplete") {
				t.Fatalf("opcode %02X: %v", op, err)
			}
			continue
		}
	}
	n := 0
	for op := 0; op < 256; op++ {
		c := cpu.New()
		err := cpu.ExecuteBytes(c, []byte{byte(op), 0x00, 0x00})
		if err == nil {
			n++
		}
	}
	if n != 151 {
		t.Fatalf("executed %d legal opcodes", n)
	}
}

func TestIncompleteOperandUnchanged(t *testing.T) {
	c := cpu.New()
	c.A = 1
	err := cpu.ExecuteBytes(c, []byte{0xa9})
	if err == nil {
		t.Fatal("expected error")
	}
	if c.A != 1 {
		t.Fatal("mutated")
	}
}

func TestParseHexAndFormat(t *testing.T) {
	b, err := cpu.ParseHexBytes("A9 $42")
	if err != nil || len(b) != 2 || b[0] != 0xa9 || b[1] != 0x42 {
		t.Fatalf("%v %v", b, err)
	}
	c := cpu.New()
	c.A = 0x0f
	if !strings.Contains(cpu.FormatState(c), "A=$0F") {
		t.Fatal(cpu.FormatState(c))
	}
}

func TestDisassembleDoesNotExecute(t *testing.T) {
	c := cpu.New()
	c.Memory[0x0800] = 0xa9
	c.Memory[0x0801] = 0x42
	lines := cpu.Disassemble(c, 0x0800, 0x0801)
	if len(lines) == 0 || !strings.Contains(lines[0], "LDA #$42") {
		t.Fatalf("%v", lines)
	}
	if c.A != 0 || c.PC != 0 || c.Cycles != 0 {
		t.Fatal("listing executed")
	}
}

func TestGORtsBrkUnknown(t *testing.T) {
	c := cpu.New()
	c.Memory[0x0200] = 0xa9
	c.Memory[0x0201] = 0x01
	c.Memory[0x0202] = 0x60
	c.PC = 0x1000
	result := cpu.CallFromMemory(c, 0x0200, cpu.RunOptions{})
	if result.Stop != "rts" || c.A != 1 || c.PC != 0x1000 {
		t.Fatalf("%+v A=%02X PC=%04X", result, c.A, c.PC)
	}

	c = cpu.New()
	c.Memory[0x0300] = 0x00
	c.PC = 0x0300
	result = cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{})
	if result.Stop != "brk" {
		t.Fatalf("%+v", result)
	}

	c = cpu.New()
	c.Memory[0x0400] = 0x02
	c.PC = 0x0400
	result = cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{})
	if result.Stop != "unknown" || result.Opcode != 0x02 || c.PC != 0x0400 {
		t.Fatalf("%+v pc=%04X", result, c.PC)
	}
}

func TestCallFromMemory(t *testing.T) {
	c := cpu.New()
	c.PC = 0x1000
	c.Memory[0x0800] = 0xa9
	c.Memory[0x0801] = 0x55
	c.Memory[0x0802] = 0x60
	result := cpu.CallFromMemory(c, 0x0800, cpu.RunOptions{})
	if result.Stop != "rts" || c.A != 0x55 || c.PC != 0x1000 {
		t.Fatalf("%+v A=%02X PC=%04X", result, c.A, c.PC)
	}
}

func TestCLCSEC(t *testing.T) {
	c := cpu.New()
	if err := cpu.ExecuteBytes(c, []byte{0x38, 0x18}); err != nil {
		t.Fatal(err)
	}
	if c.C {
		t.Fatal("carry")
	}
}

func TestBranchTaken(t *testing.T) {
	c := cpu.New()
	c.Z = true
	if err := cpu.ExecuteBytes(c, []byte{0xf0, 0x02}); err != nil {
		t.Fatal(err)
	}
	if c.PC != 0x0004 {
		t.Fatalf("pc %04X", c.PC)
	}
}

func TestBranchNotTaken(t *testing.T) {
	c := cpu.New()
	if err := cpu.ExecuteBytes(c, []byte{0xf0, 0x10}); err != nil {
		t.Fatal(err)
	}
	if c.PC != 0x0002 {
		t.Fatalf("pc %04X", c.PC)
	}
}

func TestADCOverflowAndSBC(t *testing.T) {
	c := cpu.New()
	c.A = 0x50
	if err := cpu.ExecuteBytes(c, []byte{0x69, 0x50}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0xa0 || !c.V || c.C {
		t.Fatalf("A=%02X V=%v C=%v", c.A, c.V, c.C)
	}
	c = cpu.New()
	c.A = 0x01
	c.C = true
	if err := cpu.ExecuteBytes(c, []byte{0xe9, 0x01}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0 {
		t.Fatalf("sbc A=%02X", c.A)
	}
}

func TestPageCrossAndIndirect(t *testing.T) {
	c := cpu.New()
	c.X = 1
	c.Memory[0x0200] = 0x80
	if err := cpu.ExecuteBytes(c, []byte{0xbd, 0xff, 0x01}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0x80 {
		t.Fatalf("A=%02X", c.A)
	}
	c = cpu.New()
	c.Memory[0x20] = 0x00
	c.Memory[0x21] = 0x30
	c.Memory[0x3000] = 0xab
	if err := cpu.ExecuteBytes(c, []byte{0xa1, 0x20}); err != nil {
		t.Fatal(err)
	}
	if c.A != 0xab {
		t.Fatalf("A=%02X", c.A)
	}
}

func TestShiftsStackAndJump(t *testing.T) {
	c := cpu.New()
	c.A = 0x80
	if err := cpu.ExecuteBytes(c, []byte{0x0a, 0x4a, 0x2a, 0x6a, 0x48, 0x68}); err != nil {
		t.Fatal(err)
	}
	c = cpu.New()
	c.Memory[0x2000] = 0x00
	c.Memory[0x2001] = 0x30
	if err := cpu.ExecuteBytes(c, []byte{0x6c, 0x00, 0x20}); err != nil {
		t.Fatal(err)
	}
	if c.PC != 0x3000 {
		t.Fatalf("pc %04X", c.PC)
	}
}

func TestPauseBreakSlice(t *testing.T) {
	c := cpu.New()
	c.Memory[0x1000] = 0xea
	c.PC = 0x1000
	result := cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Pause: func(*cpu.CPU) bool { return true }})
	if result.Stop != "pause" {
		t.Fatalf("%+v", result)
	}
	result = cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Break: func(*cpu.CPU) bool { return true }})
	if result.Stop != "break" {
		t.Fatalf("%+v", result)
	}
	c.Memory[0x1000] = 0xea
	c.Memory[0x1001] = 0xea
	result = cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Slice: 1})
	if result.Stop != "slice" {
		t.Fatalf("%+v", result)
	}
}

func TestParseErrorsAndListingModes(t *testing.T) {
	if _, err := cpu.ParseHexBytes("zz"); err == nil {
		t.Fatal("expected invalid")
	}
	b, err := cpu.ParseHexBytes("0x0f")
	if err != nil || b[0] != 0x0f {
		t.Fatalf("%v %v", b, err)
	}
	c := cpu.New()
	c.Memory[0x0000] = 0x02
	lines := cpu.Disassemble(c, 0, 0)
	if !strings.Contains(lines[0], ".BYTE") {
		t.Fatalf("%v", lines)
	}
	c.Memory[0x0010] = 0xd0
	c.Memory[0x0011] = 0xfe
	lines = cpu.Disassemble(c, 0x0010, 0x0011)
	if !strings.Contains(lines[0], "BNE") {
		t.Fatalf("%v", lines)
	}
}

func TestPHPPLPFlags(t *testing.T) {
	c := cpu.New()
	c.C, c.Z, c.I, c.D, c.V, c.N = true, true, true, true, true, true
	if err := cpu.ExecuteBytes(c, []byte{0x08, 0x18, 0x28}); err != nil {
		t.Fatal(err)
	}
	if !c.C || !c.N {
		t.Fatal("status")
	}
}

func TestRTI(t *testing.T) {
	c := cpu.New()
	c.Memory[0x01ff] = 0x12
	c.Memory[0x01fe] = 0x00
	c.Memory[0x01fd] = 0x01
	c.S = 0xfc
	if err := cpu.ExecuteBytes(c, []byte{0x40}); err != nil {
		t.Fatal(err)
	}
	if c.PC != 0x1200 {
		t.Fatalf("pc %04X", c.PC)
	}
}
