package main

import (
	"bytes"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/keyboard"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

// The startup screen runs once, before the operator's first line, and only
// when the shell boots in a window (ADR 0129).
func TestStartupScreen(t *testing.T) {
	const counts = "* = $A000\n  INC $3000\n  RTS\n"
	const copies = "* = $A000\n  LDA $3000\n  STA $3001\n  RTS\n"
	image := "\x00\xa0\xee\x00\x30\x60" // counts, assembled
	for name, c := range map[string]struct {
		file, body string
		args       []string
		window     bool
		want       byte
	}{
		"window":                {file: "splash.asm", body: counts, window: true, want: 1},
		"window, native build":  {file: "splash.asm", body: counts, args: []string{"-build", "native"}, window: true, want: 1},
		"window, with an image": {file: "splash", body: image, window: true, want: 1},
		"-nosplash":             {file: "splash.asm", body: counts, args: []string{"-nosplash"}, window: true},
		"no program":            {file: "other.asm", body: counts, window: true},
		"a directory":           {file: "splash/x", body: "", window: true},
		"headless":              {file: "splash.asm", body: counts, args: []string{"-headless"}},
	} {
		t.Run(name, func(t *testing.T) {
			headlessSeams(t, false)
			useSpeaker(t)
			root := t.TempDir()
			testroot.Install(t, root)
			for file, body := range map[string]string{c.file: c.body, "look.asm": copies} {
				p := filepath.Join(root, "bin", file)
				if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
					t.Fatal(err)
				}
				if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
					t.Fatal(err)
				}
			}
			input := "look\rexit\r"
			if c.window {
				fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, len(input))}
				useWindow(t, fw)
				for _, k := range []byte(input) {
					fw.keys <- k
				}
			}
			var machine *computer.Computer
			newComputer = func() (*computer.Computer, error) {
				m, err := computer.New()
				machine = m
				return m, err
			}
			var out bytes.Buffer
			stdin, stdout = strings.NewReader(input), &out
			t.Cleanup(func() { stdin, stdout = os.Stdin, os.Stdout })
			if err := run(append(c.args, "-nobeep", "-root", root)); err != nil {
				t.Fatal(err)
			}
			m := machine.CPU.Memory
			if m[0x3000] != c.want || m[0x3001] != c.want {
				t.Errorf("ran %d times, %d before the first line; want %d", m[0x3000], m[0x3001], c.want)
			}
			for row := range 24 {
				line := string(machine.Text()[0x0400+row*80 : 0x0400+row*80+80])
				if strings.Contains(line, "not found") {
					t.Errorf("row %d: %q", row, line)
				}
			}
		})
	}
}

func TestMonitorAndFileRunsHaveNoStartupScreen(t *testing.T) {
	var typed []string
	orig := startWindowSession
	t.Cleanup(func() { startWindowSession = orig })
	startWindowSession = func(m *computer.Computer, keys keyboard.Source, screen monitor.Screen, hooks monitor.RunHooks) {
		typed = append(typed, hooks.(*runHooks).typed)
	}
	headlessSeams(t, false)
	useSpeaker(t)
	mounted = nil
	useWindow(t, &fakeWindow{ready: make(chan struct{}), done: make(chan struct{})})
	if err := startLaunch(strings.NewReader(""), io.Discard, true, launch{noBeep: true}); err != nil {
		t.Fatal(err)
	}
	if len(typed) != 1 || typed[0] != "" {
		t.Fatalf("the monitor was sent %q", typed)
	}
	useWindow(t, &fakeWindow{ready: make(chan struct{}), done: make(chan struct{})})
	if err := startLaunch(strings.NewReader(""), io.Discard, true, launch{files: []string{asmFile(t, "  RTS\n")}}); err != nil {
		t.Fatal(err)
	}
	if len(typed) != 1 {
		t.Fatalf("a file run started a session: %q", typed)
	}
}

func TestNoSplashFlag(t *testing.T) {
	var out bytes.Buffer
	l, _, err := parseArgs([]string{"-nosplash"}, &out)
	if err != nil || !l.noSplash {
		t.Fatalf("%+v %v", l, err)
	}
	if l, _, err = parseArgs(nil, &out); err != nil || l.noSplash {
		t.Fatalf("%+v %v", l, err)
	}
	if _, help, _ := parseArgs([]string{"-h"}, &out); !help || !strings.Contains(out.String(), "[-nosplash]") {
		t.Fatalf("%q", out.String())
	}
}
