// Package sound turns the sound device's tone changes into samples (ADR
// 0114). Sound lasts as long as the processor cycles it is on for.
package sound

const (
	// Rate is the sample rate in Hertz. Samples are mono signed 16-bit.
	Rate = 44100
	// Amplitude is the level of the square wave.
	Amplitude = 8192

	chunk = 4096
)

// Output takes rendered samples. It must not keep the slice.
type Output interface {
	WriteSamples([]int16) error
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
	tone    uint64 // cycle the tone started
	period  uint64 // cycles, 0 = silent
	err     error
	buf     [chunk]int16
}

// NewRenderer renders for a processor running at hz, from cycle start.
func NewRenderer(hz int, start uint64, outputs ...Output) *Renderer {
	return &Renderer{hz: uint64(hz), base: start, last: start, outputs: outputs}
}

// Rebase moves to cycle without making any sound for the jump.
func (r *Renderer) Rebase(cycle uint64) {
	if r.period != 0 {
		r.tone = cycle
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

// level is the sample at pos, counted in 1/Rate cycles from base.
func (r *Renderer) level(pos uint64) int16 {
	if r.period == 0 {
		return 0
	}
	wave := r.period * Rate
	// The tone never starts before base or after pos.
	if phase := (pos - (r.tone-r.base)*Rate) % wave; 2*phase < wave {
		return Amplitude
	}
	return -Amplitude
}

func (r *Renderer) write(n int) {
	for _, out := range r.outputs {
		if err := out.WriteSamples(r.buf[:n]); err != nil && r.err == nil {
			r.err = err
		}
	}
}

// Tone changes the sound at cycle to a wave of period cycles, or to silence
// when period is 0.
func (r *Renderer) Tone(cycle uint64, period uint16) {
	r.Advance(cycle)
	r.tone, r.period = cycle, uint64(period)
}

// Err is the first error an output returned.
func (r *Renderer) Err() error { return r.err }
