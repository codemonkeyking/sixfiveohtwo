package computer

import (
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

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

	// The sample channel (ADR 0122) plays recorded sound.
	SMPCtl   = SNDCtl + sound.RegSampleControl // run, 16-bit, stereo; bit 7 reads 1 while samples are left
	SMPVol   = SNDCtl + sound.RegSampleVolume
	SMPPer   = SNDCtl + sound.RegSamplePeriod // of a sample, in 1/256 cycles
	SMPPerH  = SNDCtl + sound.RegSamplePeriodH
	SMPPtr   = SNDCtl + sound.RegSampleBlock // block in main memory
	SMPLen   = SNDCtl + sound.RegSampleLength
	SMPCmd   = SNDCtl + sound.RegSampleCommand // store: run a command; load: $00, or $FF when refused
	SMPLeft  = SNDCtl + sound.RegSampleLeft    // block bytes queued; a load captures SMPLeftH
	SMPLeftH = SNDCtl + sound.RegSampleLeftH
	SMPHand  = SNDCtl + sound.RegSampleHandle // open file to take over
	SMPSize  = SNDCtl + sound.RegSampleSize   // bytes of it to play, 4 bytes

	SNDLast = SNDCtl + sound.Registers - 1
)

// SoundSink hears each store to a sound register at its cycle, with the
// register counted from SNDCtl, each reset to the power-on values, and what
// the sample channel is given. It closes a file once it is over.
type SoundSink interface {
	Store(cycle uint64, reg uint8, value byte)
	Reset(cycle uint64)
	Queue(cycle uint64, block []byte)
	File(cycle uint64, file io.ReadCloser, size int64)
}

type soundDevice struct {
	regs [sound.Registers]byte
	sink SoundSink

	samples sound.Timeline
	leftHi  byte      // as SMPLeft was last loaded
	file    io.Closer // the last file taken
}

// SetSound connects the listener, or none when sink is nil.
func (m *Computer) SetSound(sink SoundSink) { m.sound.sink = sink }

// ResetSound silences the voices and puts the registers back to their
// power-on values.
func (m *Computer) ResetSound() {
	m.sound.regs = sound.PowerOn()
	m.clearSamples()
	m.sound.samples.Set(m.CPU.Cycles, 0, 0)
	if m.sound.sink != nil {
		m.sound.sink.Reset(m.CPU.Cycles)
	}
}

func (m *Computer) soundLoad(addr uint16) (byte, bool) {
	if addr < SNDCtl || addr > SNDLast {
		return 0, false
	}
	value := m.sound.regs[addr-SNDCtl]
	switch addr {
	case SMPCtl:
		if m.sound.samples.Busy(m.CPU.Cycles) {
			value |= sound.SampleBusy
		}
	case SMPLeft:
		n := m.sound.samples.Left(m.CPU.Cycles)
		m.sound.leftHi = byte(n >> 8)
		value = byte(n)
	case SMPLeftH:
		value = m.sound.leftHi
	}
	return value, true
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
	if addr == SMPCmd {
		m.sound.regs[reg] = m.sampleCommand(value)
		return true
	}
	m.sound.regs[reg] = value & mask
	if addr == SMPCtl || addr == SMPPer || addr == SMPPerH {
		m.sound.samples.Set(m.CPU.Cycles, m.sound.regs[SMPCtl-SNDCtl], m.soundWord(SMPPer))
	}
	if m.sound.sink != nil {
		m.sound.sink.Store(m.CPU.Cycles, reg, value&mask)
	}
	return true
}

func (m *Computer) soundWord(addr uint16) uint16 {
	i := addr - SNDCtl
	return uint16(m.sound.regs[i]) | uint16(m.sound.regs[i+1])<<8
}

// sampleCommand runs a command of the sample channel at once and returns what
// SMPCmd then reads: $00, or $FF when it was refused.
func (m *Computer) sampleCommand(cmd byte) byte {
	done := false
	switch cmd {
	case sound.SamplePut:
		done = m.queueSamples()
	case sound.SampleClear:
		m.clearSamples()
		if m.sound.sink != nil {
			m.sound.sink.Store(m.CPU.Cycles, sound.RegSampleCommand, cmd)
		}
		done = true
	case sound.SampleFile:
		done = m.playFile()
	case sound.SampleMP3:
		done = m.playMP3()
	}
	if !done {
		return 0xff
	}
	return 0
}

// queueSamples copies the block at SMPPtr into the device's queue, if there is
// room and no file plays.
func (m *Computer) queueSamples() bool {
	now, n := m.CPU.Cycles, uint64(m.soundWord(SMPLen))
	if m.sound.samples.Playing(now) || m.sound.samples.Left(now)+n > sound.SampleQueue {
		return false
	}
	m.sound.samples.Add(now, n)
	if m.sound.sink != nil {
		from := m.soundWord(SMPPtr)
		block := make([]byte, n)
		for i := range block {
			block[i] = m.CPU.Memory[from+uint16(i)]
		}
		m.sound.sink.Queue(now, block)
	}
	return true
}

// playFile takes the open file SMPHand from the file device. From here on it
// plays with no help from the program.
func (m *Computer) playFile() bool {
	if m.fdev == nil {
		return false
	}
	file, size, errno := m.fdev.Take(int(m.sound.regs[SMPHand-SNDCtl]))
	if errno != 0 {
		return false
	}
	m.startFile(file, min(size, int64(m.soundWord(SMPSize))|int64(m.soundWord(SMPSize+2))<<16))
	return true
}

func (m *Computer) startFile(file io.ReadCloser, size int64) {
	m.clearSamples()
	m.sound.file = file
	m.sound.samples.File(m.CPU.Cycles, uint64(size))
	if m.sound.sink != nil {
		m.sound.sink.File(m.CPU.Cycles, file, size)
	}
}

// playMP3 takes the open file SMPHand and plays it from its first frame, with
// the format and the period it needs (ADR 0126). A file it refuses is closed.
func (m *Computer) playMP3() bool {
	if m.fdev == nil {
		return false
	}
	file, _, errno := m.fdev.Take(int(m.sound.regs[SMPHand-SNDCtl]))
	if errno != 0 {
		return false
	}
	mp3, err := sound.OpenMP3(file)
	if err != nil {
		_ = file.Close()
		return false
	}
	period := clock.DefaultHz * sound.PeriodOne / mp3.Rate
	m.soundStore(SMPPer, byte(period))
	m.soundStore(SMPPerH, byte(period>>8))
	m.soundStore(SMPCtl, sound.SampleRun|sound.Sample16|sound.SampleStereo)
	m.startFile(mp3, mp3.Size)
	return true
}

func (m *Computer) clearSamples() {
	m.sound.samples.Clear(m.CPU.Cycles)
	if m.sound.file != nil {
		_ = m.sound.file.Close() // the sink may have closed it already
		m.sound.file = nil
	}
}
