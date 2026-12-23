package sound

const (
	wave      = 1 << 32 // phase of a whole wave
	noiseSeed = 0x7ffff8
)

// voice is an oscillator and its envelope.
type voice struct {
	control byte
	duty    uint64
	period  uint64 // cycles
	stride  uint64 // phase a step adds
	phase   uint64
	wrapped bool // whether the last step started a wave
	noise   uint32

	attack, decay, release uint64 // cycles for one step of the envelope
	sustain                int64
	state                  envState
	env                    int64  // 0 to 255
	count                  uint64 // cycles since the envelope's last step
	slow                   int    // steps skipped, near silence
}

type envState int

const (
	releasing envState = iota
	attacking
	decaying
)

// envCycles is how long an envelope step takes for each rate. An attack is
// 255 steps, so these give 2, 8, 16, 24, 38, 56, 68, 80, 100, 250, 500, 800,
// 1000, 3000, 5000 and 8000 ms at 1,023,000 Hz. Decay and release take about
// three times as long, because they slow down.
var envCycles = [16]uint64{8, 32, 64, 96, 152, 225, 273, 321, 401, 1003, 2006, 3209, 4012, 12035, 20059, 32094}

// slowdown is how many steps' time one step down takes at a level.
func slowdown(level int64) int {
	switch {
	case level > 93:
		return 1
	case level > 54:
		return 2
	case level > 26:
		return 4
	case level > 14:
		return 8
	case level > 6:
		return 16
	}
	return 30
}

// set takes a voice's registers. The gate starts and ends the envelope only
// when it changes.
func (v *voice) set(hz uint64, regs []byte) {
	control := regs[RegControl]
	if changed := control ^ v.control; changed&Gate != 0 {
		v.count, v.slow = 0, 0
		v.state = releasing
		if control&Gate != 0 {
			v.state = attacking
		}
	}
	v.control = control
	v.duty = uint64(regs[RegDuty])
	if period := word(regs[RegPeriod:]); period != v.period {
		v.period, v.stride = period, 0
		if period >= 2 {
			v.stride = wave * hz / (period * stepRate)
		}
	}
	v.attack, v.decay = envCycles[regs[RegAttack]>>4], envCycles[regs[RegAttack]&15]
	v.sustain, v.release = int64(regs[RegSustain]>>4)*17, envCycles[regs[RegSustain]&15]
	if control&Test != 0 {
		v.phase, v.noise, v.wrapped = 0, noiseSeed, false
	}
}

// advance moves the wave on by a step and the envelope by cycles.
func (v *voice) advance(cycles uint64) {
	v.count += cycles
	for v.envStep() {
		continue
	}
	if v.control&Test != 0 {
		return
	}
	next := v.phase + v.stride
	// The noise takes a new level 16 times a wave.
	for n := next>>28 - v.phase>>28; n > 0; n-- {
		v.noise = v.noise<<1&0x7fffff | (v.noise>>22^v.noise>>17)&1
	}
	v.wrapped = next >= wave
	v.phase = next % wave
}

// envStep takes one step of the envelope if its time has come.
func (v *voice) envStep() bool {
	step := v.release
	switch v.state {
	case attacking:
		step = v.attack
	case decaying:
		step = v.decay
	}
	if v.count < step {
		return false
	}
	v.count -= step
	if v.state == attacking {
		if v.env = min(v.env+1, 255); v.env == 255 {
			v.state = decaying
		}
		return true
	}
	if v.env == 0 || v.state == decaying && v.env <= v.sustain {
		v.count, v.slow = 0, 0
		return false
	}
	if v.slow++; v.slow >= slowdown(v.env) {
		v.slow = 0
		v.env--
	}
	return true
}

// syncTo restarts the wave when src has just started one, from the moment it
// did so.
func (v *voice) syncTo(src *voice) {
	if src.wrapped && v.period >= 2 && v.control&Test == 0 {
		v.phase = src.phase * src.period / v.period % wave
	}
}

// level is the wave, scaled by the envelope: up to voicePeak either way.
func (v *voice) level(src *voice) int64 {
	if v.env == 0 || v.control&Waves == 0 || v.period < 2 {
		return 0
	}
	out := uint64(0xfff)
	if v.control&Triangle != 0 {
		p := v.phase
		if v.control&Ring != 0 && src.phase >= wave/2 {
			p ^= wave / 2
		}
		if p >= wave/2 {
			p = wave - 1 - p
		}
		out &= p >> 19
	}
	if v.control&Sawtooth != 0 {
		out &= v.phase >> 20
	}
	if v.control&Pulse != 0 && v.phase>>24 >= v.duty {
		out = 0
	}
	if v.control&Noise != 0 {
		out &= noiseLevel(v.noise)
	}
	return (2*int64(out) - 4095) * v.env
}

// noiseLevel spreads eight bits of the shift register over a level, as the
// SID does, so that levels that follow each other are not alike.
func noiseLevel(n uint32) uint64 {
	var out uint32
	for _, bit := range [...]uint{20, 18, 14, 11, 9, 5, 2, 0} {
		out = out<<1 | n>>bit&1
	}
	return uint64(out) << 4
}
