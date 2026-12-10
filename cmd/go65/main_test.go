package main

import (
	"bytes"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

var defaultGetArgs = getArgs

func TestMainDoesNotParseCommands(t *testing.T) {
	data, err := os.ReadFile("main.go")
	if err != nil {
		t.Fatal(err)
	}
	src := string(data)
	if strings.Contains(src, "examine") || strings.Contains(src, "deposit") {
		t.Fatal("main must not parse monitor commands")
	}
	if !strings.Contains(src, "computer.New") || !strings.Contains(src, "monitor.Start") {
		t.Fatal("main should create computer and start session")
	}
	if !strings.Contains(src, "tty.Raw") {
		t.Fatal("TTY file runs should use raw stdin")
	}
	if strings.Contains(src, "showPage") || strings.Contains(src, "framePause") {
		t.Fatal("launch must not poll the text page or sleep a fixed BRK delay")
	}
}

func TestStartTTYAndEOF(t *testing.T) {
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := start(in, &out, true); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out.String(), "6502 monitor") {
		t.Fatalf("%q", out.String())
	}
}

func TestStartWaitsAtPromptUntilEOF(t *testing.T) {
	in, writer := io.Pipe()
	var out bytes.Buffer
	done := make(chan struct{})
	go func() {
		if err := start(in, &out, true); err != nil {
			t.Error(err)
		}
		close(done)
	}()
	select {
	case <-done:
		t.Fatal("session returned before stdin EOF")
	case <-time.After(150 * time.Millisecond):
	}
	if !strings.Contains(out.String(), "*") {
		t.Fatalf("prompt: %q", out.String())
	}
	if err := writer.Close(); err != nil {
		t.Fatal(err)
	}
	select {
	case <-done:
	case <-time.After(2 * time.Second):
		t.Fatal("session did not return after stdin EOF")
	}
}

func TestGetArgs(t *testing.T) {
	old := os.Args
	t.Cleanup(func() {
		os.Args = old
		getArgs = defaultGetArgs
	})
	os.Args = []string{"go65"}
	if defaultGetArgs() != nil {
		t.Fatal("expected no args")
	}
	os.Args = []string{"go65", "prog.asm"}
	got := defaultGetArgs()
	if len(got) != 1 || got[0] != "prog.asm" {
		t.Fatalf("%v", got)
	}
}

func TestFilesTTYBanner(t *testing.T) {
	path := filepath.Join(t.TempDir(), "prog.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
		started = true
	}
	t.Cleanup(func() { startSession = origStart })
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := startWithFiles(in, &out, true, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	if strings.Contains(out.String(), "6502 monitor") {
		t.Fatalf("%q", out.String())
	}
}

func TestRdkeyKeyThenRts(t *testing.T) {
	path := filepath.Join(t.TempDir(), "key.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nJSR $FD0C\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	started := false
	origStart := startSession
	startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
		started = true
	}
	t.Cleanup(func() {
		startSession = origStart
		newComputer = origNew
	})
	stdin = strings.NewReader("\x31")
	stdout = io.Discard
	statStdin = func() (os.FileInfo, error) { return nil, io.EOF }
	if err := run([]string{path}); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	if last == nil || last.CPU.A != 0x31 {
		t.Fatalf("A %v", last)
	}
}

func TestTTYFileRunUsesRaw(t *testing.T) {
	path := filepath.Join(t.TempDir(), "prog.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	called := false
	origRaw := rawStdin
	rawStdin = func(in io.Reader) func() {
		called = true
		return func() {}
	}
	t.Cleanup(func() { rawStdin = origRaw })
	in, writer := io.Pipe()
	_ = writer.Close()
	if err := startWithFiles(in, io.Discard, true, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if !called {
		t.Fatal("expected raw stdin")
	}
}

func TestHzFlag(t *testing.T) {
	var out bytes.Buffer
	files, hz, help, err := parseArgs([]string{"-hz", "1000", "prog.asm"}, &out)
	if err != nil || help {
		t.Fatalf("err %v help %v", err, help)
	}
	if hz != 1000 || len(files) != 1 || files[0] != "prog.asm" {
		t.Fatalf("hz=%d files=%v", hz, files)
	}
	_, hz, _, err = parseArgs([]string{"x.asm"}, &out)
	if err != nil || hz != 0 {
		t.Fatalf("default hz %d err %v", hz, err)
	}
}

func TestHelpFlags(t *testing.T) {
	origNew := newComputer
	created := 0
	newComputer = func() (*computer.Computer, error) {
		created++
		return origNew()
	}
	t.Cleanup(func() { newComputer = origNew })
	for _, flag := range []string{"-h", "-help"} {
		created = 0
		var out bytes.Buffer
		stdout = &out
		if err := run([]string{flag}); err != nil {
			t.Fatal(err)
		}
		if created != 0 {
			t.Fatalf("%s created a computer", flag)
		}
		if !strings.Contains(out.String(), ".asm") {
			t.Fatalf("%s usage %q", flag, out.String())
		}
	}
}

func TestBrkFrameShowsTextPage(t *testing.T) {
	path := filepath.Join(t.TempDir(), "brk.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nLDA #$41\nSTA $0400\nBRK\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
		started = true
	}
	t.Cleanup(func() { startSession = origStart })
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := startWithFiles(in, &out, true, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	got := out.String()
	if strings.Contains(got, "\x1b[2J") {
		t.Fatal("erase-display")
	}
	if !strings.Contains(got, "\x1b[H") || !strings.Contains(got, "A") {
		t.Fatalf("expected home plus glyph %q", got)
	}
}

func TestLoadAsmDoesNotStartMonitor(t *testing.T) {
	path := filepath.Join(t.TempDir(), "prog.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nLDA #$42\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	started := false
	origStart := startSession
	startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
		started = true
	}
	t.Cleanup(func() {
		startSession = origStart
		newComputer = origNew
	})
	in, writer := io.Pipe()
	_ = writer.Close()
	stdin = in
	stdout = io.Discard
	statStdin = func() (os.FileInfo, error) { return nil, io.EOF }
	if err := run([]string{path}); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	if last == nil || last.CPU.A != 0x42 {
		t.Fatalf("A %v", last)
	}
}

func TestUnknownFlag(t *testing.T) {
	var out bytes.Buffer
	stdout = &out
	if err := run([]string{"-nope"}); err == nil {
		t.Fatal("expected flag error")
	}
}

func TestLoadBrkThenRts(t *testing.T) {
	path := filepath.Join(t.TempDir(), "brk.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nLDA #$07\nBRK\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	started := false
	origStart := startSession
	startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
		started = true
	}
	t.Cleanup(func() {
		startSession = origStart
		newComputer = origNew
	})
	in, writer := io.Pipe()
	_ = writer.Close()
	stdin = in
	stdout = io.Discard
	statStdin = func() (os.FileInfo, error) { return nil, io.EOF }
	if err := run([]string{path}); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	if last == nil || last.CPU.A != 0x07 {
		t.Fatalf("A %v", last)
	}
}

func TestUnknownOpcodeStop(t *testing.T) {
	path := filepath.Join(t.TempDir(), "badop.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\n.byte $02\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
		started = true
	}
	t.Cleanup(func() { startSession = origStart })
	if err := run([]string{path}); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
}

func TestBadAsmDoesNotStart(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\nZZZ\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
		started = true
		origStart(c, in, out)
	}
	t.Cleanup(func() { startSession = origStart })
	if err := run([]string{path}); err == nil {
		t.Fatal("expected assemble error")
	}
	if started {
		t.Fatal("started monitor")
	}
}

func TestRunAppAndMain(t *testing.T) {
	getArgs = func() []string { return nil }
	t.Cleanup(func() { getArgs = defaultGetArgs })
	in, writer := io.Pipe()
	_ = writer.Close()
	stdin = in
	stdout = io.Discard
	stderr = io.Discard
	statStdin = func() (os.FileInfo, error) { return nil, io.EOF }
	if err := runApp(); err != nil {
		t.Fatal(err)
	}
	exited := 0
	fatalExit = func(code int) { exited = code }
	startFails := false
	statStdin = func() (os.FileInfo, error) {
		if startFails {
			return nil, nil
		}
		return os.Stdin.Stat()
	}
	_ = startFails
	main()
	if exited != 0 {
		t.Fatalf("exit %d", exited)
	}
	newComputer = func() (*computer.Computer, error) { return nil, io.EOF }
	var errBuf bytes.Buffer
	stderr = &errBuf
	main()
	if exited != 1 {
		t.Fatalf("exit %d", exited)
	}
}
