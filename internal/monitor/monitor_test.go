package monitor_test

import (
	"bytes"
	"io"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
)

func TestFillKeySetsBit7(t *testing.T) {
	c := cpu.New()
	c.PC = 0xfd0c
	monitor.FillKey(c, 'A')
	if c.Memory[0x27] != ('A' | 0x80) {
		t.Fatalf("%02X", c.Memory[0x27])
	}
	if c.PC != 0xfd0c {
		t.Fatal("pc reset")
	}
}

func TestHostDoesNotParseCommands(t *testing.T) {
	if monitor.ParsesMonitorCommands() {
		t.Fatal("host must not dispatch examine/deposit/GO")
	}
}

func TestRDKEYPauseThenFill(t *testing.T) {
	c := cpu.New()
	c.PC = computer.RDKEY
	c.Memory[0x27] = 0
	if !computer.HostPause(c) {
		t.Fatal("should pause at RDKEY")
	}
	pc := c.PC
	computer.FillKey(c, func() (byte, bool) { return 'Q', true })
	if c.Memory[0x27] != ('Q' | 0x80) {
		t.Fatalf("%02X", c.Memory[0x27])
	}
	if c.PC != pc {
		t.Fatalf("pc %04X", c.PC)
	}
}

func TestStartWaitsAtRDKEYUntilStdinCloses(t *testing.T) {
	machine, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	in, writer := io.Pipe()
	var out bytes.Buffer
	done := make(chan struct{})
	go func() {
		monitor.Start(machine.CPU, in, &out)
		close(done)
	}()
	select {
	case <-done:
		t.Fatal("session returned before a key or stdin EOF")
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

type blankScreen struct{}

func (blankScreen) Enter()         {}
func (blankScreen) Paint(*cpu.CPU) {}
func (blankScreen) Leave()         {}

// windowRows runs keys through a window session and returns rows 0-3.
func windowRows(t *testing.T, keys string) []string {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	queue := []byte(keys)
	monitor.StartWindow(m.CPU, func() (byte, bool) {
		if len(queue) == 0 {
			return 0, false
		}
		k := queue[0]
		queue = queue[1:]
		return k, true
	}, blankScreen{})
	rows := make([]string, 4)
	for r := range rows {
		base := 0x0400 + r*80
		rows[r] = strings.TrimRight(string(m.CPU.Memory[base:base+80]), " ")
	}
	return rows
}

func TestWindowUnknownCommandIsOnItsOwnLine(t *testing.T) {
	got := windowRows(t, "zz\r")
	want := []string{"* zz", "invalid command: zz", "*", ""}
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Fatalf("rows %q", got)
	}
}

func TestWindowBackspaceErases(t *testing.T) {
	got := windowRows(t, "10X\x7f\r")
	if got[0] != "* 10" || !strings.HasPrefix(got[1], "$0010:") || got[2] != "*" {
		t.Fatalf("rows %q", got)
	}
}

func TestTerminalBackspaceErases(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	h := monitor.Attach(m.CPU, &out)
	h.Type("")
	h.Keys("10X\x7f\r")
	if !strings.Contains(out.String(), "* 10X\b \b\n$0010:") {
		t.Fatalf("%q", out.String())
	}
}
