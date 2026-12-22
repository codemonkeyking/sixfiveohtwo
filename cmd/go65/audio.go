package main

import (
	"fmt"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound/speaker"
)

type speakerOutput interface {
	sound.Output
	io.Closer
}

var openSpeaker = func() speakerOutput { return speaker.New(stderr) }

// audio is where a run's sound goes (ADR 0114). A nil audio is a run that
// nobody hears or records, and its methods do nothing.
type audio struct {
	renderer *sound.Renderer
	wav      *sound.WAV
	speaker  speakerOutput
}

// createWAV opens the -wav file, or nothing without the flag.
func createWAV(path string) (*sound.WAV, error) {
	if path == "" {
		return nil, nil
	}
	w, err := sound.CreateWAV(path)
	if err != nil {
		return nil, fmt.Errorf("-wav: %w", err)
	}
	return w, nil
}

// listen connects m's sound to the -wav file and, for a window run, the
// host's speaker.
func listen(m *computer.Computer, hz int, wav *sound.WAV, window bool) *audio {
	a := &audio{wav: wav}
	var outputs []sound.Output
	if wav != nil {
		outputs = append(outputs, wav)
	}
	if window {
		a.speaker = openSpeaker()
		outputs = append(outputs, a.speaker)
	}
	if len(outputs) == 0 {
		return nil
	}
	a.renderer = sound.NewRenderer(hz, m.CPU.Cycles, outputs...)
	m.SetSound(a.renderer)
	return a
}

func (a *audio) advance(cycles uint64) {
	if a != nil {
		a.renderer.Advance(cycles)
	}
}

func (a *audio) rebase(cycles uint64) {
	if a != nil {
		a.renderer.Rebase(cycles)
	}
}

// close renders the rest of the run and finishes the outputs.
func (a *audio) close(cycles uint64) error {
	if a == nil {
		return nil
	}
	a.renderer.Advance(cycles)
	err := a.renderer.Err()
	if a.speaker != nil {
		if cerr := a.speaker.Close(); err == nil {
			err = cerr
		}
	}
	if a.wav != nil {
		if cerr := a.wav.Close(); err == nil {
			err = cerr
		}
		if err != nil {
			return fmt.Errorf("-wav: %w", err)
		}
	}
	return err
}
