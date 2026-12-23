package sound

import (
	"encoding/binary"
	"io"
)

// readAhead is how much of a file is read at a time.
const readAhead = 16384

// samples plays the sample channel (ADR 0122). A step's level lies on a
// straight line from the sample that sounds to the next one.
type samples struct {
	line    Timeline
	data    []byte // from the sample that sounds on
	file    io.ReadCloser
	control byte
	level   int64 // volume, 0 to 15
	period  uint16

	current, next int64 // the sample that sounds and the one after it
	known         bool  // whether they are up to date
}

func (s *samples) reset(cycle uint64) {
	s.drop()
	*s = samples{level: 0x0f}
	s.line.Clear(cycle)
	s.set(cycle, 0, 0)
}

// drop forgets the data and closes the file.
func (s *samples) drop() {
	s.close()
	s.data, s.known = nil, false
}

func (s *samples) close() {
	if s.file != nil {
		_ = s.file.Close()
		s.file = nil
	}
}

func (s *samples) set(cycle uint64, control byte, period uint16) {
	s.take(s.line.Set(cycle, control, period))
	s.control, s.period, s.known = control, period, false
}

func (s *samples) queue(cycle uint64, block []byte) {
	s.take(s.line.Add(cycle, uint64(len(block))))
	s.data, s.known = append(s.data, block...), false
}

func (s *samples) play(cycle uint64, file io.ReadCloser, size int64) {
	s.drop()
	s.line.File(cycle, uint64(size))
	s.file = file
	if size == 0 {
		s.close()
	}
}

func (s *samples) clear(cycle uint64) {
	s.drop()
	s.line.Clear(cycle)
}

// take drops the first n bytes, which are over.
func (s *samples) take(n uint64) {
	if n == 0 {
		return
	}
	s.known = false
	if s.line.have == 0 {
		s.drop()
		return
	}
	for n > 0 && s.fill(1) {
		k := min(n, uint64(len(s.data)))
		s.data = s.data[k:]
		n -= k
	}
}

// fill reads the file until there are n bytes, and reports whether there are.
// A file that ends or fails early leaves silence.
func (s *samples) fill(n int) bool {
	for len(s.data) < n && s.file != nil {
		more := make([]byte, readAhead)
		k, err := io.ReadFull(s.file, more)
		s.data = append(s.data[:len(s.data):len(s.data)], more[:k]...)
		if err != nil {
			s.close()
		}
	}
	return len(s.data) >= n
}

// step returns the level at cycle, in the units of a voice's.
func (s *samples) step(cycle uint64) int64 {
	s.take(s.line.settle(cycle))
	if s.line.period == 0 || !s.line.sounds() {
		return 0
	}
	if !s.known {
		s.current = s.at(0)
		if s.next = s.current; s.line.have >= 2*s.line.size {
			s.next = s.at(1)
		}
		s.known = true
	}
	v := s.current + (s.next-s.current)*int64(s.line.part)/int64(s.line.period)
	return v * s.level * voicePeak / (Amplitude * 15)
}

// at is the nth sample from now, as signed 16 bits.
func (s *samples) at(n int) int64 {
	size := int(s.line.size)
	if !s.fill((n + 1) * size) {
		return 0
	}
	b := s.data[n*size:]
	if s.control&Sample16 != 0 {
		v := int64(int16(binary.LittleEndian.Uint16(b)))
		if s.control&SampleStereo != 0 {
			v = (v + int64(int16(binary.LittleEndian.Uint16(b[2:])))) / 2
		}
		return v
	}
	v := (int64(b[0]) - 128) * 256
	if s.control&SampleStereo != 0 {
		v = (v + (int64(b[1])-128)*256) / 2
	}
	return v
}
