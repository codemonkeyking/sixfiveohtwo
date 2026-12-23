package computer

import "github.com/codemonkeyking/sixfiveohtwo/internal/cpu"

// PowerBeep is the ROM routine that sounds the power-on beep (ADR 0114,
// ADR 0121).
const PowerBeep = 0xefb0

// Beep runs the ROM's power-on beep. The processor's registers and cycle
// count are left as they were, so a session starts as before, and so are the
// sound registers.
func (m *Computer) Beep() {
	c := m.CPU
	a, x, y, s, pc, cycles := c.A, c.X, c.Y, c.S, c.PC, c.Cycles
	n, v, d, i, z, carry := c.N, c.V, c.D, c.I, c.Z, c.C
	cpu.CallFromMemory(c, PowerBeep, cpu.RunOptions{Limit: HostLimit})
	m.ResetSound()
	c.A, c.X, c.Y, c.S, c.PC, c.Cycles = a, x, y, s, pc, cycles
	c.N, c.V, c.D, c.I, c.Z, c.C = n, v, d, i, z, carry
}
