package computer

import "github.com/codemonkeyking/sixfiveohtwo/internal/sound"

// The sound device (ADR 0121) is three voices with an envelope each, a
// filter and a volume. A voice's registers fill a 16-byte slot, and the
// shared ones follow. This side keeps the registers and reports stores;
// internal/sound makes the samples.
const (
	SNDCtl  = 0x0900 // gate, sync, ring modulation, test and the waveform
	SNDDuty = SNDCtl + sound.RegDuty
	SNDPer  = SNDCtl + sound.RegPeriod // period in cycles, below 2 is silent
	SNDPerH = SNDCtl + sound.RegPeriodH
	SNDAd   = SNDCtl + sound.RegAttack
	SNDSr   = SNDCtl + sound.RegSustain

	SNDCtl2  = SNDCtl + sound.VoiceStride
	SNDDuty2 = SNDCtl2 + sound.RegDuty
	SNDPer2  = SNDCtl2 + sound.RegPeriod
	SNDPer2H = SNDCtl2 + sound.RegPeriodH
	SNDAd2   = SNDCtl2 + sound.RegAttack
	SNDSr2   = SNDCtl2 + sound.RegSustain

	SNDCtl3  = SNDCtl2 + sound.VoiceStride
	SNDDuty3 = SNDCtl3 + sound.RegDuty
	SNDPer3  = SNDCtl3 + sound.RegPeriod
	SNDPer3H = SNDCtl3 + sound.RegPeriodH
	SNDAd3   = SNDCtl3 + sound.RegAttack
	SNDSr3   = SNDCtl3 + sound.RegSustain

	SNDVol  = SNDCtl + sound.RegVolume
	SNDFlt  = SNDCtl + sound.RegFilter
	SNDCut  = SNDCtl + sound.RegCutoff // period of the cutoff, in cycles
	SNDCutH = SNDCtl + sound.RegCutoffH
	SNDRes  = SNDCtl + sound.RegResonant
	SNDRoom = SNDCtl + sound.RegRoom
	SNDLast = SNDCtl + sound.Registers - 1
)

// SoundSink hears each store to a sound register at its cycle, with the
// register counted from SNDCtl, and each reset to the power-on values.
type SoundSink interface {
	Store(cycle uint64, reg uint8, value byte)
	Reset(cycle uint64)
}

type soundDevice struct {
	regs [sound.Registers]byte
	sink SoundSink
}

// SetSound connects the listener, or none when sink is nil.
func (m *Computer) SetSound(sink SoundSink) { m.sound.sink = sink }

// ResetSound silences the voices and puts the registers back to their
// power-on values.
func (m *Computer) ResetSound() {
	m.sound.regs = sound.PowerOn()
	if m.sound.sink != nil {
		m.sound.sink.Reset(m.CPU.Cycles)
	}
}

func (m *Computer) soundLoad(addr uint16) (byte, bool) {
	if addr < SNDCtl || addr > SNDLast {
		return 0, false
	}
	return m.sound.regs[addr-SNDCtl], true
}

func (m *Computer) soundStore(addr uint16, value byte) bool {
	if addr < SNDCtl || addr > SNDLast {
		return false
	}
	reg := uint8(addr - SNDCtl)
	mask := sound.Mask(reg)
	if mask == 0 {
		return true
	}
	m.sound.regs[reg] = value & mask
	if m.sound.sink != nil {
		m.sound.sink.Store(m.CPU.Cycles, reg, value&mask)
	}
	return true
}
