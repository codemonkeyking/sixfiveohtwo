package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const waitJSR = 0xfca8

// waitCycles calls WAIT with A = n and returns the cycles from the JSR
// through the RTS: CallFromMemory pushes the return itself, so add the
// JSR's own 6 cycles.
func waitCycles(t *testing.T, n byte) (*computer.Computer, int) {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	c.A, c.X, c.Y = n, 0x12, 0x34
	sp := c.S
	before := c.Cycles
	r := cpu.CallFromMemory(c, waitJSR, cpu.RunOptions{Limit: 5000000})
	if r.Stop != "rts" {
		t.Fatalf("stop %q", r.Stop)
	}
	if c.S != sp {
		t.Fatalf("SP $%02X want $%02X", c.S, sp)
	}
	return m, int(c.Cycles-before) + 6
}

func TestWAITCycles(t *testing.T) {
	for _, n := range []byte{0, 1, 3} {
		_, got := waitCycles(t, n)
		min := 17050 * int(n)
		if got < min || got > min+64 {
			t.Fatalf("WAIT %d took %d cycles, want %d..%d", n, got, min, min+64)
		}
	}
}

func TestWAITLeavesStateAlone(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	c.Memory[0x27], c.Memory[0xc0] = 0xc1, 0x5a
	c.A, c.X, c.Y = 1, 0x12, 0x34
	cpu.CallFromMemory(c, waitJSR, cpu.RunOptions{Limit: 5000000})
	if c.A != 0 || c.X != 0x12 || c.Y != 0x34 {
		t.Fatalf("A=%02X X=%02X Y=%02X", c.A, c.X, c.Y)
	}
	if c.Memory[0x27] != 0xc1 || c.Memory[0xc0] != 0x5a {
		t.Fatalf("$27=%02X $C0=%02X", c.Memory[0x27], c.Memory[0xc0])
	}
	if c.Memory[0xfffa] == 0 && c.Memory[0xfffb] == 0 && c.Memory[0xfca8] == 0 {
		t.Fatal("kernal not loaded")
	}
}
