package speaker

import (
	"bytes"
	"errors"
	"io"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

// fake is a device whose test pulls the queued bytes by hand.
type fake struct {
	src    io.Reader
	opens  int
	closed bool
	err    error
}

func newFake(warn io.Writer) (*Speaker, *fake) {
	f := &fake{}
	s := New(warn)
	s.open = func(src io.Reader) (io.Closer, error) {
		f.opens++
		f.src = src
		return f, f.err
	}
	s.stall = 20 * time.Millisecond
	return s, f
}

func (f *fake) Close() error { f.closed = true; return nil }

func (f *fake) pull(n int) []byte {
	p := make([]byte, n)
	_, _ = f.src.Read(p)
	return p
}

func tone(n int) []int16 {
	s := make([]int16, n)
	for i := range s {
		s[i] = 0x0102
	}
	return s
}

func TestSilenceNeverOpensTheDevice(t *testing.T) {
	s, f := newFake(io.Discard)
	if err := s.WriteSamples(make([]int16, 100000)); err != nil {
		t.Fatal(err)
	}
	if err := s.Close(); err != nil {
		t.Fatal(err)
	}
	if f.opens != 0 {
		t.Fatal("opened for silence")
	}
}

func TestFirstToneOpensAndPlaysAfterALead(t *testing.T) {
	s, f := newFake(io.Discard)
	_ = s.WriteSamples(tone(2))
	_ = s.WriteSamples(tone(1))
	got := f.pull(2*leadSamples + 8)
	want := append(make([]byte, 2*leadSamples), 2, 1, 2, 1, 2, 1, 0, 0)
	if f.opens != 1 || !bytes.Equal(got, want) {
		t.Fatalf("%d opens, tail % x", f.opens, got[2*leadSamples:])
	}
}

func TestSilenceIsKeptOnlyBrieflyAfterATone(t *testing.T) {
	s, f := newFake(io.Discard)
	_ = s.WriteSamples(tone(1))
	f.pull(2 * (leadSamples + 1))
	done := make(chan struct{})
	go func() {
		for range 100 {
			_ = s.WriteSamples(make([]int16, holdSamples))
		}
		close(done)
	}()
	pulled := 0
	for {
		select {
		case <-done:
			if pulled > 2*holdSamples {
				t.Fatalf("%d bytes of silence", pulled)
			}
			return
		default:
			s.mu.Lock()
			n := len(s.queue)
			s.mu.Unlock()
			f.pull(n)
			pulled += n
		}
	}
}

func TestAFullQueueBlocksTheWriter(t *testing.T) {
	s, f := newFake(io.Discard)
	s.stall = time.Minute
	done := make(chan struct{})
	go func() {
		_ = s.WriteSamples(tone(4 * queueSamples))
		close(done)
	}()
	select {
	case <-done:
		t.Fatal("did not block")
	case <-time.After(20 * time.Millisecond):
	}
	for {
		select {
		case <-done:
			if f.opens != 1 {
				t.Fatal("opens")
			}
			return
		default:
			s.mu.Lock()
			n := len(s.queue)
			s.mu.Unlock()
			if n > 2*queueSamples {
				t.Fatalf("queue grew to %d", n)
			}
			if n > 0 {
				f.pull(n)
			}
		}
	}
}

func TestCloseDrains(t *testing.T) {
	s, f := newFake(io.Discard)
	s.stall = time.Minute
	_ = s.WriteSamples(tone(10))
	done := make(chan struct{})
	go func() {
		_ = s.Close()
		close(done)
	}()
	select {
	case <-done:
		t.Fatal("closed with samples queued")
	case <-time.After(20 * time.Millisecond):
	}
	f.pull(2 * (leadSamples + 10))
	<-done
	if !f.closed {
		t.Fatal("device left open")
	}
}

func TestOpenFailureWarnsOnce(t *testing.T) {
	var warn strings.Builder
	s, f := newFake(&warn)
	f.err = errors.New("no card")
	for range 3 {
		if err := s.WriteSamples(tone(10)); err != nil {
			t.Fatal(err)
		}
	}
	if err := s.Close(); err != nil {
		t.Fatal(err)
	}
	if f.opens != 1 || strings.Count(warn.String(), "\n") != 1 || !strings.Contains(warn.String(), "no card") {
		t.Fatalf("%d %q", f.opens, warn.String())
	}
}

func TestAStalledDeviceWarnsAndGoesSilent(t *testing.T) {
	var warn strings.Builder
	s, _ := newFake(&warn)
	_ = s.WriteSamples(tone(4 * queueSamples))
	_ = s.WriteSamples(tone(4 * queueSamples))
	if err := s.Close(); err != nil {
		t.Fatal(err)
	}
	if strings.Count(warn.String(), "\n") != 1 {
		t.Fatalf("%q", warn.String())
	}
}

// A steady tone must reach the device unbroken. The model follows oto on
// macOS in virtual time: the system takes 3072 samples at once from the
// player, which then reads deviceBuffer samples whenever it holds fewer. A
// frame is written 60 times a second, and one a second is 50 ms late, as when
// the window is slow to paint.
func TestASteadyToneHasNoGaps(t *testing.T) {
	const (
		request = 3072
		frame   = sound.Rate / 60
		late    = sound.Rate / 20
		seconds = 60
	)
	s, f := newFake(io.Discard)
	var player, heard []byte
	written := 0
	for now := 0; now < seconds*sound.Rate; now++ {
		for {
			due := written * frame
			if written%60 == 30 {
				due += late
			}
			if now < due {
				break
			}
			_ = s.WriteSamples(tone(frame))
			written++
		}
		if now%request != 0 {
			continue
		}
		got := make([]byte, 2*request) // what the player lacks stays silent
		n := copy(got, player)
		player = player[n:]
		heard = append(heard, got...)
		for len(player) < 2*deviceBuffer {
			player = append(player, f.pull(2*deviceBuffer)...)
		}
	}
	first := bytes.IndexByte(heard, 2)
	if first < 0 {
		t.Fatal("no tone")
	}
	if silent := bytes.Count(heard[first:], []byte{0, 0}); silent != 0 {
		t.Fatalf("%d silent samples in the tone", silent)
	}
}

// A gap is the queue running empty in the middle of a sound. Silence written
// after a sound ends it, so what follows is a new sound.
func TestGapsCountsOnlyBreaksInASound(t *testing.T) {
	s, f := newFake(io.Discard)
	empty := func() { f.pull(2 * (leadSamples + 100)) }
	_ = s.WriteSamples(tone(10))
	empty()
	_ = s.WriteSamples(append(tone(10), 0)) // late: a gap, then the end
	empty()
	_ = s.WriteSamples(make([]int16, 10))
	empty()
	_ = s.WriteSamples(tone(10)) // a new sound
	if s.Gaps() != 1 {
		t.Fatalf("%d gaps, want 1", s.Gaps())
	}
}

// A stall in a silence can leave a few samples in the queue. The next sound
// still gets its whole lead, or the first hiccup would break it.
func TestASoundAfterAThinSilenceGetsItsLead(t *testing.T) {
	s, f := newFake(io.Discard)
	_ = s.WriteSamples(tone(10))
	_ = s.WriteSamples(make([]int16, 100))
	f.pull(2 * (leadSamples + 10 + 90)) // 10 silent samples are left
	_ = s.WriteSamples(tone(10))
	got := f.pull(2 * (leadSamples + 10))
	if first := bytes.IndexByte(got, 2) / 2; first != leadSamples {
		t.Fatalf("%d samples before the sound, want %d", first, leadSamples)
	}
	if s.Gaps() != 0 {
		t.Fatalf("%d gaps", s.Gaps())
	}
}
