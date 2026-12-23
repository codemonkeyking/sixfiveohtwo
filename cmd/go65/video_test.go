package main

import (
	"bytes"
	"errors"
	"image"
	"image/color"
	"io"
	"os"
	"path/filepath"
	"reflect"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/movie"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

// shown is a picture's corner pixel, its height, and when it came.
type shown struct {
	at     int // samples before it
	corner color.RGBA
	height int
}

type fakeMovie struct {
	samples  []int16
	shows    []shown
	closed   int
	aborted  int
	closeErr error
}

func (f *fakeMovie) WriteSamples(s []int16) error {
	f.samples = append(f.samples, s...)
	return nil
}

func (f *fakeMovie) Show(img *image.RGBA) {
	f.shows = append(f.shows, shown{len(f.samples), img.RGBAAt(0, 0), img.Bounds().Dy()})
}

func (f *fakeMovie) Close() error { f.closed++; return f.closeErr }
func (f *fakeMovie) Abort()       { f.aborted++ }

// useMovie replaces the recorder.
func useMovie(t *testing.T) *fakeMovie {
	t.Helper()
	orig := createMovie
	t.Cleanup(func() { createMovie = orig })
	f := &fakeMovie{}
	createMovie = func(string) (movieOutput, error) { return f, nil }
	return f
}

// bitmapAndTone waits a second of 60 Hz ticks, then in one tick goes to
// bitmap mode, starts a tone and presents the frame, and naps ten more ticks.
const bitmapAndTone = `* = $A000
  LDA #$9A
  STA $0892
  LDA #$42
  STA $0893
  LDA #1
  STA $0890
  LDX #60
  JSR nap
  LDA #200
  STA $0902
  LDA #1
  STA $28
  LDA #$41
  STA $0900
  BRK
  LDX #10
  JSR nap
  RTS
nap:
  STA $0896
  STA $0891
  DEX
  BNE nap
  RTS
`

func firstLoud(s []int16) int {
	for i, v := range s {
		if v != 0 {
			return i
		}
	}
	return -1
}

func TestVideoOfAFileRunKeepsPictureAndSoundInStep(t *testing.T) {
	var runs []*fakeMovie
	src := asmFile(t, bitmapAndTone)
	for range 2 {
		headlessSeams(t, false)
		_, made := useSpeaker(t)
		f := useMovie(t)
		l := launch{headless: true, video: "a.mp4", files: []string{src}}
		if err := startLaunch(strings.NewReader(""), io.Discard, false, l); err != nil {
			t.Fatal(err)
		}
		if f.closed != 1 || f.aborted != 0 || *made != 0 {
			t.Fatalf("closed %d, aborted %d, speakers %d", f.closed, f.aborted, *made)
		}
		runs = append(runs, f)
	}
	f := runs[0]
	picture := -1
	for _, s := range f.shows {
		if s.height == 400 {
			picture = s.at
			break
		}
	}
	tone := firstLoud(f.samples)
	if tone < sound.Rate*98/100 || tone > sound.Rate*102/100 {
		t.Fatalf("tone at sample %d", tone)
	}
	if gap := picture - tone; picture < 0 || gap < -movie.SamplesPerFrame || gap > movie.SamplesPerFrame {
		t.Fatalf("picture at %d, tone at %d", picture, tone)
	}
	if !reflect.DeepEqual(runs[0], runs[1]) {
		t.Fatal("not repeatable")
	}
}

func TestVideoOfASession(t *testing.T) {
	headlessSeams(t, false)
	f := useMovie(t)
	root := t.TempDir()
	testroot.Install(t, root)
	if err := os.WriteFile(filepath.Join(root, "p.asm"), []byte(bitmapAndTone), 0o644); err != nil {
		t.Fatal(err)
	}
	wav := filepath.Join(t.TempDir(), "a.wav")
	l := launch{headless: true, root: root, video: "a.mp4", wav: wav, cycles: 10_000_000}
	if err := startMounted(strings.NewReader("./p.asm\n"), io.Discard, false, l); err != nil {
		t.Fatal(err)
	}
	var heights []int
	for _, s := range f.shows {
		if n := len(heights); n == 0 || heights[n-1] != s.height {
			heights = append(heights, s.height)
		}
	}
	// The shell goes back to text when the program returns.
	if !reflect.DeepEqual(heights, []int{384, 400, 384}) || f.closed != 1 {
		t.Fatalf("heights %v, closed %d", heights, f.closed)
	}
	if !reflect.DeepEqual(readWAV(t, wav), f.samples) {
		t.Fatal("-wav and -video have different samples")
	}
}

func TestVideoOfWindowRuns(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	for name, l := range map[string]launch{
		"file":  {files: []string{asmFile(t, bitmapAndTone)}},
		"shell": {root: root},
	} {
		headlessSeams(t, false)
		spk, _ := useSpeaker(t)
		f := useMovie(t)
		fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, 8)}
		useWindow(t, fw)
		l.video = "a.mp4"
		var err error
		if l.root != "" {
			for _, k := range []byte("exit\r") {
				fw.keys <- k
			}
			err = startMounted(strings.NewReader(""), io.Discard, true, l)
		} else {
			err = startLaunch(strings.NewReader(""), io.Discard, true, l)
		}
		if err != nil {
			t.Fatal(name, err)
		}
		if f.closed != 1 || len(f.shows) < 2 || l.root != "" && len(fw.pages) == 0 || !reflect.DeepEqual(spk.samples, f.samples) {
			t.Fatalf("%s: closed %d, %d shows, %d paints", name, f.closed, len(f.shows), len(fw.pages))
		}
	}
}

// A tight frame loop that draws nothing must not redraw the picture.
func TestVideoRedrawsOnlyChanges(t *testing.T) {
	headlessSeams(t, false)
	f := useMovie(t)
	src := asmFile(t, "* = $A000\nlp:\n  BRK\n  JMP lp\n")
	if err := run([]string{"-headless", "-cycles", "500000", "-video", "a.mp4", src}); err != nil {
		t.Fatal(err)
	}
	// The first screen and the last.
	if len(f.shows) != 2 {
		t.Fatalf("%d shows", len(f.shows))
	}
}

// Memory-manager writes change the picture without a processor store to it.
func TestVideoSeesMemoryManagerWrites(t *testing.T) {
	headlessSeams(t, false)
	f := useMovie(t)
	src := asmFile(t, "* = $A000\n  BRK\n  LDA #$17\n  STA $26\n  JSR $FFE7\n  BRK\n  RTS\n")
	if err := run([]string{"-headless", "-video", "a.mp4", src}); err != nil {
		t.Fatal(err)
	}
	if len(f.shows) != 3 {
		t.Fatalf("%d shows", len(f.shows))
	}
}

func TestVideoErrors(t *testing.T) {
	headlessSeams(t, false)
	orig := createMovie
	t.Cleanup(func() { createMovie = orig })
	createMovie = func(string) (movieOutput, error) { return nil, errors.New("needs ffmpeg") }
	wav := filepath.Join(t.TempDir(), "a.wav")
	err := run([]string{"-headless", "-video", "a.mp4", "-wav", wav, asmFile(t, toneThenReturn)})
	if err == nil || !strings.Contains(err.Error(), "-video") || !strings.Contains(err.Error(), "ffmpeg") {
		t.Fatalf("%v", err)
	}
	if _, err := os.Stat(wav); err == nil {
		t.Fatal("the run went on")
	}

	f := useMovie(t)
	f.closeErr = errors.New("disk full")
	err = run([]string{"-headless", "-video", "a.mp4", asmFile(t, "  RTS\n")})
	if err == nil || !strings.Contains(err.Error(), "-video: disk full") {
		t.Fatalf("%v", err)
	}

	// The program's own error comes first, and the video is still finished.
	f = useMovie(t)
	f.closeErr = errors.New("disk full")
	err = run([]string{"-headless", "-video", "a.mp4", asmFile(t, "* = $A000\n  LDA #1\n  STA $93\n  JMP $f7f0\n")})
	if err == nil || !strings.Contains(err.Error(), "program stopped") || f.closed != 1 {
		t.Fatalf("%v, closed %d", err, f.closed)
	}

	// Nothing ran, so there is nothing to keep.
	for _, args := range [][]string{
		{asmFile(t, "ZZZ\n")},
		{"-wav", filepath.Join(t.TempDir(), "no", "a.wav"), asmFile(t, "  RTS\n")},
		{"-hz", "-5", asmFile(t, "  RTS\n")},
	} {
		f = useMovie(t)
		if err := run(append([]string{"-headless", "-video", "a.mp4"}, args...)); err == nil || f.closed != 0 || len(f.shows) != 0 {
			t.Fatalf("%v: %v, %+v", args, err, f)
		}
		if made := args[0] != "-hz"; made && f.aborted != 1 {
			t.Fatalf("%v: aborted %d", args, f.aborted)
		}
	}
	var out bytes.Buffer
	if _, help, _ := parseArgs([]string{"-h"}, &out); !help || !strings.Contains(out.String(), "-video file.mp4") {
		t.Fatalf("%q", out.String())
	}
}

func TestHeadlessVideoIsNotPaced(t *testing.T) {
	for _, tc := range []struct {
		name   string
		video  string
		tty    bool
		window bool
		paced  bool
	}{
		{name: "headless video", video: "a.mp4"},
		{name: "headless video from a terminal", video: "a.mp4", tty: true, paced: true},
		{name: "headless", paced: true},
		{name: "window video", video: "a.mp4", window: true, paced: true},
	} {
		headlessSeams(t, false)
		useSpeaker(t)
		useMovie(t)
		slept := false
		orig := newClock
		t.Cleanup(func() { newClock = orig })
		newClock = func() *clock.Clock {
			return &clock.Clock{Hz: clock.DefaultHz, Sleep: func(time.Duration) { slept = true }}
		}
		if tc.window {
			useWindow(t, &fakeWindow{ready: make(chan struct{}), done: make(chan struct{})})
		}
		l := launch{headless: !tc.window, video: tc.video, files: []string{asmFile(t, bitmapAndTone)}}
		if err := startLaunch(strings.NewReader(""), io.Discard, tc.tty, l); err != nil {
			t.Fatal(tc.name, err)
		}
		if slept != tc.paced {
			t.Errorf("%s: slept %v", tc.name, slept)
		}
	}
}
