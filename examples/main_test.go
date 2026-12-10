package main

import (
	"bufio"
	"bytes"
	"regexp"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/load"
)

func TestRunUsageAndUnknown(t *testing.T) {
	var out bytes.Buffer
	if err := run(nil, strings.NewReader(""), &out); err == nil {
		t.Fatal("usage")
	}
	if err := run([]string{"nope"}, strings.NewReader(""), &out); err == nil {
		t.Fatal("unknown")
	}
}

func TestRunLoremWritesPage(t *testing.T) {
	var out bytes.Buffer
	if err := run([]string{"lorem"}, strings.NewReader(""), &out); err != nil {
		t.Fatal(err)
	}
	plain := regexp.MustCompile(`\x1b\[[0-9;]*m`).ReplaceAllString(out.String(), "")
	if !strings.Contains(plain, "Lorem") {
		t.Fatalf("missing Lorem in %d bytes", out.Len())
	}
}

func TestRunTttEOFShowsBoard(t *testing.T) {
	var out bytes.Buffer
	if err := run([]string{"ttt"}, strings.NewReader(""), &out); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out.String(), "O") {
		t.Fatal("expected opening O")
	}
}

func TestPlayFramesBRKThenRTS(t *testing.T) {
	machine, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if err := load.Source(machine.CPU, "* = $0C00\nBRK\nRTS\n"); err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	if err := playFrames(machine.CPU, &out, 0); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out.String(), "\x1b[2J\x1b[H") {
		t.Fatal("expected terminal clear")
	}
}

func TestPlayFramesUnexpectedStop(t *testing.T) {
	c := cpu.New()
	c.Memory[load.Program] = 0x02
	var out bytes.Buffer
	if err := playFrames(c, &out, time.Millisecond); err == nil {
		t.Fatal("unknown opcode should stop unexpectedly")
	}
}

func TestReadHostKeySkipsNewline(t *testing.T) {
	keys := bufio.NewReader(strings.NewReader("\n5\r"))
	b, ok := readHostKey(keys)
	if !ok || b != '5' {
		t.Fatalf("%q %v", b, ok)
	}
	_, ok = readHostKey(keys)
	if ok {
		t.Fatal("expected EOF")
	}
}

func TestPlayTttInterrupt(t *testing.T) {
	machine, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if err := load.Source(machine.CPU, string(mustRead("ttt.asm"))); err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	if err := playTtt(machine.CPU, strings.NewReader("\x03"), &out); err != nil {
		t.Fatal(err)
	}
}

func mustRead(name string) []byte {
	b, err := programs.ReadFile(name)
	if err != nil {
		panic(err)
	}
	return b
}
