package sound

import "math/bits"

const (
	roomLines = 8
	roomOne   = 256 // the room counts a sample level of 1 as this

	// treble is how much of each new level a line lets through at once, in
	// 1/256. The rest smooths it, so high tones fade sooner.
	treble = 154
)

// The lengths, in samples, share no factors, so that the echoes never pile
// up. The lines are 32 to 66 ms; the shorter stages before them spread a
// sound out before it enters.
var (
	lineLength   = [roomLines]int{1433, 1601, 1867, 2053, 2251, 2399, 2617, 2903}
	spreadLength = [...]int{241, 557, 1051}
)

// keeps is what is left of a level a sample later, in 1/2^64, for each room:
// a fall of 60 dB in 0.3, 0.4, 0.5, 0.6, 0.75, 0.9, 1.1, 1.4, 1.7, 2.1, 2.7,
// 3.3, 4.2, 5.2, 6.4 and 8 seconds.
var keeps = [16]uint64{
	18437115023573487590, 18439521814790698695, 18440966040326653344, 18441928920191769686,
	18442891850332865746, 18443533831692659314, 18444117470502505458, 18444680282560536763,
	18445044464220131306, 18445368187287429006, 18445673930956739518, 18445868497748587949,
	18446056117670115007, 18446188414915865580, 18446292599664721929, 18446382893589712644,
}

// room is a space that the sound rings in: delay lines that feed each other.
// Every division rounds toward zero, so the ringing ends.
type room struct {
	wet    int64 // 0 to 15, 0 is off
	gain   [roomLines]int64
	scale  int64 // keeps a long room as loud as a short one, in 1/2^32
	line   [roomLines]delay
	smooth [roomLines]int64
	spread [len(spreadLength)]delay
}

// delay is a ring of samples, used up to a length of its own.
type delay struct {
	buf [2903]int64
	at  int
}

func (d *delay) push(v int64, length int) {
	d.buf[d.at] = v
	if d.at++; d.at == length {
		d.at = 0
	}
}

func (r *room) set(setting byte) {
	wet := int64(setting & 15)
	if wet == 0 {
		if r.wet != 0 {
			*r = room{}
		}
		return
	}
	r.wet = wet
	keep := keeps[setting>>4]
	for i, length := range lineLength {
		r.gain[i] = int64(power(keep, length) >> 32)
	}
	middle := power(keep, lineLength[roomLines/2]) >> 32
	r.scale = int64(root((1<<32 - middle*middle>>32) << 32))
}

// power is x to the n, both in 1/2^64.
func power(x uint64, n int) uint64 {
	out := ^uint64(0)
	for ; n > 0; n >>= 1 {
		if n&1 != 0 {
			out, _ = bits.Mul64(out, x)
		}
		x, _ = bits.Mul64(x, x)
	}
	return out
}

// root is the square root, rounded down.
func root(x uint64) uint64 {
	var out uint64
	for bit := uint64(1) << 31; bit > 0; bit >>= 1 {
		if next := out | bit; next*next <= x {
			out = next
		}
	}
	return out
}

// step takes the next sample and returns what the room adds to it.
func (r *room) step(in int64) int64 {
	if r.wet == 0 {
		return 0
	}
	for i, length := range spreadLength {
		d := &r.spread[i]
		out := d.buf[d.at] - in/2
		d.push(in+out/2, length)
		in = out
	}
	var out, shared int64
	var back [roomLines]int64
	for i := range r.line {
		v := r.line[i].buf[r.line[i].at]
		out += v
		r.smooth[i] = (v*treble + r.smooth[i]*(256-treble)) / 256
		back[i] = r.smooth[i] * r.gain[i] / (1 << 32)
		shared += back[i]
	}
	// Each line hears all the others, and nothing is gained or lost by it.
	shared /= roomLines / 2
	for i, length := range lineLength {
		r.line[i].push(back[i]-shared+in, length)
		in = -in
	}
	// Eight unrelated lines add up to about 2.8 times one.
	return out * r.scale / (1 << 32) * 91 / 256 * r.wet / 15
}
