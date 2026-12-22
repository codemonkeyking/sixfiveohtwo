package computer

// The interval timer (ADR 0113) counts processor cycles, so runs repeat
// exactly. A tick falls every period cycles after the start. The timer can
// raise an IRQ while a tick is unacknowledged and can halt the processor
// until the next one. TMRVec is where the ROM IRQ handler jumps.
const (
	TMRCtl  = 0x0890 // bit 0 run, bit 1 IRQ; a store with bit 0 restarts
	TMRStat = 0x0891 // load: $80 when expired; store: acknowledge
	TMRPer  = 0x0892 // period in cycles, 0 = 65536
	TMRPerH = 0x0893
	TMRCnt  = 0x0894 // tick count; a load captures TMRCntH
	TMRCntH = 0x0895
	TMRHalt = 0x0896 // store: halt until the next tick
	TMRVec  = 0x0898 // IRQ handler address
	TMRVecH = 0x0899
	TMRLast = 0x089f

	tmrRun = 0x01
	tmrIRQ = 0x02
)

type timer struct {
	ctl            byte
	period         uint16 // as stored
	start, every   uint64 // cycle of the start and the period in use
	stopped, acked uint64 // ticks at the stop, and ticks acknowledged
	countHi        byte
	vector         uint16
}

// ResetTimer stops the timer and clears its registers.
func (m *Computer) ResetTimer() {
	m.timer = timer{}
	m.CPU.IRQ = nil
}

func (m *Computer) ticks() uint64 {
	t := &m.timer
	if t.ctl&tmrRun == 0 {
		return t.stopped
	}
	// The monitor puts the operator's cycle count back, which can be
	// before the start.
	if m.CPU.Cycles < t.start {
		return 0
	}
	return (m.CPU.Cycles - t.start) / t.every
}

func (m *Computer) expired() bool { return m.ticks() > m.timer.acked }

func (m *Computer) timerControl(value byte) {
	t := &m.timer
	if value&tmrRun != 0 {
		t.every = uint64(t.period)
		if t.every == 0 {
			t.every = 1 << 16
		}
		t.start, t.acked, t.stopped = m.CPU.Cycles, 0, 0
	} else {
		t.stopped = m.ticks()
	}
	t.ctl = value & (tmrRun | tmrIRQ)
	m.CPU.IRQ = nil
	if t.ctl == tmrRun|tmrIRQ {
		m.CPU.IRQ = m.expired
	}
}

// timerHalt skips to the next tick, and always tells the host, so a program
// whose frames run late is still paced and shown.
func (m *Computer) timerHalt() {
	t := &m.timer
	if t.ctl&tmrRun != 0 && !m.expired() {
		m.CPU.Cycles = t.start + (m.ticks()+1)*t.every
	}
	m.CPU.Halted = true
}

func (m *Computer) timerLoad(addr uint16) (byte, bool) {
	if addr < TMRCtl || addr > TMRLast {
		return 0, false
	}
	t := &m.timer
	switch addr {
	case TMRCtl:
		return t.ctl, true
	case TMRStat:
		return flag(m.expired()), true
	case TMRPer:
		return byte(t.period), true
	case TMRPerH:
		return byte(t.period >> 8), true
	case TMRCnt:
		n := m.ticks()
		t.countHi = byte(n >> 8)
		return byte(n), true
	case TMRCntH:
		return t.countHi, true
	case TMRVec:
		return byte(t.vector), true
	case TMRVecH:
		return byte(t.vector >> 8), true
	}
	return 0, true
}

func (m *Computer) timerStore(addr uint16, value byte) bool {
	if addr < TMRCtl || addr > TMRLast {
		return false
	}
	t := &m.timer
	switch addr {
	case TMRCtl:
		m.timerControl(value)
	case TMRStat:
		t.acked = m.ticks()
	case TMRPer:
		t.period = t.period&0xff00 | uint16(value)
	case TMRPerH:
		t.period = t.period&0x00ff | uint16(value)<<8
	case TMRHalt:
		m.timerHalt()
	case TMRVec:
		t.vector = t.vector&0xff00 | uint16(value)
	case TMRVecH:
		t.vector = t.vector&0x00ff | uint16(value)<<8
	}
	return true
}
