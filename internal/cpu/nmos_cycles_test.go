package cpu_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

type nmosCyc struct {
	op     byte
	base   int
	star   bool
	branch bool
}

// masswerk NMOS legal set: base cycles, * page-cross on indexed reads, ** relative branches.
var nmosCycles = []nmosCyc{
	{0x00, 7, false, false},
	{0x01, 6, false, false},
	{0x05, 3, false, false},
	{0x06, 5, false, false},
	{0x08, 3, false, false},
	{0x09, 2, false, false},
	{0x0a, 2, false, false},
	{0x0d, 4, false, false},
	{0x0e, 6, false, false},
	{0x10, 2, false, true},
	{0x11, 5, true, false},
	{0x15, 4, false, false},
	{0x16, 6, false, false},
	{0x18, 2, false, false},
	{0x19, 4, true, false},
	{0x1d, 4, true, false},
	{0x1e, 7, false, false},
	{0x20, 6, false, false},
	{0x21, 6, false, false},
	{0x24, 3, false, false},
	{0x25, 3, false, false},
	{0x26, 5, false, false},
	{0x28, 4, false, false},
	{0x29, 2, false, false},
	{0x2a, 2, false, false},
	{0x2c, 4, false, false},
	{0x2d, 4, false, false},
	{0x2e, 6, false, false},
	{0x30, 2, false, true},
	{0x31, 5, true, false},
	{0x35, 4, false, false},
	{0x36, 6, false, false},
	{0x38, 2, false, false},
	{0x39, 4, true, false},
	{0x3d, 4, true, false},
	{0x3e, 7, false, false},
	{0x40, 6, false, false},
	{0x41, 6, false, false},
	{0x45, 3, false, false},
	{0x46, 5, false, false},
	{0x48, 3, false, false},
	{0x49, 2, false, false},
	{0x4a, 2, false, false},
	{0x4c, 3, false, false},
	{0x4d, 4, false, false},
	{0x4e, 6, false, false},
	{0x50, 2, false, true},
	{0x51, 5, true, false},
	{0x55, 4, false, false},
	{0x56, 6, false, false},
	{0x58, 2, false, false},
	{0x59, 4, true, false},
	{0x5d, 4, true, false},
	{0x5e, 7, false, false},
	{0x60, 6, false, false},
	{0x61, 6, false, false},
	{0x65, 3, false, false},
	{0x66, 5, false, false},
	{0x68, 4, false, false},
	{0x69, 2, false, false},
	{0x6a, 2, false, false},
	{0x6c, 5, false, false},
	{0x6d, 4, false, false},
	{0x6e, 6, false, false},
	{0x70, 2, false, true},
	{0x71, 5, true, false},
	{0x75, 4, false, false},
	{0x76, 6, false, false},
	{0x78, 2, false, false},
	{0x79, 4, true, false},
	{0x7d, 4, true, false},
	{0x7e, 7, false, false},
	{0x81, 6, false, false},
	{0x84, 3, false, false},
	{0x85, 3, false, false},
	{0x86, 3, false, false},
	{0x88, 2, false, false},
	{0x8a, 2, false, false},
	{0x8c, 4, false, false},
	{0x8d, 4, false, false},
	{0x8e, 4, false, false},
	{0x90, 2, false, true},
	{0x91, 6, false, false},
	{0x94, 4, false, false},
	{0x95, 4, false, false},
	{0x96, 4, false, false},
	{0x98, 2, false, false},
	{0x99, 5, false, false},
	{0x9a, 2, false, false},
	{0x9d, 5, false, false},
	{0xa0, 2, false, false},
	{0xa1, 6, false, false},
	{0xa2, 2, false, false},
	{0xa4, 3, false, false},
	{0xa5, 3, false, false},
	{0xa6, 3, false, false},
	{0xa8, 2, false, false},
	{0xa9, 2, false, false},
	{0xaa, 2, false, false},
	{0xac, 4, false, false},
	{0xad, 4, false, false},
	{0xae, 4, false, false},
	{0xb0, 2, false, true},
	{0xb1, 5, true, false},
	{0xb4, 4, false, false},
	{0xb5, 4, false, false},
	{0xb6, 4, false, false},
	{0xb8, 2, false, false},
	{0xb9, 4, true, false},
	{0xba, 2, false, false},
	{0xbc, 4, true, false},
	{0xbd, 4, true, false},
	{0xbe, 4, true, false},
	{0xc0, 2, false, false},
	{0xc1, 6, false, false},
	{0xc4, 3, false, false},
	{0xc5, 3, false, false},
	{0xc6, 5, false, false},
	{0xc8, 2, false, false},
	{0xc9, 2, false, false},
	{0xca, 2, false, false},
	{0xcc, 4, false, false},
	{0xcd, 4, false, false},
	{0xce, 6, false, false},
	{0xd0, 2, false, true},
	{0xd1, 5, true, false},
	{0xd5, 4, false, false},
	{0xd6, 6, false, false},
	{0xd8, 2, false, false},
	{0xd9, 4, true, false},
	{0xdd, 4, true, false},
	{0xde, 7, false, false},
	{0xe0, 2, false, false},
	{0xe1, 6, false, false},
	{0xe4, 3, false, false},
	{0xe5, 3, false, false},
	{0xe6, 5, false, false},
	{0xe8, 2, false, false},
	{0xe9, 2, false, false},
	{0xea, 2, false, false},
	{0xec, 4, false, false},
	{0xed, 4, false, false},
	{0xee, 6, false, false},
	{0xf0, 2, false, true},
	{0xf1, 5, true, false},
	{0xf5, 4, false, false},
	{0xf6, 6, false, false},
	{0xf8, 2, false, false},
	{0xf9, 4, true, false},
	{0xfd, 4, true, false},
	{0xfe, 7, false, false},
}

func TestNMOSBaseCyclesMatchMasswerk(t *testing.T) {
	if len(nmosCycles) != 151 {
		t.Fatalf("table %d", len(nmosCycles))
	}
	seen := map[byte]struct{}{}
	for _, row := range nmosCycles {
		if _, dup := seen[row.op]; dup {
			t.Fatalf("dup %02X", row.op)
		}
		seen[row.op] = struct{}{}
		got, ok := cpu.OpcodeCycles(row.op)
		if !ok {
			t.Fatalf("missing %02X", row.op)
		}
		if got != row.base {
			t.Fatalf("$%02X cycles %d want %d", row.op, got, row.base)
		}
	}
	for op := 0; op < 256; op++ {
		_, ok := cpu.OpcodeCycles(byte(op))
		_, in := seen[byte(op)]
		if ok != in {
			t.Fatalf("$%02X registered=%v table=%v", op, ok, in)
		}
	}
}

func TestNMOSCycleExtras(t *testing.T) {
	c := cpu.New()
	c.X = 1
	if err := cpu.ExecuteBytes(c, []byte{0xbd, 0xff, 0x20}); err != nil {
		t.Fatal(err)
	}
	if c.Cycles != 5 {
		t.Fatalf("LDA abs,X page cross CYC=%d", c.Cycles)
	}

	c = cpu.New()
	c.Z = true
	c.PC = 0x00fd
	if err := cpu.ExecuteBytes(c, []byte{0xf0, 0x01}); err != nil {
		t.Fatal(err)
	}
	if c.Cycles != 4 || c.PC != 0x0100 {
		t.Fatalf("BEQ page CYC=%d PC=%04X", c.Cycles, c.PC)
	}

	c = cpu.New()
	c.X = 1
	if err := cpu.ExecuteBytes(c, []byte{0x9d, 0xff, 0x20}); err != nil {
		t.Fatal(err)
	}
	if c.Cycles != 5 {
		t.Fatalf("STA abs,X CYC=%d", c.Cycles)
	}

	c = cpu.New()
	c.X = 1
	if err := cpu.ExecuteBytes(c, []byte{0x1e, 0xff, 0x20}); err != nil {
		t.Fatal(err)
	}
	if c.Cycles != 7 {
		t.Fatalf("ASL abs,X CYC=%d", c.Cycles)
	}

	c = cpu.New()
	if err := cpu.ExecuteBytes(c, []byte{0x00}); err != nil {
		t.Fatal(err)
	}
	if c.Cycles != 7 {
		t.Fatalf("BRK CYC=%d", c.Cycles)
	}

	c = cpu.New()
	c.Memory[0x11ff] = 0x00
	c.Memory[0x1100] = 0x20
	c.Memory[0x1200] = 0x99
	if err := cpu.ExecuteBytes(c, []byte{0x6c, 0xff, 0x11}); err != nil {
		t.Fatal(err)
	}
	if c.Cycles != 5 || c.PC != 0x2000 {
		t.Fatalf("JMP ind CYC=%d PC=%04X", c.Cycles, c.PC)
	}
}
