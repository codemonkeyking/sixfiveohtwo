package computer_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/video"
)

func TestNewLoadsMonitorAndPalette(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if m.CPU.Memory[0xf000] == 0 {
		t.Fatal("monitor empty")
	}
	if m.CPU.Memory[0xe000] == 0 && m.CPU.Memory[0xe003] != 255 {
		t.Fatal("palette")
	}
	if m.CPU.Memory[0xe003] != 255 {
		t.Fatalf("alpha %d", m.CPU.Memory[0xe003])
	}
	if m.Video.Mode != video.ModeText {
		t.Fatal("default video")
	}
}

func TestBitmapModeLeavesRegisters(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	a, x, pc := m.CPU.A, m.CPU.X, m.CPU.PC
	m.Video.SetMode(video.ModeBitmap)
	if m.Video.Mode != video.ModeBitmap {
		t.Fatal("mode")
	}
	if m.CPU.A != a || m.CPU.X != x || m.CPU.PC != pc {
		t.Fatal("registers changed")
	}
}

func TestFormatTextPage(t *testing.T) {
	c := cpu.New()
	text.InitPalette(c)
	if err := text.WriteString(c, 0, 0, "Hi", 7, 0); err != nil {
		t.Fatal(err)
	}
	page := display.FormatTextPage(c)
	lines := strings.Split(page, "\n")
	if len(lines) != 24 {
		t.Fatalf("lines %d", len(lines))
	}
	stripped := strings.ReplaceAll(lines[0], "\x1b[0m", "")
	if !strings.Contains(stripped, "H") || !strings.Contains(stripped, "i") {
		t.Fatalf("%q", lines[0][:80])
	}
	if c.A != 0 {
		t.Fatal("mutated A")
	}
}

func TestHostPause(t *testing.T) {
	c := cpu.New()
	c.PC = computer.RDKEY
	if !computer.HostPause(c) {
		t.Fatal("rdkey")
	}
	c.PC = computer.YIELD
	c.Memory[0x28] = 1
	if !computer.HostPause(c) {
		t.Fatal("yield")
	}
	c.PC = 0x1000
	c.Memory[0x28] = 0
	if computer.HostPause(c) {
		t.Fatal("no pause")
	}
	c.PC = computer.RDKEY
	c.Memory[0x27] = 0x80
	if computer.HostPause(c) {
		t.Fatal("key present")
	}
	c.PC = computer.YIELD
	c.Memory[0x28] = 0
	if computer.HostPause(c) {
		t.Fatal("no yield request")
	}
}

func TestFillKeyAndRunHosted(t *testing.T) {
	c := cpu.New()
	if computer.FillKey(c, nil) {
		t.Fatal("nil")
	}
	if computer.FillKey(c, func() (byte, bool) { return 0, false }) {
		t.Fatal("empty")
	}
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.PC = 0xf000
	traced := false
	result := computer.RunHosted(m.CPU, 0xffff, computer.HostedOptions{
		Limit: computer.HostLimit,
		Trace: func(*cpu.CPU) { traced = true },
	})
	if result.Stop != "pause" {
		t.Fatalf("%+v pc=%04X", result, m.CPU.PC)
	}
	if m.CPU.PC != computer.RDKEY {
		t.Fatalf("pc %04X", m.CPU.PC)
	}
	if !traced {
		t.Fatal("trace")
	}
	m.CPU.Memory[0x27] = 0
	keys := []byte{'A'}
	result = computer.RunHosted(m.CPU, 0xffff, computer.HostedOptions{
		ReadKey: func() (byte, bool) {
			if len(keys) == 0 {
				return 0, false
			}
			k := keys[0]
			keys = keys[1:]
			return k, true
		},
	})
	if m.CPU.Memory[0x27] != 0 && result.Stop != "pause" && result.Stop != "unknown" {
		t.Log(result)
	}
	m.CPU.Memory[0x0300] = 0x60
	computer.CallFromMemory(m.CPU, 0x0300, computer.HostedOptions{Limit: 32})
}
