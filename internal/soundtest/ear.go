// Package soundtest hears notes in the stores to the sound device, for tests.
package soundtest

import (
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

// Note is a voice's gate being on, with a waveform and a pitch. It ends when
// the gate does, though its release sounds on.
type Note struct {
	Start, End uint64 // cycles; End is 0 while the note is held
	Period     uint16 // when it started
}

// Ear is a computer.SoundSink that collects each voice's notes.
type Ear struct {
	Notes [sound.Voices][]Note
	On    [sound.Voices]bool
	regs  [sound.Registers]byte
}

// Store hears a register change.
func (e *Ear) Store(cycle uint64, reg uint8, value byte) {
	e.regs[reg] = value
	v := int(reg / sound.VoiceStride)
	if v >= sound.Voices {
		return
	}
	regs := e.regs[v*sound.VoiceStride:]
	period := uint16(regs[sound.RegPeriod]) | uint16(regs[sound.RegPeriodH])<<8
	control := regs[sound.RegControl]
	on := control&sound.Gate != 0 && control&sound.Waves != 0
	switch {
	case e.On[v] && !on:
		e.end(cycle, v)
	case !e.On[v] && on && period >= 2 && reg%sound.VoiceStride == sound.RegControl:
		e.On[v] = true
		e.Notes[v] = append(e.Notes[v], Note{Start: cycle, Period: period})
	}
}

// Queue ignores samples.
func (e *Ear) Queue(uint64, []byte) {}

// File ignores a file, and closes it.
func (e *Ear) File(_ uint64, file io.ReadCloser, _ int64) { _ = file.Close() }

func (e *Ear) end(cycle uint64, voice int) {
	e.On[voice] = false
	e.Notes[voice][len(e.Notes[voice])-1].End = cycle
}

// Reset hears the device go silent.
func (e *Ear) Reset(cycle uint64) {
	for v, on := range e.On {
		if on {
			e.end(cycle, v)
		}
	}
	e.regs = sound.PowerOn()
}
