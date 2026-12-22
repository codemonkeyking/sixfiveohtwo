// Package sound turns the sound device's tone changes into samples (ADR
// 0114, ADR 0115). Sound lasts as long as the processor cycles it is on for.
package sound

const (
	// Rate is the sample rate in Hertz. Samples are mono signed 16-bit.
	Rate = 44100
	// Amplitude is the level of one voice's square wave. Voices add, so
	// Voices*Amplitude has to fit a sample.
	Amplitude = 8192
	// Voices is how many the device has.
	Voices = 2

	chunk = 4096
)

// Output takes rendered samples. It must not keep the slice.
type Output interface {
	WriteSamples([]int16) error
}

// wave is one voice's tone.
type wave struct {
	start  uint64 // cycle the tone started
	period uint64 // cycles, 0 = silent
}

// Renderer makes samples up to each cycle it is told about. Sample n sits at
// base + n*hz/Rate cycles; positions are counted in 1/Rate cycles so they
// stay exact.
type Renderer struct {
	hz      uint64
	outputs []Output
	base    uint64 // cycle of sample 0
	n       uint64 // samples made since base
	last    uint64 // latest cycle seen
	voices  [Voices]wave
	err     error
	buf     [chunk]int16
}

// NewRenderer renders for a processor running at hz, from cycle start.
func NewRenderer(hz int, start uint64, outputs ...Output) *Renderer {
	return &Renderer{hz: uint64(hz), base: start, last: start, outputs: outputs}
}

// Rebase moves to cycle without making any sound for the jump.
func (r *Renderer) Rebase(cycle uint64) {
	for i := range r.voices {
		r.voices[i].start = cycle
	}
	r.base, r.n, r.last = cycle, 0, cycle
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
	end := (cycle - r.base) * Rate
	used := 0
	for ; r.n*r.hz < end; r.n++ {
		r.buf[used] = r.level(r.n * r.hz)
		if used++; used == chunk {
			r.write(used)
			used = 0
		}
	}
	if used > 0 {
		r.write(used)
	}
}

// level is the sample at pos, counted in 1/Rate cycles from base: the sum of
// the voices.
func (r *Renderer) level(pos uint64) int16 {
	var sum int16
	for _, v := range r.voices {
		if v.period == 0 {
			continue
		}
		length := v.period * Rate
		// A tone never starts before base or after pos.
		if phase := (pos - (v.start-r.base)*Rate) % length; 2*phase < length {
			sum += Amplitude
		} else {
			sum -= Amplitude
		}
	}
	return sum
}

func (r *Renderer) write(n int) {
	for _, out := range r.outputs {
		if err := out.WriteSamples(r.buf[:n]); err != nil && r.err == nil {
			r.err = err
		}
	}
}

// Tone changes a voice, 0 or 1, at cycle to a wave of period cycles, or to
// silence when period is 0.
func (r *Renderer) Tone(cycle uint64, voice int, period uint16) {
	r.Advance(cycle)
	r.voices[voice] = wave{start: cycle, period: uint64(period)}
}

// Err is the first error an output returned.
func (r *Renderer) Err() error { return r.err }
