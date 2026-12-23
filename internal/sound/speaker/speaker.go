// Package speaker plays samples on the host's default audio output (ADR
// 0114). The device opens at the first tone.
package speaker

import (
	"encoding/binary"
	"errors"
	"fmt"
	"io"
	"slices"
	"sync"
	"time"

	"github.com/ebitengine/oto/v3"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

// macOS takes about 70 ms of samples at once, so the player has to hold more
// than that. It reads deviceBuffer samples whenever it holds fewer, so it can
// take nearly two reads ahead; the lead covers both and a frame 50 ms late.
// Anything less plays silence in the middle of a note.
const (
	queueSamples = sound.Rate * 2 / 5  // 400 ms waiting before a writer blocks
	leadSamples  = sound.Rate / 5      // 200 ms of slack before a new sound
	holdSamples  = sound.Rate          // 1 s of silence kept after a tone
	deviceBuffer = sound.Rate * 3 / 40 // 75 ms inside the player

	// closeWait lets the player's and the system's buffers run out.
	closeWait = 400 * time.Millisecond
)

// Speaker is a sound.Output. Writing blocks while the queue is full, which
// keeps a program that never waits in step with what is heard.
type Speaker struct {
	open    func(io.Reader) (io.Closer, error)
	stall   time.Duration // how long the device may take no samples
	warn    io.Writer
	drained chan struct{}

	// The fields below belong to the writer.
	device io.Closer
	failed bool
	hold   int  // silent samples still worth playing
	loud   bool // whether the last samples written held sound
	gaps   int

	mu    sync.Mutex
	queue []byte
}

// New returns a speaker that reports a failing device once on warn.
func New(warn io.Writer) *Speaker {
	return &Speaker{open: openOto, stall: time.Second, warn: warn, drained: make(chan struct{}, 1)}
}

// WriteSamples queues samples. Silence opens nothing, and only the first
// second of it after a tone is played, so a quiet program is never slowed.
func (s *Speaker) WriteSamples(samples []int16) error {
	if s.failed {
		return nil
	}
	silent := !slices.ContainsFunc(samples, func(v int16) bool { return v != 0 })
	if silent {
		samples = samples[:min(len(samples), s.hold)]
		s.hold -= len(samples)
	} else {
		s.hold = holdSamples
	}
	if len(samples) == 0 {
		return nil
	}
	data, _ := binary.Append(nil, binary.LittleEndian, samples)
	if s.device == nil {
		device, err := s.open(s)
		if err != nil {
			s.fail(err)
			return nil
		}
		s.device = device
	}
	s.mu.Lock()
	// A new sound starts with the whole lead, also when a stall in the
	// silence before it left less than that in the queue.
	gap := s.loud && len(s.queue) == 0
	if short := 2*leadSamples - len(s.queue); !silent && short > 0 && (gap || !s.loud) {
		s.queue = append(s.queue, make([]byte, short)...)
		if gap {
			s.gaps++
		}
	}
	s.mu.Unlock()
	s.loud = !silent
	for len(data) > 0 {
		s.mu.Lock()
		n := max(0, min(len(data), 2*queueSamples-len(s.queue)))
		s.queue = append(s.queue, data[:n]...)
		s.mu.Unlock()
		data = data[n:]
		if len(data) > 0 && !s.wait() {
			break
		}
	}
	return nil
}

// Gaps is how often the queue ran empty in the middle of a sound, which is
// heard as a break.
func (s *Speaker) Gaps() int { return s.gaps }

// Read feeds the player, padding with silence when nothing is queued.
func (s *Speaker) Read(p []byte) (int, error) {
	s.mu.Lock()
	n := copy(p, s.queue)
	s.queue = s.queue[n:]
	s.mu.Unlock()
	clear(p[n:])
	select {
	case s.drained <- struct{}{}:
	default:
	}
	return len(p), nil
}

// wait blocks until the player takes samples, or gives up on a stalled one.
func (s *Speaker) wait() bool {
	select {
	case <-s.drained:
		return true
	case <-time.After(s.stall):
		s.fail(errors.New("the device stopped taking samples"))
		return false
	}
}

func (s *Speaker) fail(err error) {
	s.failed = true
	_, _ = fmt.Fprintf(s.warn, "go65: no sound: %v\n", err)
}

// Close plays what is queued and closes the device.
func (s *Speaker) Close() error {
	if s.device == nil {
		return nil
	}
	for !s.failed {
		s.mu.Lock()
		left := len(s.queue)
		s.mu.Unlock()
		if left == 0 || !s.wait() {
			break
		}
	}
	return s.device.Close()
}

type otoPlayer struct{ *oto.Player }

// Close lets the player's own buffer run out first.
func (p otoPlayer) Close() error {
	time.Sleep(closeWait)
	p.Pause()
	return p.Err()
}

func openOto(src io.Reader) (io.Closer, error) {
	ctx, ready, err := oto.NewContext(&oto.NewContextOptions{
		SampleRate: sound.Rate, ChannelCount: 1, Format: oto.FormatSignedInt16LE,
	})
	if err != nil {
		return nil, err
	}
	<-ready
	if err := ctx.Err(); err != nil {
		return nil, err
	}
	player := ctx.NewPlayer(src)
	player.SetBufferSize(2 * deviceBuffer)
	player.Play()
	return otoPlayer{player}, nil
}
