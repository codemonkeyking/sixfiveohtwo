package main

import (
	"bytes"
	"encoding/binary"
	"io"
	"os"
	"path/filepath"
	"slices"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/sound"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

type fakeSpeaker struct {
	samples []int16
	closed  bool
}

func (f *fakeSpeaker) WriteSamples(s []int16) error {
	f.samples = append(f.samples, s...)
	return nil
}

func (f *fakeSpeaker) Close() error { f.closed = true; return nil }

// useSpeaker replaces the host speaker and counts how often one is made.
func useSpeaker(t *testing.T) (*fakeSpeaker, *int) {
	t.Helper()
	orig := openSpeaker
	t.Cleanup(func() { openSpeaker = orig })
	f, made := &fakeSpeaker{}, new(int)
	openSpeaker = func() speakerOutput { *made++; return f }
	return f, made
}

// toneThenReturn sounds period 2325 for one jiffy-long WAIT and leaves it on.
const toneThenReturn = `* = $0A00
  LDA #$15
  STA $0902
  LDA #$09
  STA $0903
  LDA #$41
  STA $0900
  LDA #6
  JSR $FCA8
  RTS
`

func readWAV(t *testing.T, path string) []int16 {
	t.Helper()
	b, err := os.ReadFile(path)
	if err != nil {
		t.Fatal(err)
	}
	s := make([]int16, (len(b)-44)/2)
	if err := binary.Read(bytes.NewReader(b[44:]), binary.LittleEndian, s); err != nil {
		t.Fatal(err)
	}
	return s
}

// loud counts the samples that hold sound. An edge of a wave can average to
// 0, so a lone silent sample counts too.
func loud(s []int16) int {
	n := 0
	for i, v := range s {
		if v != 0 || i > 0 && i+1 < len(s) && s[i-1] != 0 && s[i+1] != 0 {
			n++
		}
	}
	return n
}

// about reports whether n samples are tenths tenths of a second, within 10 ms.
func about(n, tenths int) bool {
	want := tenths * sound.Rate / 10
	return n > want-sound.Rate/100 && n < want+sound.Rate/100
}

func TestWAVOfAFileRun(t *testing.T) {
	headlessSeams(t, false)
	_, made := useSpeaker(t)
	src := asmFile(t, toneThenReturn)
	a, b := filepath.Join(t.TempDir(), "a.wav"), filepath.Join(t.TempDir(), "b.wav")
	for _, path := range []string{a, b} {
		if err := run([]string{"-headless", "-wav", path, src}); err != nil {
			t.Fatal(err)
		}
	}
	got := readWAV(t, a)
	if !about(loud(got), 1) {
		t.Fatalf("%d loud samples of %d", loud(got), len(got))
	}
	first, _ := os.ReadFile(a)
	second, _ := os.ReadFile(b)
	if !bytes.Equal(first, second) {
		t.Fatal("not repeatable")
	}
	if *made != 0 {
		t.Fatal("headless opened audio")
	}
}

func TestWAVWithCyclesCoversAnEndlessTone(t *testing.T) {
	headlessSeams(t, false)
	useSpeaker(t)
	src := asmFile(t, "* = $0A00\n  LDA #200\n  STA $0902\n  LDA #$41\n  STA $0900\nspin:\n  JMP spin\n")
	path := filepath.Join(t.TempDir(), "a.wav")
	if err := run([]string{"-headless", "-cycles", "1023000", "-wav", path, src}); err != nil {
		t.Fatal(err)
	}
	if got := readWAV(t, path); len(got) < sound.Rate || loud(got) < sound.Rate-100 {
		t.Fatalf("%d of %d", loud(got), len(got))
	}
}

func TestWAVErrorsAndHelp(t *testing.T) {
	headlessSeams(t, false)
	bad := filepath.Join(t.TempDir(), "no", "a.wav")
	err := run([]string{"-headless", "-wav", bad, asmFile(t, "  RTS\n")})
	if err == nil || !strings.Contains(err.Error(), "-wav") {
		t.Fatalf("%v", err)
	}
	var out bytes.Buffer
	if _, help, _ := parseArgs([]string{"-h"}, &out); !help || !strings.Contains(out.String(), "-wav file.wav") {
		t.Fatalf("%q", out.String())
	}
}

func TestWindowRunsUseTheSpeaker(t *testing.T) {
	headlessSeams(t, false)
	f, made := useSpeaker(t)
	fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{})}
	useWindow(t, fw)
	if err := run([]string{asmFile(t, toneThenReturn)}); err != nil {
		t.Fatal(err)
	}
	if *made != 1 || !about(loud(f.samples), 1) || !f.closed {
		t.Fatalf("made %d, %d loud, closed %v", *made, loud(f.samples), f.closed)
	}
}

// The tone a program leaves on is heard to its end and then stops, whether
// it returns, crashes, is interrupted, or was run by the monitor's GO.
func TestToneStopsWhenTheProgramDoes(t *testing.T) {
	wait := strings.TrimSuffix(toneThenReturn, "  RTS\n")
	for name, c := range map[string]struct{ program, keys string }{
		"returns":     {wait + "  RTS\n", "./p.asm\r./q.asm\rexit\r"},
		"crashes":     {wait + "  .byte $02\n", "./p.asm\r./q.asm\rexit\r"},
		"interrupted": {wait + "loop:\n  BRK\n  JMP loop\n", "./p.asm\r\x03./q.asm\rexit\r"},
	} {
		t.Run(name, func(t *testing.T) {
			headlessSeams(t, false)
			root := t.TempDir()
			testroot.Install(t, root)
			q := "* = $A000\n  LDA $0900\n  STA $3000\n  LDA #12\n  JSR $FCA8\n  RTS\n"
			p := strings.Replace(c.program, "$0A00", "$A000", 1)
			for file, src := range map[string]string{"p.asm": p, "q.asm": q} {
				if err := os.WriteFile(filepath.Join(root, file), []byte(src), 0o644); err != nil {
					t.Fatal(err)
				}
			}
			fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, len(c.keys))}
			useWindow(t, fw)
			var machine *computer.Computer
			newComputer = func() (*computer.Computer, error) {
				m, err := computer.New()
				machine = m
				machine.CPU.Memory[0x3000] = 0xff
				return m, err
			}
			for _, k := range []byte(c.keys) {
				fw.keys <- k
			}
			path := filepath.Join(t.TempDir(), "a.wav")
			useSpeaker(t)
			mounted = nil
			if err := startMounted(strings.NewReader(""), io.Discard, true, launch{root: root, wav: path, build: "host"}); err != nil {
				t.Fatal(err)
			}
			// The boot beep (0.1 s) and the program's tone (0.1 s).
			if got := loud(readWAV(t, path)); !about(got, 2) {
				t.Fatalf("%d loud samples", got)
			}
			if machine.CPU.Memory[0x3000] != 0 {
				t.Fatalf("SNDCTL %02X after the program", machine.CPU.Memory[0x3000])
			}
		})
	}
}

func TestToneStopsAfterAMonitorGO(t *testing.T) {
	headlessSeams(t, false)
	useSpeaker(t)
	path := filepath.Join(t.TempDir(), "a.wav")
	// Deposit toneThenReturn at $0A00 and GO, then read SNDCTL.
	lines := "0A00: A9 15 8D 02 09 A9 09 8D 03 09 A9 41 8D 00 09 A9 06 20 A8 FC 60\n0A00G\n0900\n"
	var out bytes.Buffer
	stdin, stdout = strings.NewReader(lines), &out
	t.Cleanup(func() { stdin, stdout = os.Stdin, os.Stdout })
	if err := run([]string{"-headless", "-wav", path}); err != nil {
		t.Fatal(err)
	}
	if got := loud(readWAV(t, path)); !about(got, 2) {
		t.Fatalf("%d loud samples", got)
	}
	if !strings.Contains(out.String(), "0900: 00") {
		t.Fatalf("%q", out.String())
	}
}

// The machine beeps once when it boots: not again for mon, and not before a
// file run.
func TestPowerOnBeep(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	record := func(t *testing.T, input string, l launch) int {
		t.Helper()
		headlessSeams(t, false)
		useSpeaker(t)
		l.headless, l.wav = true, filepath.Join(t.TempDir(), "a.wav")
		var err error
		if l.root != "" {
			err = startMounted(strings.NewReader(input), io.Discard, false, l)
		} else {
			err = startLaunch(strings.NewReader(input), io.Discard, false, l)
		}
		if err != nil {
			t.Fatal(err)
		}
		return loud(readWAV(t, l.wav))
	}
	for name, got := range map[string]int{
		"monitor":        record(t, "", launch{}),
		"shell":          record(t, "exit\n", launch{root: root}),
		"shell then mon": record(t, "mon\nX\nexit\n", launch{root: root}),
	} {
		if !about(got, 1) {
			t.Errorf("%s: %d loud samples", name, got)
		}
	}
	if got := record(t, "", launch{files: []string{asmFile(t, "  RTS\n")}}); got != 0 {
		t.Errorf("file run: %d loud samples", got)
	}
}

func TestNoBeepFlag(t *testing.T) {
	var out bytes.Buffer
	l, _, err := parseArgs([]string{"-nobeep"}, &out)
	if err != nil || !l.noBeep {
		t.Fatalf("%+v %v", l, err)
	}
	if l, _, err = parseArgs(nil, &out); err != nil || l.noBeep {
		t.Fatalf("%+v %v", l, err)
	}
	if _, help, _ := parseArgs([]string{"-h"}, &out); !help || !strings.Contains(out.String(), "[-nobeep]") {
		t.Fatalf("%q", out.String())
	}
}

// -nobeep leaves out the boot beep and nothing else, with or without a window.
func TestNoBeepBootsInSilence(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	program := strings.Replace(toneThenReturn, "$0A00", "$A000", 1)
	if err := os.WriteFile(filepath.Join(root, "p.asm"), []byte(program), 0o644); err != nil {
		t.Fatal(err)
	}
	for name, c := range map[string]struct {
		input  string
		root   string
		window bool
		tenths int
	}{
		"monitor":           {input: "X\n"},
		"shell":             {input: "exit\n", root: root},
		"shell in a window": {input: "exit\r", root: root, window: true},
		"program's tone":    {input: "./p.asm\nexit\n", root: root, tenths: 1},
	} {
		t.Run(name, func(t *testing.T) {
			headlessSeams(t, false)
			speaker, _ := useSpeaker(t)
			l := launch{root: c.root, headless: !c.window, noBeep: true, build: "host", wav: filepath.Join(t.TempDir(), "a.wav")}
			if c.window {
				fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, len(c.input))}
				useWindow(t, fw)
				for _, k := range []byte(c.input) {
					fw.keys <- k
				}
			}
			var err error
			if c.root != "" {
				err = startMounted(strings.NewReader(c.input), io.Discard, c.window, l)
			} else {
				err = startLaunch(strings.NewReader(c.input), io.Discard, false, l)
			}
			if err != nil {
				t.Fatal(err)
			}
			got := loud(readWAV(t, l.wav))
			if c.tenths == 0 && got != 0 || c.tenths != 0 && !about(got, c.tenths) {
				t.Errorf("%d loud samples", got)
			}
			if n := loud(speaker.samples); n != 0 {
				t.Errorf("the speaker played %d loud samples", n)
			}
		})
	}
}

func TestNoBeepLeavesAFileRunAlone(t *testing.T) {
	headlessSeams(t, false)
	useSpeaker(t)
	src := asmFile(t, toneThenReturn)
	record := func(args ...string) []int16 {
		path := filepath.Join(t.TempDir(), "a.wav")
		if err := run(append(args, "-headless", "-wav", path, src)); err != nil {
			t.Fatal(err)
		}
		return readWAV(t, path)
	}
	if with, without := record("-nobeep"), record(); !slices.Equal(with, without) {
		t.Fatalf("%d samples with -nobeep, %d without", len(with), len(without))
	}
}

// examples/beep.asm plays A4, C sharp 5 and E5 for a quarter second each.
func TestBeepPlaysItsNotes(t *testing.T) {
	headlessSeams(t, false)
	useSpeaker(t)
	path := filepath.Join(t.TempDir(), "beep.wav")
	if err := run([]string{"-headless", "-wav", path, filepath.Join("..", "..", "examples", "beep.asm")}); err != nil {
		t.Fatal(err)
	}
	got := readWAV(t, path)
	if n := loud(got); n < sound.Rate*74/100 || n > sound.Rate*77/100 {
		t.Fatalf("%d loud samples", n)
	}
	if got[len(got)-1] != 0 {
		t.Fatal("the last note is cut off")
	}
	start := firstLoud(got)
	const quarter = sound.Rate / 4
	for i, hz := range []int{440, 554, 659} {
		// Count the waves of the middle fifth of a second.
		note := got[start+i*quarter+quarter/10:][:quarter*8/10]
		waves := 0
		for j := 1; j < len(note); j++ {
			if note[j-1] <= 0 && note[j] > 0 {
				waves++
			}
		}
		if f := waves * 5; f < hz-6 || f > hz+6 {
			t.Errorf("note %d is about %d Hz, want %d", i+1, f, hz)
		}
	}
}
