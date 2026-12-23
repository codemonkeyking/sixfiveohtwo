package main

import (
	"fmt"
	"image"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/movie"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound/speaker"
)

type speakerOutput interface {
	sound.Output
	io.Closer
}

var openSpeaker = func() speakerOutput { return speaker.New(stderr) }

// movieOutput records a run's sound with its picture (ADR 0117).
type movieOutput interface {
	sound.Output
	io.Closer
	Show(*image.RGBA)
	Abort()
}

var createMovie = func(path string) (movieOutput, error) { return movie.Create(path) }

// audio is where a run's sound goes (ADR 0114), and its picture when it is
// recorded. A nil audio is a run that nobody hears or records, and its
// methods do nothing.
type audio struct {
	renderer *sound.Renderer
	wav      *sound.WAV
	speaker  speakerOutput
	movie    movieOutput
	picture  func() *image.RGBA
	changed  func() bool // whether the picture is new since the last call
}

// recording is the files a run writes as it goes.
type recording struct {
	wav   *sound.WAV
	movie movieOutput
}

// record opens the -video and -wav files.
func (l launch) record() (recording, error) {
	var rec recording
	if l.video != "" {
		m, err := createMovie(l.video)
		if err != nil {
			return rec, fmt.Errorf("-video: %w", err)
		}
		rec.movie = m
	}
	wav, err := createWAV(l.wav)
	if err != nil {
		rec.abort()
		return rec, err
	}
	rec.wav = wav
	return rec, nil
}

// abort drops the video of a run that never started.
func (r recording) abort() {
	if r.movie != nil {
		r.movie.Abort()
	}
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

// listen connects m's sound to the recorded files and, for a window run, the
// host's speaker. Call it after newScreen, which takes m.OnVideo.
func listen(m *computer.Computer, hz int, rec recording, window bool) *audio {
	a := &audio{wav: rec.wav, movie: rec.movie}
	var outputs []sound.Output
	if a.wav != nil {
		outputs = append(outputs, a.wav)
	}
	if a.movie != nil {
		outputs = append(outputs, a.movie)
		a.picture = func() *image.RGBA { return picture(m) }
		a.changed = watchPicture(m)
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

// watchPicture reports whether the picture changed since it was last asked.
func watchPicture(m *computer.Computer) func() bool {
	dirty := true
	onStore, onVideo := m.CPU.OnStore, m.OnVideo
	m.CPU.OnStore = func(addr uint16, value byte) {
		if onStore != nil {
			onStore(addr, value)
		}
		if m.VideoStore(addr) {
			dirty = true
		}
	}
	m.OnVideo = func() {
		if onVideo != nil {
			onVideo()
		}
		dirty = true
	}
	return func() bool {
		was := dirty
		dirty = false
		return was
	}
}

// present records the screen as it is at cycles.
func (a *audio) present(cycles uint64) {
	if a == nil {
		return
	}
	a.renderer.Advance(cycles)
	if a.movie != nil && a.changed() {
		a.movie.Show(a.picture())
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
			err = fmt.Errorf("-wav: %w", err)
		}
	}
	if a.movie != nil {
		a.movie.Show(a.picture())
		if cerr := a.movie.Close(); cerr != nil && err == nil {
			err = fmt.Errorf("-video: %w", cerr)
		}
	}
	return err
}
