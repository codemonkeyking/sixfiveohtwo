package cpu_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// irqMachine has a handler at $9000 and an IRQ line the test controls.
func irqMachine(program []byte, handler []byte) (*cpu.CPU, *bool) {
	c := cpu.New()
	line := true
	c.IRQ = func() bool { return line }
	c.Memory[0xfffe], c.Memory[0xffff] = 0x00, 0x90
	copy(c.Memory[0x0a05:], program)
	copy(c.Memory[0x9000:], handler)
	c.PC = 0x0a05
	return c, &line
}

func TestIRQTakesTheVector(t *testing.T) {
	c, _ := irqMachine([]byte{0xea}, []byte{0xea})
	c.C = true
	cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Limit: 1})
	if c.PC != 0x9000 || !c.I || c.S != 0xfc || c.Cycles != 7 {
		t.Fatalf("PC=%04X I=%v S=%02X cycles=%d", c.PC, c.I, c.S, c.Cycles)
	}
	// pushed: PC high, low, then status with bit 5 set and B clear
	if c.Memory[0x01ff] != 0x0a || c.Memory[0x01fe] != 0x05 || c.Memory[0x01fd] != 0x21 {
		t.Fatalf("stack %02X %02X %02X", c.Memory[0x01ff], c.Memory[0x01fe], c.Memory[0x01fd])
	}
}

func TestIRQReturnsWithRTI(t *testing.T) {
	c, line := irqMachine([]byte{0xea}, []byte{0x18, 0x40}) // CLC, RTI
	c.C = true
	cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Limit: 1})
	*line = false
	cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Limit: 2})
	if c.PC != 0x0a05 || !c.C || c.I || c.S != 0xff {
		t.Fatalf("PC=%04X C=%v I=%v S=%02X", c.PC, c.C, c.I, c.S)
	}
}

func TestIRQWaitsForCLI(t *testing.T) {
	c, _ := irqMachine([]byte{0xea, 0x58, 0xea}, []byte{0xea}) // NOP, CLI, NOP
	c.I = true
	cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Limit: 2})
	if c.PC != 0x0a07 || c.S != 0xff {
		t.Fatalf("taken while masked: PC=%04X S=%02X", c.PC, c.S)
	}
	cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Limit: 1})
	if c.PC != 0x9000 || c.Memory[0x01fe] != 0x07 {
		t.Fatalf("PC=%04X return low %02X", c.PC, c.Memory[0x01fe])
	}
}

// The terminal session prints a character each time Pause sees COUT, so an
// IRQ that lands there must not show the address twice.
func TestIRQShowsAnAddressToPauseOnce(t *testing.T) {
	c, line := irqMachine([]byte{0xea, 0x00}, []byte{0x40})
	seen := 0
	res := cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Limit: 10, Pause: func(c *cpu.CPU) bool {
		if c.PC == 0x9000 {
			*line = false
		}
		if c.PC == 0x0a05 {
			seen++
		}
		return false
	}})
	if seen != 1 || res.Stop != "brk" || c.PC != 0x0a07 {
		t.Fatalf("seen=%d Stop=%q PC=%04X", seen, res.Stop, c.PC)
	}
}

func TestUnacknowledgedIRQStillReachesLimit(t *testing.T) {
	c, _ := irqMachine([]byte{0xea}, []byte{0x40})
	if res := cpu.RunFromMemory(c, 0xffff, cpu.RunOptions{Limit: 100}); res.Stop != "limit" {
		t.Fatalf("Stop=%q", res.Stop)
	}
}

func TestHaltedStopsOnlyWhenAsked(t *testing.T) {
	for _, asked := range []bool{true, false} {
		c := cpu.New()
		c.MapStore = func(addr uint16, _ byte) bool {
			c.Halted = c.Halted || addr == 0x0896
			return addr == 0x0896
		}
		copy(c.Memory[0x0a00:], []byte{0x8d, 0x96, 0x08, 0xa9, 0x07, 0x60}) // STA $0896, LDA #7, RTS
		c.PC = 0x0b00
		res := cpu.CallFromMemory(c, 0x0a00, cpu.RunOptions{Halts: asked})
		if asked {
			if res.Stop != "halt" || c.PC != 0x0a03 || c.Halted {
				t.Fatalf("Stop=%q PC=%04X Halted=%v", res.Stop, c.PC, c.Halted)
			}
			res = cpu.RunFromMemory(c, 0x0b00, cpu.RunOptions{Halts: true})
		}
		if res.Stop != "rts" || c.A != 7 || c.Halted {
			t.Fatalf("asked=%v Stop=%q A=%02X Halted=%v", asked, res.Stop, c.A, c.Halted)
		}
	}
}
