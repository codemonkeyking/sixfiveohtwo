package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
)

// A divisor of $8000 and up can leave a remainder of 17 bits on the way.
func TestUDIVWithLargeDivisors(t *testing.T) {
	m := newMachine(t)
	mem := &m.CPU.Memory
	for _, c := range []struct{ n, d uint32 }{
		{261_888_000, 44100}, {0xfffeffff, 0xffff}, {0x7fffffff, 0x8000}, {1_000_000_000, 40000}, {100, 7},
	} {
		mem[0], mem[1] = byte(c.d), byte(c.d>>8)
		for i := range 4 {
			mem[4+i] = byte(c.n >> (8 * i))
		}
		computer.CallFromMemory(m.CPU, 0xffb6, computer.HostedOptions{})
		q, r := uint32(mem[4])|uint32(mem[5])<<8, uint32(mem[6])|uint32(mem[7])<<8
		if m.CPU.C || q != c.n/c.d || r != c.n%c.d {
			t.Errorf("%d/%d is %d remainder %d, C=%v", c.n, c.d, q, r, m.CPU.C)
		}
	}
}
