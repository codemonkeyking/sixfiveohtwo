package sound

const (
	// filterOne is what the filter counts as 1, so that quiet sounds keep
	// their detail.
	filterOne = 256

	coefOne = 1 << 24
	twoPi   = 105414357 // 2 pi, in 1/coefOne

	// highest is the top cutoff frequency in Hertz.
	highest = 16000

	// inaudible is a filter level that rounds to a sample of 0.
	inaudible = filterOne * voicePeak / Amplitude / 4
)

// filter is a two-integrator state-variable filter: 12 dB an octave.
type filter struct {
	low, band int64
	coef      int64 // 2 pi cutoff/stepRate, in 1/coefOne
	damp      int64 // 1/Q, in 1/coefOne
}

// set takes the cutoff as the period of its frequency, and a resonance from
// 0 (Q 0.707, flat) to 15 (Q 1.707).
func (f *filter) set(hz, period uint64, resonance byte) {
	f.coef = twoPi * highest / stepRate
	if period > 0 {
		f.coef = min(f.coef, int64(twoPi*hz/(period*stepRate)))
	}
	f.damp = coefOne * 15000 / (10607 + 1000*int64(resonance))
}

// step takes the next input and returns the sum of the outputs that mode
// asks for. Division rounds toward zero, so a filter left alone goes quiet.
func (f *filter) step(in int64, mode byte) int64 {
	if in == 0 && within(f.low, inaudible) && within(f.band, inaudible) {
		f.low, f.band = 0, 0
		return 0
	}
	f.low += f.band * f.coef / coefOne
	high := in - f.low - f.band*f.damp/coefOne
	f.band += high * f.coef / coefOne
	var out int64
	if mode&LowPass != 0 {
		out += f.low
	}
	if mode&BandPass != 0 {
		out += f.band
	}
	if mode&HighPass != 0 {
		out += high
	}
	return out
}

func within(v, limit int64) bool { return v < limit && v > -limit }
