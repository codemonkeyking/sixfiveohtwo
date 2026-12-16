package cpu_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

func TestSliceEndingAtResumeReportsRTS(t *testing.T) {
	c := cpu.New()
	c.Memory[0x0800] = 0x60                     // RTS
	copy(c.Memory[0x0900:], []byte{0xa9, 0x55}) // caller: LDA #$55
	c.PC = 0x0900
	res := cpu.CallFromMemory(c, 0x0800, cpu.RunOptions{Slice: 1})
	if res.Stop != "rts" || c.PC != 0x0900 || c.A != 0 {
		t.Fatalf("Stop=%q PC=%04X A=%02X, want rts at 0900 with the caller's LDA not run", res.Stop, c.PC, c.A)
	}
}
