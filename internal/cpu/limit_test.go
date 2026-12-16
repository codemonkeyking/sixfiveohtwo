package cpu_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func TestRunawayProgramStopsAtLimit(t *testing.T) {
	c := cpu.New()
	copy(c.Memory[0x0800:], []byte{0x4c, 0x00, 0x08}) // JMP $0800
	c.PC = 0x0900
	res := cpu.CallFromMemory(c, 0x0800, cpu.RunOptions{Limit: 100})
	if res.Stop != "limit" {
		t.Fatalf("Stop=%q, want limit", res.Stop)
	}
	if c.PC != 0x0800 {
		t.Fatalf("PC=%04X, want the loop at 0800", c.PC)
	}
}
