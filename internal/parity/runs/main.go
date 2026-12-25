// Command runs is the part of `make parity` that compares the programs
// themselves (ADR 0139). It starts both with the same arguments, input and
// files, and compares all they leave: exit code, output, error text, and files.
//
//	runs [-v] [-run name] [-cc toolchain] GO RUST
//
// Run it at the root of the repository. It is also the ffmpeg of the runs: it
// logs what it gets when it is started by that name.
package main

import (
	"bytes"
	"cmp"
	"context"
	"errors"
	"flag"
	"fmt"
	"image"
	"image/color"
	"image/png"
	"io"
	"io/fs"
	"os"
	"os/exec"
	"path/filepath"
	"regexp"
	"runtime"
	"slices"
	"strings"
	"sync"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/parity/trace"
)

const (
	timeout    = time.Minute
	frameBytes = 640 * 400 * 4
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func sum(b []byte) string { return fmt.Sprintf("%d:%016X", len(b), trace.Digest(trace.Basis, b)) }

// tempName is what both programs call the directory beside a video.
var tempName = regexp.MustCompile(`\.go65-video-[0-9-]*`)

// ffmpeg logs its arguments and what it reads into log/ of the working
// directory.
func ffmpeg(args []string) {
	var log strings.Builder
	fmt.Fprintf(&log, "%s\n", tempName.ReplaceAllString(strings.Join(args, " "), "TEMP"))
	name := "mux"
	if slices.Contains(args, "rawvideo") {
		name = "encode"
		frame, frames := make([]byte, frameBytes), 0
		for {
			n, err := io.ReadFull(os.Stdin, frame)
			if n > 0 {
				fmt.Fprintln(&log, sum(frame[:n]))
			}
			if err != nil {
				break
			}
			frames++
		}
		// A recording that is given up kills its ffmpeg, which may or may not
		// have come this far.
		if frames == 0 {
			return
		}
	} else {
		for i, arg := range args[:len(args)-1] {
			if arg == "-i" {
				body, err := os.ReadFile(args[i+1])
				check(err)
				fmt.Fprintln(&log, sum(body))
			}
		}
	}
	check(os.WriteFile(filepath.Join("log", name+".log"), []byte(log.String()), 0o644))
	check(os.WriteFile(args[len(args)-1], []byte(name), 0o644))
}

// a run is one start of the program. Its directory has the examples, the
// files, and log/.
type run struct {
	name  string
	args  []string
	input string
	null  bool // the input is /dev/null, a character device
	files map[string]string
	env   []string
	path  string // the directory of PATH, instead of bin
}

// side is a program, and where its runs are.
type side struct{ name, program, dir string }

// tools are what the programs use. The directories of PATH are in path.
type tools struct{ include, cc65, path string }

var old = time.Unix(1_700_000_000, 0)

func write(path string, body []byte) {
	check(os.MkdirAll(filepath.Dir(path), 0o755))
	check(os.WriteFile(path, body, 0o644))
	check(os.Chtimes(path, old, old))
}

// start runs the program in a directory of its own, and gives a line for each
// thing it left.
func (s side) start(r run, t tools, examples map[string][]byte) []string {
	dir := filepath.Join(s.dir, strings.NewReplacer("/", "_", " ", "_").Replace(r.name))
	check(os.MkdirAll(filepath.Join(dir, "log"), 0o755))
	defer func() { _ = os.RemoveAll(dir) }()
	for name, body := range examples {
		write(filepath.Join(dir, name), body)
	}
	for name, body := range r.files {
		write(filepath.Join(dir, name), []byte(body))
	}
	ctx, cancel := context.WithTimeout(context.Background(), timeout)
	defer cancel()
	cmd := exec.CommandContext(ctx, s.program, r.args...)
	cmd.Dir = dir
	cmd.Env = append([]string{
		"PATH=" + filepath.Join(t.path, cmp.Or(r.path, "bin")), "HOME=" + dir, "TMPDIR=" + os.TempDir(), "GO65_CACHE=" + filepath.Join(s.dir, "cache"),
		"GO65_INCLUDE=" + t.include, "GO65_CC65=" + t.cc65,
		"LANG=C.UTF-8", // the window library of the Go program asks for it on Linux
	}, r.env...)
	var out, stderr bytes.Buffer
	cmd.Stdout, cmd.Stderr = &out, &stderr
	if !r.null {
		cmd.Stdin = strings.NewReader(r.input)
	}
	err := cmd.Run()
	var exit *exec.ExitError
	if err != nil && !errors.As(err, &exit) {
		check(err)
	}
	if ctx.Err() != nil {
		return []string{s.name + " does not end"}
	}
	hide := func(b []byte) string {
		return tempName.ReplaceAllString(strings.ReplaceAll(string(b), dir, "DIR"), "TEMP")
	}
	lines := []string{fmt.Sprintf("exit %s", cmd.ProcessState)}
	for _, l := range strings.Split(hide(out.Bytes()), "\n") {
		lines = append(lines, fmt.Sprintf("output %q", l))
	}
	for _, l := range strings.Split(hide(stderr.Bytes()), "\n") {
		lines = append(lines, fmt.Sprintf("error %q", l))
	}
	check(filepath.WalkDir(dir, func(path string, d fs.DirEntry, err error) error {
		if err != nil {
			return err
		}
		name, err := filepath.Rel(dir, path)
		if err != nil || d.IsDir() {
			lines = append(lines, "directory "+tempName.ReplaceAllString(name, "TEMP"))
			return err
		}
		body, err := os.ReadFile(path)
		if err != nil {
			return err
		}
		switch filepath.Ext(name) {
		case ".png":
			lines = append(lines, name+": "+pixels(body))
		case ".log":
			for i, l := range strings.Split(string(body), "\n") {
				lines = append(lines, fmt.Sprintf("%s line %d: %s", name, i+1, l))
			}
		default:
			lines = append(lines, name+": "+sum(body))
		}
		return nil
	}))
	return lines
}

// pixels is the size and a digest of the colors of a PNG file.
func pixels(file []byte) string {
	img, err := png.Decode(bytes.NewReader(file))
	if err != nil {
		return err.Error()
	}
	b := img.Bounds()
	straight := image.NewNRGBA(b)
	for y := b.Min.Y; y < b.Max.Y; y++ {
		for x := b.Min.X; x < b.Max.X; x++ {
			straight.SetNRGBA(x, y, color.NRGBAModel.Convert(img.At(x, y)).(color.NRGBA))
		}
	}
	return fmt.Sprintf("%dx%d %s", b.Dx(), b.Dy(), sum(straight.Pix))
}

// fast keeps a run from being paced.
var fast = []string{"-headless", "-hz", "1000000000"}

// recorded has all recordings; one of piped input is not paced.
var recorded = []string{"-headless", "-video", "a.mp4", "-wav", "a.wav", "-screenshot", "a.png"}

func with(first []string, more ...string) []string { return append(slices.Clone(first), more...) }

// tone leaves a tone on for a tenth of a second.
const tone = "* = $0A00\n  LDA #$15\n  STA $0902\n  LDA #$09\n  STA $0903\n  LDA #$41\n  STA $0900\n  LDA #6\n  JSR $FCA8\n"

// seeThrough gives palette entries 1 and 0 an alpha, and prints in them.
const seeThrough = `* = $0A00
  LDA #$0E
  STA $26
  LDX #0
  JSR set
  LDX #14
  JSR set
  LDA #$41
  JSR $FFD2
  RTS
set:
  LDA #<rgba
  STA $0A
  LDA #>rgba
  STA $0B
  JSR $FFDE
  INC rgba+3
  RTS
rgba:
  .byte 200, 101, 7, 127
`

// wave is a WAV file of 8-bit mono sound.
func wave() string {
	var data []byte
	for i := range 4000 {
		data = append(data, byte(i*i>>6))
	}
	size := func(n int) string { return string([]byte{byte(n), byte(n >> 8), 0, 0}) }
	return "RIFF" + size(36+len(data)) + "WAVEfmt " + size(16) + "\x01\x00\x01\x00" + size(11025) + size(11025) +
		"\x01\x00\x08\x00data" + size(len(data)) + string(data)
}

func cases(cc bool) []run {
	var runs []run
	add := func(name, input string, args ...string) *run {
		runs = append(runs, run{name: name, input: input, args: args})
		return &runs[len(runs)-1]
	}
	examples, err := filepath.Glob("examples/*.asm")
	check(err)
	for _, path := range examples {
		cycles := "2500000"
		if path == "examples/wheel.asm" {
			cycles = "100000" // it shows a new picture every 150 cycles
		}
		add("record "+path, "5 1q", with(recorded, "-cycles", cycles, path)...)
		add("page of "+path, "5 1q", with(fast, "-cycles", "20000000", path)...)
	}

	one := func(name, source string, args ...string) *run {
		r := add(name, "ab\nc", append(args, "p.asm")...)
		r.files = map[string]string{"p.asm": source}
		return r
	}
	one("colors with alpha", seeThrough, recorded...)
	one("tone left on", tone+"  RTS\n", recorded...)
	one("program without a window", tone+"  RTS\n").env = []string{"GO65_NO_WINDOW=1"}
	one("input from a device", tone+"  RTS\n", recorded...).null = true
	one("keys until the end", "* = $0A00\nlp:\n  JSR $FD0C\n  JSR $FFD2\n  JMP lp\n", recorded...)
	// A run with sound has no limit.
	one("limit", "* = $0A00\nlp:\n  JMP lp\n", with(fast, "-screenshot", "a.png")...)
	one("host request", "* = $0A00\n  LDA #1\n  STA $93\n  JMP $F7F0\n", recorded...)
	one("unknown opcode", "* = $0A00\n  .byte $02\n", recorded...)
	one("bad source", "* = $0A00\n  ZZZ\n", recorded...)
	one("writes firmware", "* = $CFFF\n  .byte 1, 2\n", recorded...)
	one("no ffmpeg", tone, recorded...).path = "none"
	one("wav nowhere", tone+"  RTS\n", "-headless", "-video", "a.mp4", "-wav", "no/a.wav")
	one("video nowhere", tone+"  RTS\n", "-headless", "-video", "no/a.mp4", "-wav", "a.wav")
	one("video is a directory", tone+"  RTS\n", "-headless", "-video", "log")
	one("screenshot nowhere", tone+"  RTS\n", "-headless", "-screenshot", "no/a.png")

	for _, args := range [][]string{
		{"-h"}, {"-headless", "--help", "x"}, {"-nope"}, {"--nope=1"}, {"---hz"}, {"-=1"}, {"-hz"}, {"-hz", "x"},
		{"-hz", "0x"}, {"-hz", "1__0"}, {"-hz", "9999999999999999999"}, {"-hz", "-5", "-headless"}, {"-headless=2"},
		{"-build", "gcc"}, {"-cycles", "0", "p.asm"}, {"-cycles", "5"}, {"-root", "x", "p.asm"}, {"-headless", "none.asm"},
		{"-headless", "-root", "none"}, {"-headless", "-root", "p.asm"}, {"-headless", "log"},
	} {
		one("options "+strings.Join(args, " "), "", args...).args = args
	}

	add("monitor", "A00: A9 41 20 D2 FF 60\nA00L\nA00G\nR\nA00.A0F\nX\n", recorded...)
	add("monitor without a beep", "0900\n", with(recorded, "-nobeep")...)
	add("monitor on a device", "", fast...).null = true
	add("monitor without input", "", recorded...)

	shell := func(name, input string, args ...string) *run {
		r := add("shell "+name, input, append(args, "-root", "examples")...)
		r.files = map[string]string{
			"examples/a.txt": "one\ntwo\n", "examples/a.wav": wave(), "examples/bin/tone.asm": tone + "  RTS\n",
			"examples/crash.asm": tone + "  .byte $02\n", "examples/spin.asm": "* = $0A00\nlp:\n  JMP lp\n",
		}
		return r
	}
	shell("files", "ls\ncat a.txt | cat > b.txt\nmkdir d\nmv b.txt d/c\ncd d\npwd\ncat c\nnone\nexit\n", recorded...)
	shell("programs", "tone\n./crash.asm\n./hello-world.asm\necho *.txt\nmon\nA00.A0F\nX\ntone\nexit\n", recorded...)
	shell("play", "play a.wav\n", with(recorded, "-cycles", "1500000")...)
	shell("endless", "./spin.asm\n", with(recorded, "-cycles", "2000000")...)
	shell("orbits", "./orbits.asm\n", with(recorded, "-cycles", "3000000")...)
	shell("vi", "vi a.txt\nOzero\x1b:wq\ncat a.txt\nexit\n", with(fast, "-screenshot", "a.png")...)
	shell("on a device", "", fast...).null = true
	shell("no toolchain", "./hello.c\nexit\n", with(fast, "-cc65", "none")...)
	if cc {
		shell("C", "./hello.c\n./hello.c\nexit\n", recorded...)
		shell("native", "./hello-world.asm\nexit\n", with(fast, "-build", "native")...)
	}
	return runs
}

// differ compares a run, and gives the first difference or nothing.
func differ(r run, t tools, examples map[string][]byte, sides [2]side) string {
	var lines [2][]string
	var both sync.WaitGroup
	for i, s := range sides {
		both.Go(func() { lines[i] = s.start(r, t, examples) })
	}
	both.Wait()
	for i := range max(len(lines[0]), len(lines[1])) {
		var at [2]string
		for j := range at {
			at[j] = "nothing"
			if i < len(lines[j]) {
				at[j] = lines[j][i]
			}
		}
		if at[0] != at[1] || strings.HasSuffix(at[0], "does not end") {
			return fmt.Sprintf("  Go:   %s\n  Rust: %s", at[0], at[1])
		}
	}
	return ""
}

func main() {
	if filepath.Base(os.Args[0]) == "ffmpeg" {
		ffmpeg(os.Args[1:])
		return
	}
	only := flag.String("run", "", "compare only the run of this name")
	cc65 := flag.String("cc", "", "cc65 toolchain, for C programs")
	verbose := flag.Bool("v", false, "print the time of each run")
	flag.Parse()
	if flag.NArg() != 2 {
		fmt.Fprintln(os.Stderr, "usage: runs [-v] [-run name] [-cc toolchain] GO RUST")
		os.Exit(2)
	}
	os.Exit(compare(*only, *cc65, *verbose, flag.Arg(0), flag.Arg(1)))
}

func compare(only, cc65 string, verbose bool, golang, rust string) int {
	work, err := os.MkdirTemp("", "go65-runs-")
	check(err)
	defer func() { _ = os.RemoveAll(work) }()
	abs := func(path string) string {
		path, err := filepath.Abs(path)
		check(err)
		return path
	}
	self, err := os.Executable()
	check(err)
	t := tools{include: abs("include"), cc65: abs(cc65), path: work}
	for _, dir := range []string{"bin", "none"} {
		check(os.Mkdir(filepath.Join(work, dir), 0o755))
		// The window library asks this program for the language on a Mac.
		check(os.Symlink("/usr/bin/defaults", filepath.Join(work, dir, "defaults")))
	}
	check(os.Symlink(self, filepath.Join(work, "bin", "ffmpeg")))
	// Directories of the same length, so that no path fits in one only.
	sides := [2]side{{"Go", abs(golang), filepath.Join(work, "go")}, {"Rust", abs(rust), filepath.Join(work, "rs")}}

	examples := map[string][]byte{}
	tracked, err := exec.Command("git", "ls-files", "-z", "examples", "include").Output()
	check(err)
	for _, name := range strings.Split(strings.Trim(string(tracked), "\x00"), "\x00") {
		body, err := os.ReadFile(name)
		check(err)
		examples[name] = body
	}

	var group sync.WaitGroup
	var mu sync.Mutex
	n, differs := 0, 0
	// Each run is two programs and, if recorded, two of ffmpeg.
	slots := make(chan struct{}, max(1, runtime.NumCPU()/2))
	for _, r := range cases(cc65 != "") {
		if only != "" && r.name != only {
			continue
		}
		n++
		group.Go(func() {
			slots <- struct{}{}
			defer func() { <-slots }()
			began := time.Now()
			diff := differ(r, t, examples, sides)
			mu.Lock()
			defer mu.Unlock()
			if verbose {
				fmt.Printf("%5.1fs %s\n", time.Since(began).Seconds(), r.name)
			}
			if diff != "" {
				differs++
				fmt.Fprintf(os.Stderr, "parity: Go and Rust differ in run '%s'\n%s\n", r.name, diff)
			}
		})
	}
	group.Wait()
	if differs > 0 || n == 0 {
		fmt.Fprintf(os.Stderr, "parity: %d of %d runs differ\n", differs, n)
		return 1
	}
	fmt.Printf("parity: Go and Rust agree (%d whole runs)\n", n)
	return 0
}
