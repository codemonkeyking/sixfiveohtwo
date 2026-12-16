package cpu_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func TestHardwareBRKTakesTheVector(t *testing.T) {
	c := cpu.New()
	c.HardwareBRK = true
	c.Memory[0xfffe], c.Memory[0xffff] = 0x00, 0x90
	c.PC = 0x0800
	c.C, c.N = true, true
	if err := cpu.ExecuteBytes(c, []byte{0x00}); err != nil {
		t.Fatal(err)
	}
	if c.PC != 0x9000 || !c.I || c.S != 0xfc || c.Cycles != 7 {
		t.Fatalf("PC=%04X I=%v S=%02X cycles=%d", c.PC, c.I, c.S, c.Cycles)
	}
	// pushed: PC+2 high, low, then status with B and bit 5 set
	if c.Memory[0x01ff] != 0x08 || c.Memory[0x01fe] != 0x02 || c.Memory[0x01fd] != 0x81|0x30 {
		t.Fatalf("stack %02X %02X %02X", c.Memory[0x01ff], c.Memory[0x01fe], c.Memory[0x01fd])
	}
}

func TestHardwareBRKReturnsWithRTI(t *testing.T) {
	c := cpu.New()
	c.HardwareBRK = true
	c.Memory[0xfffe], c.Memory[0xffff] = 0x00, 0x90
	c.Memory[0x9000] = 0x40 // RTI
	c.PC = 0x0800
	c.Memory[0x0800] = 0x00
	c.Memory[0x0801] = 0xea // the padding byte BRK skips
	c.Memory[0x0802] = 0xea
	res := cpu.RunFromMemory(c, 0x0803, cpu.RunOptions{Limit: 10})
	if res.Stop != "rts" || c.PC != 0x0803 {
		t.Fatalf("Stop=%q PC=%04X", res.Stop, c.PC)
	}
}

func TestHardwareBRKDoesNotStopAGoRun(t *testing.T) {
	c := cpu.New()
	c.HardwareBRK = true
	c.Memory[0xfffe], c.Memory[0xffff] = 0x00, 0x90
	c.Memory[0x9000] = 0xa9 // LDA #$7
	c.Memory[0x9001] = 0x07
	c.Memory[0x9002] = 0x60 // RTS
	c.Memory[0x0800] = 0x00
	res := cpu.CallFromMemory(c, 0x0800, cpu.RunOptions{Limit: 10})
	if res.Stop == "brk" || c.A != 7 {
		t.Fatalf("Stop=%q A=%02X", res.Stop, c.A)
	}
}

func TestBRKStopIsTheDefault(t *testing.T) {
	c := cpu.New()
	c.PC = 0x0800
	c.Memory[0x0800] = 0x00
	res := cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Limit: 10})
	if res.Stop != "brk" || c.PC != 0x0801 || c.S != 0xff || c.I {
		t.Fatalf("Stop=%q PC=%04X S=%02X I=%v", res.Stop, c.PC, c.S, c.I)
	}
}
