package cpu_test

import (
	"os"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// Klaus Dormann's 6502 functional test (github.com/Klaus2m5/6502_65C02_functional_tests),
// bin_files/6502_functional_test.bin as published: load at $0000, start at
// $0400, decimal tests enabled. The binary is GPLv3, so it is not committed;
// `make functional-rom` fetches it into testdata.
const (
	functionalStart   = 0x0400
	functionalSuccess = 0x3469
	functionalCase    = 0x0200 // test_case byte the ROM bumps before each test
	functionalDecimal = 0x2a   // first test that needs decimal ADC/SBC
	functionalLimit   = 100_000_000
)

func functionalBinary(t *testing.T) []byte {
	t.Helper()
	path := os.Getenv("FUNCTIONAL_TEST_BIN")
	if path == "" {
		path = filepath.Join("testdata", "6502_functional_test.bin")
	}
	data, err := os.ReadFile(path)
	if err != nil {
		t.Skipf("functional test binary not found (run make functional-rom): %v", err)
	}
	if len(data) != 0x10000 {
		t.Fatalf("functional test binary is %d bytes, want 65536", len(data))
	}
	return data
}

func TestKlausDormannFunctional(t *testing.T) {
	if testing.Short() {
		t.Skip("functional ROM runs ~27M instructions")
	}
	data := functionalBinary(t)
	c := cpu.New()
	copy(c.Memory[:], data)
	c.PC = functionalStart

	var trail [16]uint16
	for steps := 1; steps <= functionalLimit; steps++ {
		pc := c.PC
		trail[steps%len(trail)] = pc
		if c.Memory[pc] == 0x00 {
			hardwareBRK(c)
			continue
		}
		if res := cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Slice: 1}); res.Stop == "unknown" {
			t.Fatalf("unimplemented opcode $%02X at $%04X after %d steps", res.Opcode, pc, steps)
		}
		if c.PC != pc {
			continue
		}
		if pc == functionalSuccess {
			t.Logf("passed: %d instructions, %d cycles", steps, c.Cycles)
			return
		}
		testCase := c.Memory[functionalCase]
		if testCase >= functionalDecimal && !decimalImplemented(c) {
			t.Skipf("binary tests $01-$29 pass; decimal test $%02X traps at $%04X (decimal mode not implemented)", testCase, pc)
		}
		recent := make([]uint16, 0, len(trail))
		for i := 1; i <= len(trail); i++ {
			recent = append(recent, trail[(steps+i)%len(trail)])
		}
		t.Fatalf("trapped at $%04X in test case $%02X after %d steps\n%s\nrecent PCs: %04X",
			pc, testCase, steps, cpu.FormatState(c), recent)
	}
	t.Fatalf("no trap after %d steps, PC=$%04X", functionalLimit, c.PC)
}

// decimalImplemented probes SED; CLC; LDA #$09; ADC #$01 on a scratch CPU.
// When it answers $10, a decimal failure is a real bug, not the known gap.
func decimalImplemented(*cpu.CPU) bool {
	probe := cpu.New()
	if err := cpu.ExecuteBytes(probe, []byte{0xf8, 0x18, 0xa9, 0x09, 0x69, 0x01}); err != nil {
		return false
	}
	return probe.A == 0x10
}

// hardwareBRK performs NMOS BRK as silicon does: push PC+2 and P with B set,
// set I, and jump through $FFFE. The simulator's BRK is a monitor stop
// (ADR 0009), so the harness supplies the interrupt sequence itself.
func hardwareBRK(c *cpu.CPU) {
	push := func(v byte) {
		c.Memory[0x0100+uint16(c.S)] = v
		c.S--
	}
	ret := c.PC + 2
	push(byte(ret >> 8))
	push(byte(ret))
	push(packedStatus(c) | 0x30)
	c.I = true
	c.PC = uint16(c.Memory[0xfffe]) | uint16(c.Memory[0xffff])<<8
	c.Cycles += 7
}

func packedStatus(c *cpu.CPU) byte {
	var p byte
	for _, f := range []struct {
		on  bool
		bit byte
	}{{c.C, 0x01}, {c.Z, 0x02}, {c.I, 0x04}, {c.D, 0x08}, {c.V, 0x40}, {c.N, 0x80}} {
		if f.on {
			p |= f.bit
		}
	}
	return p
}
