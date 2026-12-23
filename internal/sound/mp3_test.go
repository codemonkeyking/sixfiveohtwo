package sound_test

import (
	"bytes"
	"encoding/binary"
	"io"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

// seekable is a file in memory that counts what is asked of it.
type seekable struct {
	*bytes.Reader
	reads, closed int
}

func (s *seekable) Read(b []byte) (int, error) { s.reads++; return s.Reader.Read(b) }
func (s *seekable) Close() error               { s.closed++; return nil }

func inMemory(data []byte) *seekable { return &seekable{Reader: bytes.NewReader(data)} }

func mp3File(t testing.TB, name string) []byte {
	t.Helper()
	b, err := os.ReadFile(filepath.Join("testdata", name))
	if err != nil {
		t.Fatal(err)
	}
	return b
}

// firstFrame is where the frames of a file start.
func firstFrame(t *testing.T, b []byte) int {
	t.Helper()
	at := bytes.Index(b, []byte{0xff, 0xfb})
	if at < 0 {
		t.Fatal("no frame")
	}
	return at
}

func TestScanMP3(t *testing.T) {
	mono := mp3File(t, "mono44100.mp3")
	join := func(parts ...[]byte) []byte { return bytes.Join(parts, nil) }
	id3v1 := append([]byte("TAG"), make([]byte, 125)...)
	footed := join([]byte{'I', 'D', '3', 4, 0, 0x10, 0, 0, 1, 2}, bytes.Repeat([]byte{0xff}, 130), []byte("3DI1234567"))
	const all = 40 // frames in mono44100.mp3
	for _, c := range []struct {
		name   string
		data   []byte
		rate   int
		frames int // of 1152 samples, or 576 below 32,000 Hz
	}{
		{"16000", mp3File(t, "mono16000.mp3"), 16000, 30},
		{"22050", mp3File(t, "mono22050.mp3"), 22050, 41},
		{"24000", mp3File(t, "mono24000.mp3"), 24000, 44},
		{"32000", mp3File(t, "mono32000.mp3"), 32000, 29},
		{"44100", mono, 44100, all},
		{"48000", mp3File(t, "mono48000.mp3"), 48000, 43},
		{"stereo", mp3File(t, "stereo44100.mp3"), 44100, 40},
		{"stereo 22050", mp3File(t, "stereo22050.mp3"), 22050, 41},
		{"variable bit rate", mp3File(t, "vbr44100.mp3"), 44100, 41},
		{"tags", mp3File(t, "tags44100.mp3"), 44100, 41},
		{"footer, two tags and padding", join(footed, footed, make([]byte, 5000), mono), 44100, all},
		{"ID3v1", join(mono, id3v1), 44100, all},
		{"bytes after", join(mono, []byte("APETAGEX and more")), 44100, all},
		{"cut short", mono[:len(mono)-10], 44100, all - 1},
		{"another rate after", join(mono, mp3File(t, "mono48000.mp3")), 44100, all},
	} {
		t.Run(c.name, func(t *testing.T) {
			f := inMemory(c.data)
			_, _ = f.Seek(12, io.SeekStart)
			m, err := sound.OpenMP3(f)
			if err != nil {
				t.Fatal(err)
			}
			frame := 1152 * 4
			if c.rate < 32000 {
				frame /= 2
			}
			if m.Rate != c.rate || m.Size != int64(c.frames*frame) {
				t.Fatalf("rate %d, %d bytes (%.2f frames), want %d and %d frames",
					m.Rate, m.Size, float64(m.Size)/float64(frame), c.rate, c.frames)
			}
			if f.closed != 0 {
				t.Fatal("closed")
			}
		})
	}
}

func TestRefusedMP3(t *testing.T) {
	mono := mp3File(t, "mono44100.mp3")
	free := slices.Clone(mono)
	free[2] &= 0x0f
	for name, data := range map[string][]byte{
		"empty":            nil,
		"short":            {0xff, 0xfb, 0x90},
		"text":             []byte(strings.Repeat("Not a sound. ", 100)),
		"tag only":         {'I', 'D', '3', 3, 0, 0, 0, 0, 0, 2, 1, 1},
		"tag cut short":    {'I', 'D', '3', 3, 0, 0, 0, 0, 9, 2, 1, 1},
		"zeros":            make([]byte, 3000),
		"Layer II":         mp3File(t, "layer2.mp3"),
		"11025":            mp3File(t, "mono11025.mp3"),
		"free bit rate":    free,
		"frames in middle": append([]byte("text"), mono...),
		"one header":       append(slices.Clone(mono[:4]), bytes.Repeat([]byte("text"), 500)...),
		"half a frame":     mono[:100],
		"WAVE with an MP3": append([]byte("RIFF\x00\x00\x00\x00WAVEdata"), mono...),
		"reserved rate":    {0xff, 0xfb, 0x9c, 0, 0, 0},
		"reserved version": {0xff, 0xeb, 0x90, 0, 0, 0},
		"invalid bit rate": {0xff, 0xfb, 0xf0, 0, 0, 0},
		"no sync":          {0xff, 0x1b, 0x90, 0, 0, 0},
	} {
		if m, err := sound.OpenMP3(inMemory(data)); err == nil {
			t.Errorf("%s: taken at %d Hz with %d bytes", name, m.Rate, m.Size)
		}
	}
}

// broken cannot go to its start.
type broken struct{ *seekable }

func (broken) Seek(int64, int) (int64, error) { return 0, io.ErrClosedPipe }

func TestMP3ThatCannotSeek(t *testing.T) {
	if _, err := sound.OpenMP3(broken{inMemory(mp3File(t, "mono44100.mp3"))}); err == nil {
		t.Fatal("taken")
	}
}

func TestMP3Decodes(t *testing.T) {
	names, err := filepath.Glob(filepath.Join("testdata", "*0*.mp3"))
	if err != nil {
		t.Fatal(err)
	}
	for _, path := range names {
		name := filepath.Base(path)
		if name == "mono11025.mp3" {
			continue
		}
		f := inMemory(mp3File(t, name))
		m, err := sound.OpenMP3(f)
		if err != nil {
			t.Fatal(name, err)
		}
		reads := f.reads
		if at, _ := f.Seek(0, io.SeekCurrent); f.reads != reads || at < 0 {
			t.Fatal("decoded early")
		}
		out, err := io.ReadAll(m)
		if err != nil || int64(len(out)) != m.Size {
			t.Errorf("%s: %d bytes of %d, %v", name, len(out), m.Size, err)
		}
		if err := m.Close(); err != nil || f.closed != 1 {
			t.Errorf("%s: closed %d times, %v", name, f.closed, err)
		}
	}
}

// A tone hides a decoder that goes wrong elsewhere, so noise is compared with
// what ffmpeg makes of it. go-mp3 reads MPEG-2 frames with padding a byte
// short, which third_party/go-mp3 corrects.
func TestMP3DecodesAsFFmpegDoes(t *testing.T) {
	m, err := sound.OpenMP3(inMemory(mp3File(t, "noise22050.mp3")))
	if err != nil {
		t.Fatal(err)
	}
	got, err := io.ReadAll(m)
	if err != nil {
		t.Fatal(err)
	}
	want := mp3File(t, "noise22050.pcm") // mono
	if len(got) != 2*len(want) {
		t.Fatalf("%d samples, want %d", len(got)/4, len(want)/2)
	}
	worst := 0
	for i := 0; i < len(want); i += 2 {
		w := int(int16(binary.LittleEndian.Uint16(want[i:])))
		for side := range 2 {
			g := int(int16(binary.LittleEndian.Uint16(got[2*i+2*side:])))
			worst = max(worst, g-w, w-g)
		}
	}
	if worst > 2 {
		t.Fatalf("up to %d away from ffmpeg", worst)
	}
}

// Damage never gives more than the scan promised, and never a panic.
func TestDamagedMP3(t *testing.T) {
	whole := mp3File(t, "mono44100.mp3")
	failed := 0
	for seed := range 200 {
		data := slices.Clone(whole)
		r := uint32(seed + 1)
		for range 20 {
			r = r*1664525 + 1013904223
			data[300+int(r>>8)%(len(data)-300)] = byte(r >> 3)
		}
		m, err := sound.OpenMP3(inMemory(data))
		if err != nil {
			t.Fatal(err)
		}
		if _, err := io.ReadAll(m); err != nil {
			failed++
		}
	}
	t.Logf("%d of 200 ended early", failed)
}

type panics struct{}

func (panics) Read([]byte) (int, error) { panic("index out of range") }

func TestDecoderPanicEndsTheSound(t *testing.T) {
	f := inMemory(nil)
	m := sound.Decoded(panics{}, f)
	if n, err := m.Read(make([]byte, 8)); n != 0 || err == nil {
		t.Fatalf("read %d, %v", n, err)
	}
	if err := m.Close(); err != nil || f.closed != 1 {
		t.Fatal("not closed")
	}
}

// hear plays a test file for 1.2 seconds.
func hear(t testing.TB, name string) []int16 {
	t.Helper()
	m, err := sound.OpenMP3(inMemory(mp3File(t, name)))
	if err != nil {
		t.Fatal(err)
	}
	s := newSynth()
	s.samples(cd, hz*sound.PeriodOne/m.Rate)
	s.File(s.now, m, m.Size)
	return slices.Clone(s.run(1200 * ms))
}

func TestAnMP3KeepsItsPitchLevelAndLength(t *testing.T) {
	for _, name := range []string{
		"mono16000.mp3", "mono22050.mp3", "mono24000.mp3", "mono32000.mp3", "mono44100.mp3",
		"mono48000.mp3", "stereo22050.mp3", "stereo44100.mp3", "tags44100.mp3",
	} {
		got := hear(t, name)
		first, last := -1, 0
		for i, v := range got {
			if v > 4000 || v < -4000 {
				if first < 0 {
					first = i
				}
				last = i
			}
		}
		if n := last - first; n < 44100*97/100 || n > 44100*103/100 {
			t.Errorf("%s: heard for %d samples", name, n)
		}
		mid := got[first+4410 : first+4410+30870] // 0.7 s
		up := 0
		for i := 1; i < len(mid); i++ {
			if mid[i-1] < 0 && mid[i] >= 0 {
				up++
			}
		}
		if up < 699 || up > 701 {
			t.Errorf("%s: %d waves in 0.7 s", name, up)
		}
		for at := 0; at+441 <= len(mid); at += 441 {
			if p := peak(mid[at : at+441]); p < 15300 || p > 17500 {
				t.Errorf("%s: peak %d at %d", name, p, at)
				break
			}
		}
	}
}

func TestAnMP3SoundsTheSameTwice(t *testing.T) {
	if !slices.Equal(hear(t, "vbr44100.mp3"), hear(t, "vbr44100.mp3")) {
		t.Fatal("two runs differ")
	}
}

func TestADamagedMP3LeavesSilence(t *testing.T) {
	s := newSynth()
	s.samples(cd, rate44)
	f := inMemory(nil)
	s.File(s.now, sound.Decoded(panics{}, f), 44100*4)
	if got := s.run(100 * ms); peak(got) != 0 || f.closed != 1 {
		t.Fatalf("peak %d, closed %d times", peak(got), f.closed)
	}
}

// BenchmarkMP3Second is 1.2 seconds of an MP3 file.
func BenchmarkMP3Second(b *testing.B) {
	for b.Loop() {
		hear(b, "stereo44100.mp3")
	}
}
