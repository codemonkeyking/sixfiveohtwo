package sound_test

import (
	"encoding/binary"
	"os"
	"path/filepath"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

func TestWAVHeaderAndSizes(t *testing.T) {
	path := filepath.Join(t.TempDir(), "a.wav")
	w, err := sound.CreateWAV(path)
	if err != nil {
		t.Fatal(err)
	}
	if err := w.WriteSamples([]int16{1, -2}); err != nil {
		t.Fatal(err)
	}
	if err := w.WriteSamples([]int16{3}); err != nil {
		t.Fatal(err)
	}
	if err := w.Close(); err != nil {
		t.Fatal(err)
	}
	b, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	le := binary.LittleEndian
	if len(b) != 50 || string(b[:4]) != "RIFF" || string(b[8:16]) != "WAVEfmt " || string(b[36:40]) != "data" {
		t.Fatalf("% x", b)
	}
	if le.Uint32(b[4:]) != 42 || le.Uint32(b[40:]) != 6 {
		t.Fatal("sizes")
	}
	// PCM, one channel, 44100 Hz, 88200 B/s, 2-byte frames, 16 bits.
	if le.Uint16(b[20:]) != 1 || le.Uint16(b[22:]) != 1 || le.Uint32(b[24:]) != 44100 ||
		le.Uint32(b[28:]) != 88200 || le.Uint16(b[32:]) != 2 || le.Uint16(b[34:]) != 16 {
		t.Fatalf("format % x", b[16:36])
	}
	if int16(le.Uint16(b[46:])) != -2 {
		t.Fatal("samples")
	}
}

func TestWAVErrors(t *testing.T) {
	if _, err := sound.CreateWAV(filepath.Join(t.TempDir(), "no", "a.wav")); err == nil {
		t.Fatal("missing directory")
	}
	w, err := sound.CreateWAV(filepath.Join(t.TempDir(), "a.wav"))
	if err != nil {
		t.Fatal(err)
	}
	if err := w.Close(); err != nil {
		t.Fatal(err)
	}
	// Past the buffer, a write reaches the closed file.
	if err := w.WriteSamples(make([]int16, 1<<16)); err == nil {
		t.Fatal("write after close")
	}
	if err := w.Close(); err == nil {
		t.Fatal("second close")
	}
}
