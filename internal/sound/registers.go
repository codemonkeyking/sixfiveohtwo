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

	// The sample channel (ADR 0122).
	RegSampleControl = 0x40
	RegSampleVolume  = 0x41
	RegSamplePeriod  = 0x42 // of a sample, in 1/PeriodOne cycles, low byte first
	RegSamplePeriodH = 0x43
	RegSampleBlock   = 0x44 // address of a block in main memory
	RegSampleLength  = 0x46 // of the block
	RegSampleCommand = 0x48
	RegSampleLeft    = 0x49 // bytes of the blocks still queued
	RegSampleLeftH   = 0x4a
	RegSampleHandle  = 0x4b
	RegSampleSize    = 0x4c // of the file, four bytes
	Registers        = 0x50
)

// Sample control bits.
const (
	SampleRun    = 0x01
	Sample16     = 0x02
	SampleStereo = 0x04
	SampleBusy   = 0x80 // reads 1 while samples are left
)

// Sample commands.
const (
	SamplePut   = 1 // queue a block
	SampleClear = 2 // drop everything
	SampleFile  = 3 // play an open file
	SampleMP3   = 4 // play an open MP3 file (ADR 0126)
)

const (
	// SampleQueue is how many bytes of blocks the device holds.
	SampleQueue = 8192
	// PeriodOne is a cycle in the units of a sample period.
	PeriodOne = 256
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
	FilterSamples = 0x08 // sends the sample channel
	LowPass       = 0x10
	BandPass      = 0x20
	HighPass      = 0x40
	Mute3         = 0x80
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
	case reg == RegSampleControl:
		return SampleRun | Sample16 | SampleStereo
	case reg == RegSampleVolume:
		return 0x0f
	case reg == RegSampleLeft || reg == RegSampleLeftH:
		return 0
	case reg >= RegSamplePeriod && reg < Registers:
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
	r[RegSampleVolume] = 0x0f
	return r
}
