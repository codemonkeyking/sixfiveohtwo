package sound

// The device's registers (ADR 0121), counted from its first address. Each
// voice has a slot of VoiceStride bytes, and the shared registers follow.
const (
	Voices      = 3
	VoiceStride = 0x10

	RegControl  = 0x00 // in a voice's slot
	RegDuty     = 0x01 // pulse width in 1/256 of a wave
	RegPeriod   = 0x02 // of a wave, in cycles, low byte first
	RegPeriodH  = 0x03
	RegAttack   = 0x04 // attack in the high four bits, decay in the low
	RegSustain  = 0x05 // sustain in the high four bits, release in the low
	RegVolume   = 0x30
	RegFilter   = 0x31
	RegCutoff   = 0x32 // period of the cutoff frequency, low byte first
	RegCutoffH  = 0x33
	RegResonant = 0x34
	RegRoom     = 0x35 // how long it rings in the high four bits, how loud in the low
	Registers   = 0x40
)

// Control bits.
const (
	Gate     = 0x01
	Sync     = 0x02
	Ring     = 0x04
	Test     = 0x08
	Triangle = 0x10
	Sawtooth = 0x20
	Pulse    = 0x40
	Noise    = 0x80
	Waves    = Triangle | Sawtooth | Pulse | Noise
)

// Filter bits. The low three send voices 1 to 3 through the filter.
const (
	LowPass  = 0x10
	BandPass = 0x20
	HighPass = 0x40
	Mute3    = 0x80
)

// Mask is the bits a register keeps: none for an unused address.
func Mask(reg uint8) byte {
	switch {
	case reg < Voices*VoiceStride && reg%VoiceStride <= RegSustain:
		return 0xff
	case reg == RegVolume || reg == RegResonant:
		return 0x0f
	case reg == RegFilter || reg == RegCutoff || reg == RegCutoffH || reg == RegRoom:
		return 0xff
	}
	return 0
}

// PowerOn is what the registers hold at reset. A period and a control store
// are enough to hear a square wave.
func PowerOn() [Registers]byte {
	var r [Registers]byte
	for v := range Voices {
		r[v*VoiceStride+RegDuty] = 0x80
		r[v*VoiceStride+RegSustain] = 0xf0
	}
	r[RegVolume] = 0x0f
	return r
}
