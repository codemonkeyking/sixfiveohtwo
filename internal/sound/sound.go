// Package sound turns stores to the sound device's registers into samples
// (ADR 0121). Sound lasts as long as the processor cycles it is on for.
//
// Everything is computed in integers, so that every host gives the same
// samples.
package sound

import (
	"io"
	"math"
)

const (
	// Rate is the sample rate in Hertz. Samples are mono signed 16-bit.
	Rate = 44100
	// Amplitude is the level of one voice. Voices add, so Voices*Amplitude
	// has to fit a sample.
	Amplitude = 8192

	chunk = 4096

	// A sample is the average of oversample steps, which softens the edges
	// that would alias and keeps the filter stable.
	oversample = 8
	stepRate   = Rate * oversample

	voicePeak = 4095 * 255 // a wave at its top, at the envelope's top
)

// Output takes rendered samples. It must not keep the slice.
type Output interface {
	WriteSamples([]int16) error
}

// Renderer makes samples up to each cycle it is told about. Step n sits at
// base + n*hz/stepRate cycles.
type Renderer struct {
	hz      uint64
	outputs []Output
	base    uint64 // cycle of step 0
	n       uint64 // steps made since base
	last    uint64 // latest cycle seen
	part    uint64 // fraction of a cycle left over by the steps, in 1/stepRate
	regs    [Registers]byte
	voices  [Voices]voice
	samples samples
	filter  filter
	room    room
	sum     int64 // of the steps of the sample being made
	steps   int   // in sum
	err     error
	buf     [chunk]int16
	used    int
}

// NewRenderer renders for a processor running at hz, from cycle start.
func NewRenderer(hz int, start uint64, outputs ...Output) *Renderer {
	r := &Renderer{hz: uint64(hz), base: start, last: start, outputs: outputs}
	r.powerOn()
	return r
}

func (r *Renderer) powerOn() {
	r.regs = PowerOn()
	r.filter = filter{}
	for i := range r.voices {
		r.voices[i] = voice{noise: noiseSeed}
		r.setVoice(i)
	}
	r.setFilter()
	r.samples.reset(r.last)
	r.room.set(0)
}

// Rebase moves to cycle without making any sound for the jump.
func (r *Renderer) Rebase(cycle uint64) {
	r.base, r.n, r.last = cycle, 0, cycle
	r.samples.line.since = cycle
}

// Advance renders the sound up to cycle. A cycle that went backwards moves
// the base and renders nothing.
func (r *Renderer) Advance(cycle uint64) {
	if cycle < r.last {
		r.Rebase(cycle)
		return
	}
	r.last = cycle
	if len(r.outputs) == 0 {
		return
	}
	for r.n*r.hz < (cycle-r.base)*stepRate {
		r.sum += r.step(r.base + r.n*r.hz/stepRate)
		if r.steps++; r.steps == oversample {
			r.buf[r.used] = r.sample()
			r.sum, r.steps = 0, 0
			if r.used++; r.used == chunk {
				r.flush()
			}
		}
		// A second is a whole number of steps and of cycles. Moving the
		// base keeps the products small.
		if r.n++; r.n == stepRate {
			r.base, r.n = r.base+r.hz, 0
		}
	}
	r.flush()
}

// step moves the device on by one step, which is at cycle, and returns its
// level, in units of 1/filterOne of a voice's.
func (r *Renderer) step(cycle uint64) int64 {
	r.part += r.hz
	cycles := r.part / stepRate
	r.part %= stepRate
	for i := range r.voices {
		r.voices[i].advance(cycles)
	}
	for i := range r.voices {
		if v := &r.voices[i]; v.control&Sync != 0 {
			v.syncTo(&r.voices[source(i)])
		}
	}
	routed := r.regs[RegFilter]
	var direct, filtered int64
	for i := range r.voices {
		level := r.voices[i].level(&r.voices[source(i)])
		switch {
		case routed>>i&1 != 0:
			filtered += level
		case i != 2 || routed&Mute3 == 0:
			direct += level
		}
	}
	if sampled := r.samples.step(cycle); routed&FilterSamples != 0 {
		filtered += sampled
	} else {
		direct += sampled
	}
	return direct*filterOne + r.filter.step(filtered*filterOne, routed)
}

// source is the voice that syncs and ring modulates voice i.
func source(i int) int { return (i + Voices - 1) % Voices }

// sample scales the steps in sum, and what the room adds, by the volume.
func (r *Renderer) sample() int16 {
	volume := int64(r.regs[RegVolume])
	v := r.sum * volume * Amplitude / (oversample * filterOne * voicePeak * 15)
	v += r.room.step(r.sum*Amplitude/(oversample*filterOne*voicePeak/roomOne)) * volume / (roomOne * 15)
	return int16(min(max(v, math.MinInt16), math.MaxInt16))
}

func (r *Renderer) flush() {
	if r.used == 0 {
		return
	}
	for _, out := range r.outputs {
		if err := out.WriteSamples(r.buf[:r.used]); err != nil && r.err == nil {
			r.err = err
		}
	}
	r.used = 0
}

// Store changes a register, counted from the device's first address, at
// cycle.
func (r *Renderer) Store(cycle uint64, reg uint8, value byte) {
	mask := Mask(reg)
	if mask == 0 {
		return
	}
	r.Advance(cycle)
	r.regs[reg] = value & mask
	if reg < Voices*VoiceStride {
		r.setVoice(int(reg / VoiceStride))
		return
	}
	switch reg {
	case RegSampleControl, RegSamplePeriod, RegSamplePeriodH:
		r.samples.set(cycle, r.regs[RegSampleControl], uint16(word(r.regs[RegSamplePeriod:])))
	case RegSampleVolume:
		r.samples.level = int64(r.regs[reg])
	case RegSampleCommand:
		if value == SampleClear {
			r.samples.clear(cycle)
		}
	default:
		r.setFilter()
		r.room.set(r.regs[RegRoom])
	}
}

// Queue adds a block to the sample channel at cycle.
func (r *Renderer) Queue(cycle uint64, block []byte) {
	r.Advance(cycle)
	r.samples.queue(cycle, block)
}

// File plays the next size bytes of file on the sample channel from cycle, in
// place of what it held. The renderer closes the file.
func (r *Renderer) File(cycle uint64, file io.ReadCloser, size int64) {
	r.Advance(cycle)
	r.samples.play(cycle, file, size)
}

// Reset silences the device at cycle and puts its registers back.
func (r *Renderer) Reset(cycle uint64) {
	r.Advance(cycle)
	r.powerOn()
	r.sum = 0 // the sample being made
}

func (r *Renderer) setVoice(i int) {
	r.voices[i].set(r.hz, r.regs[i*VoiceStride:])
}

func (r *Renderer) setFilter() {
	r.filter.set(r.hz, word(r.regs[RegCutoff:]), r.regs[RegResonant])
}

func word(b []byte) uint64 { return uint64(b[0]) | uint64(b[1])<<8 }

// Err is the first error an output returned.
func (r *Renderer) Err() error { return r.err }
