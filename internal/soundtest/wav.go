package soundtest

import (
	"encoding/binary"
	"math"
)

// WAV describes a .wav file for tests. Its zero values are what a plain PCM
// file has.
type WAV struct {
	Rate     int // 0 is 44100
	Bits     int // 0 is 16
	Channels int // 0 is 1
	Format   int // 0 is PCM
	Before   []byte
	After    []byte
	Claim    int // added to the size of the data in the header
	Data     []byte
}

// Chunk is a chunk of a .wav file, padded to an even length.
func Chunk(id string, data []byte) []byte {
	out := binary.LittleEndian.AppendUint32([]byte(id), uint32(len(data)))
	out = append(out, data...)
	if len(data)%2 != 0 {
		out = append(out, 0)
	}
	return out
}

func or(v, def int) int {
	if v == 0 {
		return def
	}
	return v
}

// Bytes is the whole file. Before goes ahead of the data chunk and After
// behind it.
func (w WAV) Bytes() []byte {
	le := binary.LittleEndian
	rate, bits, channels := or(w.Rate, 44100), or(w.Bits, 16), or(w.Channels, 1)
	frame := channels * bits / 8
	f := le.AppendUint16(nil, uint16(or(w.Format, 1)))
	f = le.AppendUint16(f, uint16(channels))
	f = le.AppendUint32(f, uint32(rate))
	f = le.AppendUint32(f, uint32(rate*frame))
	f = le.AppendUint16(f, uint16(frame))
	f = le.AppendUint16(f, uint16(bits))
	body := append([]byte("WAVE"), Chunk("fmt ", f)...)
	body = append(body, w.Before...)
	data := Chunk("data", w.Data)
	le.PutUint32(data[4:], uint32(len(w.Data)+w.Claim))
	body = append(append(body, data...), w.After...)
	return append(le.AppendUint32([]byte("RIFF"), uint32(len(body))), body...)
}

// Tone fills Data with a sine of freq Hz for a number of samples, on every
// channel, at a level from 0 to 1.
func (w WAV) Tone(freq, level float64, samples int) WAV {
	w.Data = nil
	for i := range samples {
		v := level * math.Sin(2*math.Pi*freq*float64(i)/float64(or(w.Rate, 44100)))
		for range or(w.Channels, 1) {
			if or(w.Bits, 16) == 16 {
				w.Data = binary.LittleEndian.AppendUint16(w.Data, uint16(int16(math.Round(v*32767))))
			} else {
				w.Data = append(w.Data, byte(128+math.Round(v*127)))
			}
		}
	}
	return w
}
