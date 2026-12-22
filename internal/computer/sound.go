package computer

// The sound device (ADR 0114, ADR 0115) is two square-wave voices with the
// same registers four bytes apart. A period register holds the period of a
// full wave in processor cycles and takes effect at the next store to its
// voice's control register. The device reports changes, not samples.
const (
	SNDCtl   = 0x08d0 // bit 0 on; a store starts or stops voice 1
	SNDPer   = 0x08d2 // period in cycles, below 2 is silent
	SNDPerH  = 0x08d3
	SNDCtl2  = 0x08d4 // voice 2
	SNDPer2  = 0x08d6
	SNDPer2H = 0x08d7
	SNDLast  = 0x08df

	sndOn     = 0x01
	sndVoices = 2
	sndStride = SNDCtl2 - SNDCtl
)

// SoundSink hears a voice, 0 or 1, change at a cycle. A period of 0 is
// silence.
type SoundSink interface {
	Tone(cycle uint64, voice int, period uint16)
}

type voice struct {
	ctl    byte
	period uint16 // as stored
}

type sound struct {
	voices [sndVoices]voice
	sink   SoundSink
}

// SetSound connects the listener, or none when sink is nil.
func (m *Computer) SetSound(sink SoundSink) { m.sound.sink = sink }

func (m *Computer) report(voice int, period uint16) {
	if m.sound.sink != nil {
		m.sound.sink.Tone(m.CPU.Cycles, voice, period)
	}
}

// ResetSound silences both voices and clears their registers.
func (m *Computer) ResetSound() {
	for i, v := range m.sound.voices {
		if v.ctl&sndOn != 0 {
			m.report(i, 0)
		}
	}
	m.sound = sound{sink: m.sound.sink}
}

// soundRegister splits an address in the slot into a voice and the address
// of the same register in voice 1. The voice is out of range for the unused
// addresses above the last voice.
func soundRegister(addr uint16) (voice int, reg uint16) {
	offset := addr - SNDCtl
	return int(offset / sndStride), SNDCtl + offset%sndStride
}

func (m *Computer) soundLoad(addr uint16) (byte, bool) {
	if addr < SNDCtl || addr > SNDLast {
		return 0, false
	}
	i, reg := soundRegister(addr)
	if i >= sndVoices {
		return 0, true
	}
	v := m.sound.voices[i]
	switch reg {
	case SNDCtl:
		return v.ctl, true
	case SNDPer:
		return byte(v.period), true
	case SNDPerH:
		return byte(v.period >> 8), true
	}
	return 0, true
}

func (m *Computer) soundStore(addr uint16, value byte) bool {
	if addr < SNDCtl || addr > SNDLast {
		return false
	}
	i, reg := soundRegister(addr)
	if i >= sndVoices {
		return true
	}
	v := &m.sound.voices[i]
	switch reg {
	case SNDCtl:
		v.ctl = value & sndOn
		period := v.period
		if v.ctl == 0 || period < 2 {
			period = 0
		}
		m.report(i, period)
	case SNDPer:
		v.period = v.period&0xff00 | uint16(value)
	case SNDPerH:
		v.period = v.period&0x00ff | uint16(value)<<8
	}
	return true
}
