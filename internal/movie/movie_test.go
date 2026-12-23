package movie

import (
	"bytes"
	"encoding/json"
	"image"
	"image/color"
	"io"
	"os"
	"os/exec"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
)

// TestMain is also the fake ffmpeg: a child process of this test binary
// with GO65_FAKE_FFMPEG set to the directory it logs its runs in.
func TestMain(m *testing.M) {
	if dir := os.Getenv("GO65_FAKE_FFMPEG"); dir != "" {
		os.Exit(fakeFFmpeg(dir, os.Args[1:]))
	}
	os.Exit(m.Run())
}

func fakeFFmpeg(dir string, args []string) int {
	step := "encode"
	if strings.Contains(strings.Join(args, " "), "-c:a") {
		step = "mux"
	}
	log, _ := json.Marshal(args)
	_ = os.WriteFile(filepath.Join(dir, step+".json"), log, 0o644)
	if os.Getenv("GO65_FAKE_FAIL") == step {
		_, _ = os.Stderr.WriteString("Unknown encoder 'libx264'\n")
		return 1
	}
	out := args[len(args)-1]
	if step == "encode" {
		frames, _ := io.ReadAll(os.Stdin)
		_ = os.WriteFile(filepath.Join(dir, "frames"), frames, 0o644)
		_ = os.WriteFile(out, []byte("video"), 0o644)
		return 0
	}
	// The inputs still exist here; the recorder deletes them later.
	for i, arg := range args {
		if arg == "-i" {
			data, err := os.ReadFile(args[i+1])
			if err != nil {
				return 2
			}
			_ = os.WriteFile(filepath.Join(dir, filepath.Base(args[i+1])), data, 0o644)
		}
	}
	_ = os.WriteFile(out, []byte("movie"), 0o644)
	return 0
}

// useFake makes the recorder run this binary as ffmpeg and returns the log
// directory. fail names the step that exits with an error, if any.
func useFake(t *testing.T, fail string) string {
	t.Helper()
	dir := t.TempDir()
	t.Setenv("GO65_FAKE_FFMPEG", dir)
	t.Setenv("GO65_FAKE_FAIL", fail)
	orig := lookPath
	t.Cleanup(func() { lookPath = orig })
	lookPath = func(string) (string, error) { return os.Executable() }
	return dir
}

func fill(w, h int, c color.RGBA) *image.RGBA {
	img := image.NewRGBA(image.Rect(0, 0, w, h))
	for i := 0; i < len(img.Pix); i += 4 {
		copy(img.Pix[i:], []byte{c.R, c.G, c.B, c.A})
	}
	return img
}

var (
	red  = color.RGBA{R: 255, A: 255}
	blue = color.RGBA{B: 255, A: 255}
)

// middle is the red and blue of the middle pixel of each frame in b.
func middle(t *testing.T, b []byte) string {
	t.Helper()
	if len(b)%frameBytes != 0 {
		t.Fatalf("%d bytes is not whole frames", len(b))
	}
	var out strings.Builder
	for ; len(b) > 0; b = b[frameBytes:] {
		p := b[(Height/2*Width+Width/2)*4:]
		switch {
		case p[0] == 255:
			out.WriteByte('r')
		case p[2] == 255:
			out.WriteByte('b')
		default:
			out.WriteByte('.')
		}
	}
	return out.String()
}

func TestFramesFollowTheSamples(t *testing.T) {
	if SamplesPerFrame != 735 {
		t.Fatalf("%d samples a frame", SamplesPerFrame)
	}
	var out bytes.Buffer
	f := newFrames(&out)
	step := func(samples int, want string) {
		t.Helper()
		if err := f.advance(samples); err != nil {
			t.Fatal(err)
		}
		if got := middle(t, out.Bytes()); got != want {
			t.Fatalf("frames %q, want %q", got, want)
		}
	}
	step(0, "")
	step(1, ".") // the first frame starts with the first sample
	f.show(fill(Width, Height, red))
	step(734, ".") // the new picture waits for the next frame
	step(1, ".r")
	step(400, ".r")
	step(334, ".r")
	step(735*2, ".rrr") // the picture is held
	f.show(fill(Width, Height, blue))
	f.show(fill(Width, Height, red))
	step(1, ".rrrr") // only the last picture shown counts
}

func TestFinishFillsTheFrameAndAddsTheLastPicture(t *testing.T) {
	var out bytes.Buffer
	f := newFrames(&out)
	if err := f.advance(700); err != nil {
		t.Fatal(err)
	}
	f.show(fill(Width, Height, red))
	pad, err := f.finish()
	if err != nil {
		t.Fatal(err)
	}
	// Two frames of picture need two frames of samples.
	if got := middle(t, out.Bytes()); got != ".r" || pad != 35+735 {
		t.Fatalf("frames %q, pad %d", got, pad)
	}
	out.Reset()
	f = newFrames(&out)
	if pad, _ := f.finish(); pad != 735 || middle(t, out.Bytes()) != "." {
		t.Fatalf("empty run: pad %d, %d bytes", pad, out.Len())
	}
}

func TestTextPictureIsCentered(t *testing.T) {
	var out bytes.Buffer
	f := newFrames(&out)
	f.show(fill(640, 400, blue)) // must not show through the bars
	f.show(fill(640, 384, red))
	if err := f.advance(1); err != nil {
		t.Fatal(err)
	}
	row := func(y int) []byte { return out.Bytes()[y*Width*4 : (y+1)*Width*4] }
	black := bytes.Repeat([]byte{0, 0, 0, 255}, Width)
	full := bytes.Repeat([]byte{255, 0, 0, 255}, Width)
	for y, want := range map[int][]byte{0: black, 7: black, 8: full, 391: full, 392: black, 399: black} {
		if !bytes.Equal(row(y), want) {
			t.Errorf("row %d starts % x", y, row(y)[:8])
		}
	}
}

// record makes a movie of 1000 samples with a red screen.
func record(t *testing.T, path string) error {
	t.Helper()
	r, err := Create(path)
	if err != nil {
		t.Fatal(err)
	}
	r.Show(fill(Width, Height, red))
	if err := r.WriteSamples(make([]int16, 1000)); err != nil {
		t.Fatal(err)
	}
	return r.Close()
}

// onlyFiles fails unless dir holds exactly names.
func onlyFiles(t *testing.T, dir string, names ...string) {
	t.Helper()
	entries, err := os.ReadDir(dir)
	if err != nil {
		t.Fatal(err)
	}
	var got []string
	for _, e := range entries {
		got = append(got, e.Name())
	}
	if strings.Join(got, " ") != strings.Join(names, " ") {
		t.Fatalf("%v, want %v", got, names)
	}
}

func TestRecorderEncodesThenAddsTheSound(t *testing.T) {
	log := useFake(t, "")
	dir := t.TempDir()
	path := filepath.Join(dir, "a.mp4")
	if err := record(t, path); err != nil {
		t.Fatal(err)
	}
	if b, _ := os.ReadFile(path); string(b) != "movie" {
		t.Fatalf("%q", b)
	}
	onlyFiles(t, dir, "a.mp4")
	frames, _ := os.ReadFile(filepath.Join(log, "frames"))
	if got := middle(t, frames); got != "rrr" {
		t.Fatalf("frames %q", got)
	}
	video, _ := os.ReadFile(filepath.Join(log, "video.mp4"))
	wav, _ := os.ReadFile(filepath.Join(log, "sound.wav"))
	if string(video) != "video" || len(wav) != 44+2*3*SamplesPerFrame {
		t.Fatalf("video %q, %d bytes of sound", video, len(wav))
	}
	args, _ := os.ReadFile(filepath.Join(log, "encode.json"))
	for _, want := range []string{"640x400", "1280:800", "neighbor", "libx264", "yuv420p", `"60"`} {
		if !strings.Contains(string(args), want) {
			t.Errorf("encode args lack %s: %s", want, args)
		}
	}
}

func TestEncoderFailureKeepsTheOldFile(t *testing.T) {
	for _, step := range []string{"encode", "mux"} {
		useFake(t, step)
		dir := t.TempDir()
		path := filepath.Join(dir, "a.mp4")
		if err := os.WriteFile(path, []byte("old"), 0o644); err != nil {
			t.Fatal(err)
		}
		err := record(t, path)
		if err == nil || !strings.Contains(err.Error(), "Unknown encoder") {
			t.Fatalf("%s: %v", step, err)
		}
		if b, _ := os.ReadFile(path); string(b) != "old" {
			t.Fatalf("%s: %q", step, b)
		}
		onlyFiles(t, dir, "a.mp4")
	}
}

func TestCreateErrors(t *testing.T) {
	useFake(t, "")
	bad := filepath.Join(t.TempDir(), "none", "a.mp4")
	if _, err := Create(bad); err == nil || !strings.Contains(err.Error(), "none") {
		t.Fatalf("%v", err)
	}
	dir := t.TempDir()
	if _, err := Create(dir); err == nil || !strings.Contains(err.Error(), "directory") {
		t.Fatalf("%v", err)
	}
	lookPath = func(string) (string, error) { return "", exec.ErrNotFound }
	if _, err := Create(filepath.Join(dir, "a.mp4")); err == nil || !strings.Contains(err.Error(), "ffmpeg") {
		t.Fatalf("%v", err)
	}
	onlyFiles(t, dir)
	lookPath = func(string) (string, error) { return filepath.Join(dir, "gone"), nil }
	if _, err := Create(filepath.Join(dir, "a.mp4")); err == nil {
		t.Fatal("started a missing program")
	}
	onlyFiles(t, dir)
}

func TestAbortLeavesNothing(t *testing.T) {
	useFake(t, "")
	dir := t.TempDir()
	r, err := Create(filepath.Join(dir, "a.mp4"))
	if err != nil {
		t.Fatal(err)
	}
	r.Abort()
	onlyFiles(t, dir)
}

// The real encoder, where there is one. CI has none (ADR 0117).
func TestRealFFmpeg(t *testing.T) {
	probe, err := exec.LookPath("ffprobe")
	if err != nil {
		t.Skip("no ffprobe")
	}
	if _, err := exec.LookPath("ffmpeg"); err != nil {
		t.Skip("no ffmpeg")
	}
	path := filepath.Join(t.TempDir(), "a.mp4")
	r, err := Create(path)
	if err != nil {
		t.Fatal(err)
	}
	r.Show(fill(640, 384, red))
	if err := r.WriteSamples(make([]int16, 2*sound.Rate)); err != nil {
		t.Fatal(err)
	}
	if err := r.Close(); err != nil {
		t.Fatal(err)
	}
	out, err := exec.Command(probe, "-v", "error", "-count_frames", "-of", "csv=p=0",
		"-show_entries", "stream=codec_name,width,height,r_frame_rate,nb_read_frames", path).Output()
	if err != nil {
		t.Fatal(err)
	}
	if got := string(out); !strings.Contains(got, "h264,1280,800,60/1,121\n") || !strings.Contains(got, "aac") {
		t.Fatalf("%q", got)
	}
}
