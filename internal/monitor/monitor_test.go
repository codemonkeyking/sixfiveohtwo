package monitor_test

import (
	"bytes"
	"io"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/monitor"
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
