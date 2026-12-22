package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// startTimer sets the period and control byte at the current cycle.
func startTimer(m *computer.Computer, period int, ctl byte) {
	cpu.Store(m.CPU, computer.TMRPer, byte(period))
	cpu.Store(m.CPU, computer.TMRPerH, byte(period>>8))
	cpu.Store(m.CPU, computer.TMRCtl, ctl)
}

func count(m *computer.Computer) int {
	low := cpu.Load(m.CPU, computer.TMRCnt)
	return int(cpu.Load(m.CPU, computer.TMRCntH))<<8 | int(low)
}

func expired(m *computer.Computer) byte { return cpu.Load(m.CPU, computer.TMRStat) }

func TestTimerTicksAtExactMultiples(t *testing.T) {
	m := newMachine(t)
	m.CPU.Cycles = 1000
	startTimer(m, 100, 1)
	for _, c := range []struct {
		at    uint64
		ticks int
	}{{1099, 0}, {1100, 1}, {1299, 2}, {1000 + 60*100, 60}} {
		m.CPU.Cycles = c.at
		if got := count(m); got != c.ticks {
			t.Fatalf("at %d: %d ticks, want %d", c.at, got, c.ticks)
		}
	}
}

func TestTimerPeriodZeroIs65536(t *testing.T) {
	m := newMachine(t)
	startTimer(m, 0, 1)
	m.CPU.Cycles = 65535
	if count(m) != 0 {
		t.Fatal("ticked early")
	}
	m.CPU.Cycles = 65536
	if count(m) != 1 {
		t.Fatal("no tick at 65536")
	}
}

func TestTimerNewPeriodWaitsForStartAndStartClears(t *testing.T) {
	m := newMachine(t)
	startTimer(m, 100, 1)
	cpu.Store(m.CPU, computer.TMRPer, 10)
	m.CPU.Cycles = 100
	if count(m) != 1 || cpu.Load(m.CPU, computer.TMRPer) != 10 {
		t.Fatalf("count %d", count(m))
	}
	cpu.Store(m.CPU, computer.TMRCtl, 1)
	if count(m) != 0 || expired(m) != 0 {
		t.Fatal("restart kept ticks")
	}
	m.CPU.Cycles = 130
	if count(m) != 3 {
		t.Fatalf("new period: %d", count(m))
	}
}

func TestTimerStopKeepsCount(t *testing.T) {
	m := newMachine(t)
	startTimer(m, 100, 3)
	if cpu.Load(m.CPU, computer.TMRCtl) != 3 {
		t.Fatal("control does not read back")
	}
	m.CPU.Cycles = 250
	cpu.Store(m.CPU, computer.TMRCtl, 0xfc)
	m.CPU.Cycles = 900
	if count(m) != 2 || cpu.Load(m.CPU, computer.TMRCtl) != 0 {
		t.Fatalf("count %d ctl %d", count(m), cpu.Load(m.CPU, computer.TMRCtl))
	}
}

func TestTimerCountBytesAgree(t *testing.T) {
	m := newMachine(t)
	startTimer(m, 10, 1)
	m.CPU.Cycles = 0xff * 10
	low := cpu.Load(m.CPU, computer.TMRCnt)
	m.CPU.Cycles += 10
	if high := cpu.Load(m.CPU, computer.TMRCntH); low != 0xff || high != 0 {
		t.Fatalf("%02X %02X", low, high)
	}
}

func TestTimerAcknowledge(t *testing.T) {
	m := newMachine(t)
	startTimer(m, 100, 1)
	m.CPU.Cycles = 250
	first, second := expired(m), expired(m)
	if first != 0x80 || second != 0x80 {
		t.Fatal("flag not set, or a load acknowledged")
	}
	cpu.Store(m.CPU, computer.TMRStat, 0)
	if expired(m) != 0 {
		t.Fatal("flag survived acknowledge")
	}
	m.CPU.Cycles = 300
	if expired(m) != 0x80 {
		t.Fatal("next tick did not set it")
	}
}

func TestTimerCyclesBeforeStartCountNothing(t *testing.T) {
	m := newMachine(t)
	m.CPU.Cycles = 1000
	startTimer(m, 100, 1)
	m.CPU.Cycles = 10 // the monitor restores the operator's cycle count
	if count(m) != 0 || expired(m) != 0 {
		t.Fatal("ticked")
	}
}

func TestTimerSlot(t *testing.T) {
	m := newMachine(t)
	cpu.Store(m.CPU, computer.TMRVec, 0x34)
	cpu.Store(m.CPU, computer.TMRVecH, 0x12)
	if cpu.Load(m.CPU, computer.TMRVec) != 0x34 || cpu.Load(m.CPU, computer.TMRVecH) != 0x12 {
		t.Fatal("vector does not read back")
	}
	for _, a := range []uint16{0x0897, 0x089a, 0x089f} {
		cpu.Store(m.CPU, a, 0xff)
		if cpu.Load(m.CPU, a) != 0 {
			t.Fatalf("$%04X reads nonzero", a)
		}
	}
	if cpu.Load(m.CPU, computer.TMRCtl) != 0 || cpu.Load(m.CPU, computer.TMRHalt) != 0 {
		t.Fatal("unused stores changed the timer, or halt reads nonzero")
	}
	if !computer.IsDevice(computer.TMRCtl) || !computer.IsDevice(computer.TMRLast) || computer.IsDevice(0x088f) {
		t.Fatal("IsDevice")
	}
}

func TestTimerIRQLine(t *testing.T) {
	m := newMachine(t)
	startTimer(m, 100, 1)
	if m.CPU.IRQ != nil {
		t.Fatal("IRQ wired without bit 1")
	}
	startTimer(m, 100, 3)
	if m.CPU.IRQ == nil || m.CPU.IRQ() {
		t.Fatal("line before the first tick")
	}
	m.CPU.Cycles = 100
	if !m.CPU.IRQ() {
		t.Fatal("no line at the tick")
	}
	cpu.Store(m.CPU, computer.TMRStat, 0)
	if m.CPU.IRQ() {
		t.Fatal("line after acknowledge")
	}
	m.CPU.Cycles = 200
	cpu.Store(m.CPU, computer.TMRCtl, 2)
	if m.CPU.IRQ != nil {
		t.Fatal("stopped timer holds the line")
	}
}

func TestTimerHalt(t *testing.T) {
	m := newMachine(t)
	m.CPU.Cycles = 1000
	startTimer(m, 17050, 1)
	m.CPU.Cycles = 1500
	cpu.Store(m.CPU, computer.TMRHalt, 0)
	if m.CPU.Cycles != 18050 || !m.CPU.Halted || expired(m) != 0x80 {
		t.Fatalf("cycles %d halted %v", m.CPU.Cycles, m.CPU.Halted)
	}
	m.CPU.Halted = false
	m.CPU.Cycles = 18100
	cpu.Store(m.CPU, computer.TMRHalt, 0)
	if m.CPU.Cycles != 18100 || !m.CPU.Halted {
		t.Fatal("a set flag must return at once and still tell the host")
	}
	cpu.Store(m.CPU, computer.TMRCtl, 0)
	cpu.Store(m.CPU, computer.TMRHalt, 0)
	if m.CPU.Cycles != 18100 {
		t.Fatal("stopped timer advanced")
	}
}

func TestResetTimer(t *testing.T) {
	m := newMachine(t)
	cpu.Store(m.CPU, computer.TMRVec, 1)
	startTimer(m, 100, 3)
	m.CPU.Cycles = 500
	m.ResetTimer()
	for a := uint16(computer.TMRCtl); a <= computer.TMRLast; a++ {
		if cpu.Load(m.CPU, a) != 0 {
			t.Fatalf("$%04X not reset", a)
		}
	}
	if m.CPU.IRQ != nil {
		t.Fatal("IRQ still wired")
	}
}
