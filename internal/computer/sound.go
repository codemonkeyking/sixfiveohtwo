package computer

// The sound device (ADR 0114) is one square-wave voice. SNDPer holds the
// period of a full wave in processor cycles and takes effect at the next
// store to SNDCtl. The device reports changes, not samples.
const (
	SNDCtl  = 0x08d0 // bit 0 on; a store starts or stops the tone
	SNDPer  = 0x08d2 // period in cycles, below 2 is silent
	SNDPerH = 0x08d3
	SNDLast = 0x08df

	sndOn = 0x01
)

// SoundSink hears the tone change at a cycle. A period of 0 is silence.
type SoundSink interface {
	Tone(cycle uint64, period uint16)
}

type sound struct {
	ctl    byte
	period uint16 // as stored
	sink   SoundSink
}

// SetSound connects the listener, or none when sink is nil.
func (m *Computer) SetSound(sink SoundSink) { m.sound.sink = sink }

func (m *Computer) report(period uint16) {
	if m.sound.sink != nil {
		m.sound.sink.Tone(m.CPU.Cycles, period)
	}
}

// ResetSound silences the tone and clears its registers.
func (m *Computer) ResetSound() {
	if m.sound.ctl&sndOn != 0 {
		m.report(0)
	}
	m.sound = sound{sink: m.sound.sink}
}

func (m *Computer) soundLoad(addr uint16) (byte, bool) {
	if addr < SNDCtl || addr > SNDLast {
		return 0, false
	}
	switch addr {
	case SNDCtl:
		return m.sound.ctl, true
	case SNDPer:
		return byte(m.sound.period), true
	case SNDPerH:
		return byte(m.sound.period >> 8), true
	}
	return 0, true
}

func (m *Computer) soundStore(addr uint16, value byte) bool {
	if addr < SNDCtl || addr > SNDLast {
		return false
	}
	s := &m.sound
	switch addr {
	case SNDCtl:
		s.ctl = value & sndOn
		period := s.period
		if s.ctl == 0 || period < 2 {
			period = 0
		}
		m.report(period)
	case SNDPer:
		s.period = s.period&0xff00 | uint16(value)
	case SNDPerH:
		s.period = s.period&0x00ff | uint16(value)<<8
	}
	return true
}
