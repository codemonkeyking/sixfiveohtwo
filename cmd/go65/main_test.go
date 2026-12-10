package main

import (
	"bytes"
	"io"
	"os"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/computer"
)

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

func TestRunAppAndMain(t *testing.T) {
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
