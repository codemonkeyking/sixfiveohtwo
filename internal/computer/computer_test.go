package computer_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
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

const wrapJSR = 0xffcf

func glyphAt(c *cpu.CPU, row, col int) byte {
	return c.Memory[0x0400+row*80+col]
}

func callWrap(t *testing.T, text string, col, row, last byte) *cpu.CPU {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	addr := 0x2000
	for i := 0; i < len(text); i++ {
		c.Memory[uint16(addr+i)] = text[i]
	}
	c.Memory[uint16(addr+len(text))] = 0
	c.Memory[0x0e] = byte(addr)
	c.Memory[0x0f] = byte(addr >> 8)
	c.A = last
	c.X = col
	c.Y = row
	cpu.CallFromMemory(c, wrapJSR, cpu.RunOptions{Limit: 2000000})
	return c
}

func TestWrapShortLine(t *testing.T) {
	c := callWrap(t, "Hi", 0, 0, 0)
	if glyphAt(c, 0, 0) != 'H' || glyphAt(c, 0, 1) != 'i' {
		t.Fatalf("%q %q", glyphAt(c, 0, 0), glyphAt(c, 0, 1))
	}
}

func TestWrapBreaksOnSpace(t *testing.T) {
	c := callWrap(t, "aa bb", 0, 0, 3)
	if glyphAt(c, 0, 0) != 'a' || glyphAt(c, 0, 1) != 'a' {
		t.Fatalf("row0 %q%q", glyphAt(c, 0, 0), glyphAt(c, 0, 1))
	}
	if glyphAt(c, 1, 0) != 'b' || glyphAt(c, 1, 1) != 'b' {
		t.Fatalf("row1 %q%q", glyphAt(c, 1, 0), glyphAt(c, 1, 1))
	}
	if glyphAt(c, 0, 2) == 'b' {
		t.Fatal("b on row 0")
	}
}

func TestWrapNewline0A(t *testing.T) {
	c := callWrap(t, "A\nB", 5, 1, 0x4f)
	if glyphAt(c, 1, 5) != 'A' {
		t.Fatalf("A %q", glyphAt(c, 1, 5))
	}
	if glyphAt(c, 2, 5) != 'B' {
		t.Fatalf("B %q", glyphAt(c, 2, 5))
	}
	if glyphAt(c, 1, 6) == 0x0a {
		t.Fatal("wrote LF")
	}
}

func TestWrapLongWord(t *testing.T) {
	c := callWrap(t, "abcd", 0, 0, 1)
	if glyphAt(c, 0, 0) != 'a' || glyphAt(c, 0, 1) != 'b' {
		t.Fatalf("row0 %q%q", glyphAt(c, 0, 0), glyphAt(c, 0, 1))
	}
	if glyphAt(c, 1, 0) != 'c' || glyphAt(c, 1, 1) != 'd' {
		t.Fatalf("row1 %q%q", glyphAt(c, 1, 0), glyphAt(c, 1, 1))
	}
}

func TestWrapLastShortLine(t *testing.T) {
	src := "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod " +
		"tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim " +
		"veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea " +
		"commodo consequat. Duis aute irure dolor in reprehenderit in voluptate " +
		"velit esse cillum dolore eu fugiat nulla pariatur."
	c := callWrap(t, src, 0, 0, 0)
	var rows []string
	for r := 0; r < 8; r++ {
		b := make([]byte, 80)
		for col := 0; col < 80; col++ {
			ch := glyphAt(c, r, col)
			if ch == 0 {
				ch = ' '
			}
			b[col] = ch
		}
		rows = append(rows, strings.TrimRight(string(b), " "))
	}
	joined := strings.Join(rows, "\n")
	if !strings.Contains(joined, "pariatur.") {
		t.Fatalf("missing last line; rows:\n%s", joined)
	}
}

func TestWrapNextCallLeavesLastLine(t *testing.T) {
	c := callWrap(t, "aa bb", 0, 0, 3)
	c.A = 0
	c.X = 0
	c.Y = c.Memory[0x25]
	c.Memory[0x0e] = 0x00
	c.Memory[0x0f] = 0x20
	msg := "zz"
	for i := 0; i < len(msg); i++ {
		c.Memory[uint16(0x2000+i)] = msg[i]
	}
	c.Memory[0x2002] = 0
	cpu.CallFromMemory(c, wrapJSR, cpu.RunOptions{})
	if glyphAt(c, 1, 0) != 'b' || glyphAt(c, 1, 1) != 'b' {
		t.Fatalf("overwrote last line %q%q", glyphAt(c, 1, 0), glyphAt(c, 1, 1))
	}
	if glyphAt(c, 2, 0) != 'z' {
		t.Fatalf("next wrap row %q", glyphAt(c, 2, 0))
	}
}

func TestWrapStopsBeforeScroll(t *testing.T) {
	c := callWrap(t, "Hi", 0, 0, 0)
	c.Memory[0x0400] = 'Z'
	var b strings.Builder
	for i := 0; i < 80; i++ {
		b.WriteString("word ")
	}
	addr := 0x2000
	msg := b.String()
	for i := 0; i < len(msg); i++ {
		c.Memory[uint16(addr+i)] = msg[i]
	}
	c.Memory[uint16(addr+len(msg))] = 0
	c.Memory[0x0e] = byte(addr)
	c.Memory[0x0f] = byte(addr >> 8)
	c.A = 0
	c.X = 0
	c.Y = 20
	cpu.CallFromMemory(c, wrapJSR, cpu.RunOptions{Limit: 2000000})
	if c.Memory[0x0400] != 'Z' {
		t.Fatalf("scrolled away Z got %q", c.Memory[0x0400])
	}
	if c.Memory[0x25] != 24 {
		t.Fatalf("row after full page %d", c.Memory[0x25])
	}
}

func TestWrapAfterScrollKeepsMargin(t *testing.T) {
	var b strings.Builder
	for i := 0; i < 200; i++ {
		b.WriteString("xxxx ")
	}
	c := callWrap(t, b.String(), 5, 0, 20)
	for r := 0; r < 24; r++ {
		ch := glyphAt(c, r, 0)
		if ch != 0 && ch != ' ' {
			t.Fatalf("row %d col 0 is %q after scroll; margin should be 5", r, ch)
		}
	}
	saw := false
	for r := 0; r < 24; r++ {
		if glyphAt(c, r, 5) == 'x' {
			saw = true
			break
		}
	}
	if !saw {
		t.Fatal("no x at margin column 5")
	}
}
