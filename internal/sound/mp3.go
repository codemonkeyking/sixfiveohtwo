package sound

import (
	"bufio"
	"errors"
	"fmt"
	"io"

	"github.com/hajimehoshi/go-mp3"
)

// MP3 is an MP3 file as the sample channel plays it (ADR 0126): signed 16-bit
// samples, left and right, whatever the file has. It decodes as it is read, so
// a file nobody hears costs only the scan of its frame headers.
type MP3 struct {
	Rate int   // samples a second
	Size int64 // bytes it decodes to

	file       io.ReadSeekCloser
	start, end int64 // of its frames in the file
	decoder    io.Reader
}

// mp3Frame is what a frame header says.
type mp3Frame struct {
	rate          int
	size, samples int64 // bytes in the file, and samples a channel
}

var (
	mp3Kilobits  = [15]int64{0, 32, 40, 48, 56, 64, 80, 96, 112, 128, 160, 192, 224, 256, 320}
	mp3Kilobits2 = [15]int64{0, 8, 16, 24, 32, 40, 48, 56, 64, 80, 96, 112, 128, 144, 160}
	mp3Rates     = [3]int{44100, 48000, 32000}
)

const (
	mp3Header  = 4
	id3Header  = 10
	id3Footer  = 0x10 // flag
	mp3Decoded = 4    // bytes in a decoded sample
)

// parseMP3Frame reads the header of a frame the decoder can take: Layer III of
// MPEG-1 or MPEG-2, with a bit rate.
func parseMP3Frame(h []byte) (f mp3Frame, err error) {
	bits, rate := h[2]>>4, h[2]>>2&3
	version := h[1] >> 3 & 3 // 0 is MPEG-2.5, 2 MPEG-2 and 3 MPEG-1
	if h[0] != 0xff || h[1]&0xe0 != 0xe0 || version < 2 || h[1]>>1&3 != 1 || bits == 0 || bits == 15 || rate == 3 {
		return f, fmt.Errorf("% X is not the header of an MPEG-1 or MPEG-2 Layer III frame", h)
	}
	f = mp3Frame{rate: mp3Rates[rate], samples: 1152}
	kilobits := mp3Kilobits[bits]
	if version == 2 {
		f.rate, f.samples, kilobits = f.rate/2, 576, mp3Kilobits2[bits]
	}
	f.size = f.samples/8*kilobits*1000/int64(f.rate) + int64(h[2]>>1&1)
	return f, nil
}

// OpenMP3 finds the frames of file, wherever it stands, and leaves closing it
// to the caller when it is not an MP3 the device plays. Its frames follow each
// other from the first, which only ID3v2 tags and zeros come before, up to
// anything that is not a whole frame of the same kind.
func OpenMP3(file io.ReadSeekCloser) (*MP3, error) {
	if _, err := file.Seek(0, io.SeekStart); err != nil {
		return nil, err
	}
	r := bufio.NewReader(file)
	at, err := skipID3(r)
	if err != nil {
		return nil, err
	}
	m := &MP3{file: file, start: at, end: at}
	for n := 0; ; n++ {
		h, err := r.Peek(mp3Header)
		if n > 0 && len(h) == 0 && errors.Is(err, io.EOF) {
			return m, nil
		}
		var f mp3Frame
		if err == nil {
			f, err = parseMP3Frame(h)
		}
		if err == nil && n > 0 && f.rate != m.Rate {
			err = fmt.Errorf("%d Hz after %d", f.rate, m.Rate)
		}
		if err != nil {
			// One frame alone can be chance.
			if n < 2 {
				return nil, fmt.Errorf("no MP3 frames at byte %d: %w", at, err)
			}
			return m, nil
		}
		if _, err := io.CopyN(io.Discard, r, f.size); err != nil {
			if n == 0 {
				return nil, fmt.Errorf("the MP3 frame at byte %d is cut short: %w", at, err)
			}
			return m, nil
		}
		at += f.size
		m.Rate, m.end = f.rate, at
		m.Size += f.samples * mp3Decoded
	}
}

// skipID3 reads past the ID3v2 tags and zeros at the start of a file and
// returns how many bytes they are.
func skipID3(r *bufio.Reader) (at int64, err error) {
	for {
		h, _ := r.Peek(id3Header)
		n := int64(0)
		switch {
		case len(h) == id3Header && string(h[:3]) == "ID3":
			n = id3Header
			if h[5]&id3Footer != 0 {
				n += id3Header
			}
			n += int64(h[6]&0x7f)<<21 | int64(h[7]&0x7f)<<14 | int64(h[8]&0x7f)<<7 | int64(h[9]&0x7f)
		case len(h) > 0 && h[0] == 0:
			n = 1
		default:
			return at, nil
		}
		if _, err := io.CopyN(io.Discard, r, n); err != nil {
			return at, fmt.Errorf("the ID3 tag at byte %d is cut short: %w", at, err)
		}
		at += n
	}
}

// Read decodes. Damage the decoder cannot take ends the sound.
func (m *MP3) Read(b []byte) (n int, err error) {
	defer func() {
		if p := recover(); p != nil {
			n, err = 0, fmt.Errorf("the MP3 decoder failed: %v", p)
		}
	}()
	if m.decoder == nil {
		if _, err := m.file.Seek(m.start, io.SeekStart); err != nil {
			return 0, err
		}
		// Just the frames, and no Seek, which would make it scan them again.
		d, err := mp3.NewDecoder(io.LimitReader(m.file, m.end-m.start))
		if err != nil {
			return 0, err
		}
		m.decoder = io.LimitReader(d, m.Size)
	}
	return m.decoder.Read(b)
}

// Close closes the file.
func (m *MP3) Close() error { return m.file.Close() }
