package main

import (
	"bytes"
	"image"
	"image/png"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

// headlessSeams gives a test a real computer, a fast clock's worth of
// defaults, no GO65_NO_WINDOW, and a window opener that must not be called.
func headlessSeams(t *testing.T, stdoutIsTTY bool) {
	t.Helper()
	origNew, origEnv, origOpen, origTTY := newComputer, getenv, openTextWindow, stdoutTTY
	t.Cleanup(func() { newComputer, getenv, openTextWindow, stdoutTTY = origNew, origEnv, origOpen, origTTY })
	newComputer = computer.New
	getenv = func(string) string { return "" }
	openTextWindow = func() (textWindow, error) {
		t.Error("opened a window")
		return nil, io.EOF
	}
	stdoutTTY = func() bool { return stdoutIsTTY }
}

func asmFile(t *testing.T, src string) string {
	t.Helper()
	path := filepath.Join(t.TempDir(), "p.asm")
	if err := os.WriteFile(path, []byte(src), 0o644); err != nil {
		t.Fatal(err)
	}
	return path
}

func readPNG(t *testing.T, path string) image.Image {
	t.Helper()
	data, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	img, err := png.Decode(bytes.NewReader(data))
	if err != nil {
		t.Fatal(err)
	}
	return img
}

// colors counts the distinct colors in img.
func colors(img image.Image) int {
	seen := map[[4]uint32]bool{}
	for y := img.Bounds().Min.Y; y < img.Bounds().Max.Y; y++ {
		for x := img.Bounds().Min.X; x < img.Bounds().Max.X; x++ {
			r, g, b, a := img.At(x, y).RGBA()
			seen[[4]uint32{r, g, b, a}] = true
		}
	}
	return len(seen)
}

const printA = "* = $A000\nLDA #$17\nSTA $26\nLDA #$41\nJSR $FFD2\nRTS\n"

func TestHeadlessFlags(t *testing.T) {
	var out bytes.Buffer
	l, _, err := parseArgs([]string{"-headless", "-screenshot", "s.png", "-cycles", "500", "a.asm"}, &out)
	if err != nil || !l.headless || l.screenshot != "s.png" || l.cycles != 500 {
		t.Fatalf("%+v %v", l, err)
	}
	for _, args := range [][]string{{"-cycles", "0", "a.asm"}, {"-cycles", "-1", "a.asm"}, {"-cycles", "100"}} {
		if _, _, err := parseArgs(args, &out); err == nil || !strings.Contains(err.Error(), "-cycles") {
			t.Fatalf("%v: %v", args, err)
		}
	}
	out.Reset()
	if _, help, _ := parseArgs([]string{"-h"}, &out); !help {
		t.Fatal("no help")
	}
	for _, name := range []string{"-headless", "-screenshot", "-cycles"} {
		if !strings.Contains(out.String(), name) {
			t.Fatalf("usage lacks %s: %q", name, out.String())
		}
	}
}

func TestHeadlessFileRunPrintsThePage(t *testing.T) {
	for _, tc := range []struct {
		name   string
		l      launch
		env    string
		tty    bool
		outTTY bool
	}{
		{name: "flag, piped", l: launch{headless: true}},
		{name: "flag, stdout redirected", l: launch{headless: true}, tty: true},
		{name: "flag, stdin piped", l: launch{headless: true}, outTTY: true},
		{name: "environment", env: "1"},
	} {
		headlessSeams(t, tc.outTTY)
		getenv = func(key string) string {
			if key == "GO65_NO_WINDOW" {
				return tc.env
			}
			return ""
		}
		l := tc.l
		l.files = []string{asmFile(t, printA)}
		var out bytes.Buffer
		if err := startLaunch(strings.NewReader(""), &out, tc.tty, l); err != nil {
			t.Fatal(tc.name, err)
		}
		if want := "A" + strings.Repeat("\n", 24); out.String() != want {
			t.Fatalf("%s: %q", tc.name, out.String())
		}
	}
}

func TestHeadlessTerminalPaintsLive(t *testing.T) {
	headlessSeams(t, true)
	var out bytes.Buffer
	l := launch{headless: true, files: []string{asmFile(t, printA)}}
	if err := startLaunch(strings.NewReader(""), &out, true, l); err != nil {
		t.Fatal(err)
	}
	if got := out.String(); !strings.HasPrefix(got, "\x1b[H") || strings.Count(got, "\x1b[H") != 1 {
		t.Fatalf("%q", got)
	}
}

func TestHeadlessBitmapRunPrintsNoPage(t *testing.T) {
	headlessSeams(t, false)
	shot := filepath.Join(t.TempDir(), "b.png")
	l := launch{headless: true, screenshot: shot, files: []string{asmFile(t, "* = $A000\nLDA #1\nSTA $28\nRTS\n")}}
	var out bytes.Buffer
	if err := startLaunch(strings.NewReader(""), &out, false, l); err != nil {
		t.Fatal(err)
	}
	if out.Len() != 0 {
		t.Fatalf("%q", out.String())
	}
	if b := readPNG(t, shot).Bounds(); b.Dx() != 640 || b.Dy() != 400 {
		t.Fatalf("%v", b)
	}
}

func TestCyclesEndsAnEndlessProgramRepeatably(t *testing.T) {
	// Each loop draws one more letter, so the page depends on where it stopped.
	const loop = "* = $A000\nLDA #$17\nSTA $26\nloop:\n  LDA #$41\n  JSR $FFD2\n"
	for name, src := range map[string]string{
		"no BRK": loop + "  JMP loop\n",
		"BRK":    loop + "  BRK\n  JMP loop\n",
	} {
		var pages []string
		for range 2 {
			headlessSeams(t, false)
			l := launch{headless: true, hz: 1_000_000_000, cycles: 300_000, files: []string{asmFile(t, src)}}
			var out bytes.Buffer
			if err := startLaunch(strings.NewReader(""), &out, false, l); err != nil {
				t.Fatal(name, err)
			}
			pages = append(pages, out.String())
		}
		if pages[0] != pages[1] || !strings.Contains(pages[0], "AAAA") {
			t.Fatalf("%s: %q %q", name, pages[0], pages[1])
		}
	}
}

func TestScreenshotOfAFileRun(t *testing.T) {
	headlessSeams(t, false)
	shot := filepath.Join(t.TempDir(), "a.png")
	l := launch{headless: true, screenshot: shot, files: []string{asmFile(t, printA)}}
	if err := startLaunch(strings.NewReader(""), io.Discard, false, l); err != nil {
		t.Fatal(err)
	}
	img := readPNG(t, shot)
	if img.Bounds().Dx() != 640 || img.Bounds().Dy() != 384 || colors(img) < 2 {
		t.Fatalf("%v %d", img.Bounds(), colors(img))
	}
}

func TestScreenshotAfterAProgramError(t *testing.T) {
	headlessSeams(t, false)
	shot := filepath.Join(t.TempDir(), "e.png")
	// Without a BRK the loop runs out of the host's instruction limit.
	l := launch{headless: true, hz: 1_000_000_000, screenshot: shot, files: []string{asmFile(t, "* = $A000\nloop: JMP loop\n")}}
	err := startLaunch(strings.NewReader(""), io.Discard, false, l)
	if err == nil || !strings.Contains(err.Error(), "limit") {
		t.Fatalf("%v", err)
	}
	readPNG(t, shot)
}

func TestScreenshotUnwritablePath(t *testing.T) {
	headlessSeams(t, false)
	shot := filepath.Join(t.TempDir(), "none", "a.png")
	l := launch{headless: true, screenshot: shot, files: []string{asmFile(t, printA)}}
	err := startLaunch(strings.NewReader(""), io.Discard, false, l)
	if err == nil || !strings.Contains(err.Error(), shot) {
		t.Fatalf("%v", err)
	}
}

func TestHeadlessSessionsDrawVisibleText(t *testing.T) {
	headlessSeams(t, false)
	root := t.TempDir()
	testroot.Install(t, root)
	if err := os.WriteFile(filepath.Join(root, "a.txt"), []byte("hi\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	for name, l := range map[string]launch{
		"shell":   {headless: true, root: root},
		"monitor": {headless: true},
	} {
		l.screenshot = filepath.Join(t.TempDir(), name+".png")
		origArgs, origIn, origOut := getArgs, stdin, stdout
		t.Cleanup(func() { getArgs, stdin, stdout = origArgs, origIn, origOut })
		args := []string{"-headless", "-screenshot", l.screenshot}
		input := "A00.A0F\n"
		if l.root != "" {
			args = append(args, "-root", l.root)
			input = "cat a.txt\n"
		}
		var out bytes.Buffer
		getArgs, stdin, stdout = func() []string { return args }, strings.NewReader(input), &out
		if err := runApp(); err != nil {
			t.Fatal(name, err)
		}
		if out.Len() == 0 || colors(readPNG(t, l.screenshot)) < 2 {
			t.Fatalf("%s: out %q", name, out.String())
		}
	}
}

func TestBuildFlag(t *testing.T) {
	var out bytes.Buffer
	for _, c := range []struct {
		args   []string
		native bool
	}{
		{[]string{"-build", "native", "-headless"}, true},
		{[]string{"-build", "host"}, false},
		{[]string{"-headless"}, false},
		{[]string{"-root", "d"}, true},
	} {
		l, _, err := parseArgs(c.args, &out)
		if err != nil {
			t.Fatalf("%v: %v", c.args, err)
		}
		t.Setenv("GO65_NO_WINDOW", "")
		if got := l.nativeBuild(); got != c.native {
			t.Fatalf("%v: native %v want %v", c.args, got, c.native)
		}
	}
	if _, _, err := parseArgs([]string{"-build", "gcc"}, &out); err == nil || !strings.Contains(err.Error(), "-build") {
		t.Fatalf("bad value: %v", err)
	}
}

// A program that ends on any key runs to the bound: the end of piped input
// is not a key.
func TestCyclesBoundsAShellSession(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	src := printA[:len(printA)-len("RTS\n")] + "lp:\n  BRK\n  LDA $27\n  BPL lp\n  LDA #$42\n  JMP $FFD2\n"
	if err := os.WriteFile(filepath.Join(root, "p.asm"), []byte(src), 0o644); err != nil {
		t.Fatal(err)
	}
	headlessSeams(t, false)
	var machine *computer.Computer
	newComputer = func() (*computer.Computer, error) {
		m, err := computer.New()
		machine = m
		return m, err
	}
	var out bytes.Buffer
	l, _, err := parseArgs([]string{"-headless", "-hz", "1000000000", "-cycles", "2000000", "-root", root}, &out)
	if err != nil {
		t.Fatal(err)
	}
	if err := startMounted(strings.NewReader("./p.asm\n"), &out, false, l); err != nil {
		t.Fatal(err)
	}
	if c := machine.CPU.Cycles; c < 2_000_000 || c > 2_200_000 {
		t.Fatalf("stopped at %d cycles", c)
	}
	if got := out.String(); !strings.HasSuffix(got, "p.asm\nA") {
		t.Fatalf("%q", got)
	}
}
