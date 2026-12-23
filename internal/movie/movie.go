package movie

import (
	"bytes"
	"errors"
	"fmt"
	"image"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strconv"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

var lookPath = exec.LookPath

// Recorder is a sound.Output that writes a movie of the run. It works in a
// temporary directory beside the movie, which Close or Abort removes.
type Recorder struct {
	path   string
	dir    string
	ffmpeg string
	encode *exec.Cmd
	stderr bytes.Buffer
	pipe   io.WriteCloser
	frames *frames
	wav    *sound.WAV
	err    error // the first failure, which Close reports
}

// Create starts recording to path. It fails when ffmpeg is not installed or
// path's directory cannot be written.
func Create(path string) (*Recorder, error) {
	ffmpeg, err := lookPath("ffmpeg")
	if err != nil {
		return nil, fmt.Errorf("needs ffmpeg: %w", err)
	}
	if info, err := os.Stat(path); err == nil && info.IsDir() {
		return nil, fmt.Errorf("%s is a directory", path)
	}
	dir, err := os.MkdirTemp(filepath.Dir(path), ".go65-video-")
	if err != nil {
		return nil, err
	}
	r := &Recorder{path: path, dir: dir, ffmpeg: ffmpeg}
	if err := r.start(); err != nil {
		r.Abort()
		return nil, err
	}
	return r, nil
}

func (r *Recorder) videoPath() string { return filepath.Join(r.dir, "video.mp4") }
func (r *Recorder) soundPath() string { return filepath.Join(r.dir, "sound.wav") }

// start opens the sound file and the ffmpeg that takes the frames.
func (r *Recorder) start() error {
	wav, err := sound.CreateWAV(r.soundPath())
	if err != nil {
		return err
	}
	r.wav = wav
	cmd := exec.Command(r.ffmpeg, "-v", "error", "-y",
		"-f", "rawvideo", "-pix_fmt", "rgba", "-s", fmt.Sprintf("%dx%d", Width, Height),
		"-r", strconv.Itoa(Rate), "-i", "-",
		"-vf", fmt.Sprintf("scale=%d:%d:flags=neighbor:out_color_matrix=bt709", 2*Width, 2*Height),
		"-c:v", "libx264", "-pix_fmt", "yuv420p",
		"-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709",
		r.videoPath())
	cmd.Stderr = &r.stderr
	// Ctrl+C in the terminal stops a program in the shell, not the encoder.
	cmd.SysProcAttr = ownGroup()
	pipe, err := cmd.StdinPipe()
	if err != nil {
		return err
	}
	if err := cmd.Start(); err != nil {
		return err
	}
	r.encode, r.pipe, r.frames = cmd, pipe, newFrames(pipe)
	return nil
}

// Show holds img as the picture for the frames to come.
func (r *Recorder) Show(img *image.RGBA) { r.frames.show(img) }

// WriteSamples records samples and the frames that start in them. A failure
// ends the recording but not the run: Close reports it.
func (r *Recorder) WriteSamples(samples []int16) error {
	if r.err == nil {
		r.err = r.wav.WriteSamples(samples)
	}
	if r.err == nil {
		r.err = r.frames.advance(len(samples))
	}
	return nil
}

// Close finishes the movie and puts it in place of any file at the path. A
// recording that failed leaves that file alone.
func (r *Recorder) Close() error {
	defer func() { _ = os.RemoveAll(r.dir) }()
	if r.err == nil {
		var pad int
		if pad, r.err = r.frames.finish(); r.err == nil {
			r.err = r.wav.WriteSamples(make([]int16, pad))
		}
	}
	if err := r.wav.Close(); r.err == nil {
		r.err = err
	}
	_ = r.pipe.Close()
	// The encoder's own message says more than the broken pipe it left.
	if err := r.encode.Wait(); err != nil {
		return message(err, &r.stderr)
	}
	if r.err != nil {
		return r.err
	}
	joined := filepath.Join(r.dir, "movie.mp4")
	if err := r.join(joined); err != nil {
		return err
	}
	return os.Rename(joined, r.path)
}

// join puts the picture and the sound in one file.
func (r *Recorder) join(path string) error {
	var stderr bytes.Buffer
	cmd := exec.Command(r.ffmpeg, "-v", "error", "-y", "-nostdin",
		"-i", r.videoPath(), "-i", r.soundPath(),
		"-map", "0:v", "-map", "1:a", "-c:v", "copy", "-c:a", "aac",
		"-movflags", "+faststart", path)
	cmd.Stderr = &stderr
	cmd.SysProcAttr = ownGroup()
	if err := cmd.Run(); err != nil {
		return message(err, &stderr)
	}
	return nil
}

// Abort drops the recording.
func (r *Recorder) Abort() {
	if r.encode != nil {
		_ = r.pipe.Close()
		_ = r.encode.Process.Kill()
		_ = r.encode.Wait()
	}
	if r.wav != nil {
		_ = r.wav.Close()
	}
	_ = os.RemoveAll(r.dir)
}

func message(err error, stderr *bytes.Buffer) error {
	if text := strings.TrimSpace(stderr.String()); text != "" {
		return errors.New("ffmpeg: " + text)
	}
	return fmt.Errorf("ffmpeg: %w", err)
}
