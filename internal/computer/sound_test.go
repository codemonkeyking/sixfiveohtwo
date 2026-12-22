package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

type tone struct {
	cycle  uint64
	period uint16
}

type tones []tone

func (s *tones) Tone(cycle uint64, period uint16) { *s = append(*s, tone{cycle, period}) }

func startTone(m *computer.Computer, period int, ctl byte) {
	cpu.Store(m.CPU, computer.SNDPer, byte(period))
	cpu.Store(m.CPU, computer.SNDPerH, byte(period>>8))
	cpu.Store(m.CPU, computer.SNDCtl, ctl)
}

func TestSoundRegistersReadBack(t *testing.T) {
	m := newMachine(t)
	startTone(m, 0x0915, 0xff)
	if got := cpu.Load(m.CPU, computer.SNDPer); got != 0x15 {
		t.Fatalf("low %02X", got)
	}
	if got := cpu.Load(m.CPU, computer.SNDPerH); got != 0x09 {
		t.Fatalf("high %02X", got)
	}
	if got := cpu.Load(m.CPU, computer.SNDCtl); got != 1 {
		t.Fatalf("ctl %02X", got)
	}
	for _, a := range []uint16{0x08d1, 0x08d4, 0x08df} {
		cpu.Store(m.CPU, a, 0xff)
		if got := cpu.Load(m.CPU, a); got != 0 {
			t.Fatalf("$%04X reads %02X", a, got)
		}
	}
	if !computer.IsDevice(computer.SNDCtl) || !computer.IsDevice(computer.SNDLast) || computer.IsDevice(0x08e0) {
		t.Fatal("IsDevice")
	}
}

func TestSoundReportsChangesAtTheirCycle(t *testing.T) {
	m := newMachine(t)
	var got tones
	m.SetSound(&got)
	m.CPU.Cycles = 100
	startTone(m, 2325, 1)
	cpu.Store(m.CPU, computer.SNDPer, 10) // waits for the next SNDCTL store
	m.CPU.Cycles = 200
	startTone(m, 1, 1) // too short to sound
	m.CPU.Cycles = 300
	startTone(m, 2, 1)
	m.CPU.Cycles = 400
	cpu.Store(m.CPU, computer.SNDCtl, 0xfe)
	want := tones{{100, 2325}, {200, 0}, {300, 2}, {400, 0}}
	if len(got) != len(want) {
		t.Fatalf("%v", got)
	}
	for i := range want {
		if got[i] != want[i] {
			t.Fatalf("change %d: %v, want %v", i, got[i], want[i])
		}
	}
}

func TestResetSound(t *testing.T) {
	m := newMachine(t)
	var got tones
	m.SetSound(&got)
	m.ResetSound()
	if len(got) != 0 {
		t.Fatalf("silent reset reported %v", got)
	}
	startTone(m, 500, 1)
	m.CPU.Cycles = 900
	m.ResetSound()
	if got[len(got)-1] != (tone{900, 0}) {
		t.Fatalf("%v", got)
	}
	for a := uint16(computer.SNDCtl); a <= computer.SNDLast; a++ {
		if cpu.Load(m.CPU, a) != 0 {
			t.Fatalf("$%04X not reset", a)
		}
	}
}

func TestBeepLeavesTheProcessorAsItWas(t *testing.T) {
	m := newMachine(t)
	var got tones
	m.SetSound(&got)
	c := m.CPU
	c.A, c.X, c.Y, c.S, c.PC, c.Cycles, c.C, c.Z = 1, 2, 3, 0xf0, 0xf000, 77, true, true
	before := *c
	m.Beep()
	if c.A != before.A || c.X != before.X || c.Y != before.Y || c.S != before.S || c.PC != before.PC ||
		c.Cycles != before.Cycles || c.C != before.C || c.Z != before.Z || c.N != before.N {
		t.Fatalf("A=%02X PC=%04X cycles=%d", c.A, c.PC, c.Cycles)
	}
	if len(got) != 2 || got[0].period != 1092 || got[1].period != 0 {
		t.Fatalf("%v", got)
	}
}
