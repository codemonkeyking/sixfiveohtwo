package sound

import (
	"bufio"
	"encoding/binary"
	"io"
	"os"
)

const headerSize = 44

// WAV writes samples to a mono 16-bit PCM file as they arrive.
type WAV struct {
	f     *os.File
	w     *bufio.Writer
	bytes uint32
}

// CreateWAV starts the file at path.
func CreateWAV(path string) (*WAV, error) {
	f, err := os.Create(path)
	if err != nil {
		return nil, err
	}
	w := &WAV{f: f, w: bufio.NewWriter(f)}
	// Close fills in the two sizes.
	if _, err := w.w.Write(header(0)); err != nil {
		_ = f.Close()
		return nil, err
	}
	return w, nil
}

func header(data uint32) []byte {
	le := binary.LittleEndian
	h := make([]byte, 0, headerSize)
	h = append(h, "RIFF"...)
	h = le.AppendUint32(h, headerSize-8+data)
	h = append(h, "WAVEfmt "...)
	h = le.AppendUint32(h, 16)     // format chunk size
	h = le.AppendUint16(h, 1)      // PCM
	h = le.AppendUint16(h, 1)      // channels
	h = le.AppendUint32(h, Rate)   // samples per second
	h = le.AppendUint32(h, Rate*2) // bytes per second
	h = le.AppendUint16(h, 2)      // bytes per sample frame
	h = le.AppendUint16(h, 16)     // bits per sample
	h = append(h, "data"...)
	return le.AppendUint32(h, data)
}

// WriteSamples appends samples.
func (w *WAV) WriteSamples(samples []int16) error {
	if err := binary.Write(w.w, binary.LittleEndian, samples); err != nil {
		return err
	}
	w.bytes += uint32(2 * len(samples))
	return nil
}

// Close writes the sizes and closes the file.
func (w *WAV) Close() error {
	err := w.w.Flush()
	if err == nil {
		if _, err = w.f.Seek(0, io.SeekStart); err == nil {
			_, err = w.f.Write(header(w.bytes))
		}
	}
	if cerr := w.f.Close(); err == nil {
		err = cerr
	}
	return err
}
