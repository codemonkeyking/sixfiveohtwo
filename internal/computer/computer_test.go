package computer_test

import (
	"image"
	"image/color"
	"math"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
	"github.com/codemonkeyking/sixfiveohtwo/rom"
)

func TestNewLoadsMonitorAndPalette(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if m.CPU.Memory[0xf000] == 0 {
		t.Fatal("monitor empty")
	}
	if m.Text()[text.PaletteBase] == 0 && m.Text()[text.PaletteBase+3] != 255 {
		t.Fatal("palette")
	}
	if m.Text()[text.PaletteBase+3] != 255 {
		t.Fatalf("alpha %d", m.Text()[text.PaletteBase+3])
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
	tb := new(text.Bank)
	text.InitPalette(tb)
	if err := text.WriteString(tb, 0, 0, "Hi", 7, 0); err != nil {
		t.Fatal(err)
	}
	page := display.FormatTextPage(tb)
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
	c.PC = computer.KeyWait
	if !computer.HostPause(c) {
		t.Fatal("rdkey")
	}
	c.PC = computer.YIELD
	c.Memory[0x28] = 0
	if computer.HostPause(c) {
		t.Fatal("VIDMOD is not a request")
	}
	c.Memory[0x28] = 1
	if computer.HostPause(c) {
		t.Fatal("bitmap mode is not a request")
	}
	c.Memory[computer.ReqByte] = 1
	if !computer.HostPause(c) {
		t.Fatal("yield")
	}
	c.PC = 0x1000
	c.Memory[computer.ReqByte] = 0
	if computer.HostPause(c) {
		t.Fatal("no pause")
	}
	c.PC = computer.KeyWait
	c.Memory[0x27] = 0x80
	if computer.HostPause(c) {
		t.Fatal("key present")
	}
	c.PC = computer.YIELD
	c.Memory[computer.ReqByte] = 0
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
	if m.CPU.PC != computer.KeyWait {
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

func glyphAt(m *computer.Computer, row, col int) byte {
	return m.Text()[0x0400+row*80+col]
}

func callWrap(t *testing.T, text string, col, row, last byte) *computer.Computer {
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
	return m
}

func TestWrapShortLine(t *testing.T) {
	m := callWrap(t, "Hi", 0, 0, 0)
	if glyphAt(m, 0, 0) != 'H' || glyphAt(m, 0, 1) != 'i' {
		t.Fatalf("%q %q", glyphAt(m, 0, 0), glyphAt(m, 0, 1))
	}
}

func TestWrapBreaksOnSpace(t *testing.T) {
	m := callWrap(t, "aa bb", 0, 0, 3)
	if glyphAt(m, 0, 0) != 'a' || glyphAt(m, 0, 1) != 'a' {
		t.Fatalf("row0 %q%q", glyphAt(m, 0, 0), glyphAt(m, 0, 1))
	}
	if glyphAt(m, 1, 0) != 'b' || glyphAt(m, 1, 1) != 'b' {
		t.Fatalf("row1 %q%q", glyphAt(m, 1, 0), glyphAt(m, 1, 1))
	}
	if glyphAt(m, 0, 2) == 'b' {
		t.Fatal("b on row 0")
	}
}

func TestWrapNewline0A(t *testing.T) {
	m := callWrap(t, "A\nB", 5, 1, 0x4f)
	if glyphAt(m, 1, 5) != 'A' {
		t.Fatalf("A %q", glyphAt(m, 1, 5))
	}
	if glyphAt(m, 2, 5) != 'B' {
		t.Fatalf("B %q", glyphAt(m, 2, 5))
	}
	if glyphAt(m, 1, 6) == 0x0a {
		t.Fatal("wrote LF")
	}
}

func TestWrapLongWord(t *testing.T) {
	m := callWrap(t, "abcd", 0, 0, 1)
	if glyphAt(m, 0, 0) != 'a' || glyphAt(m, 0, 1) != 'b' {
		t.Fatalf("row0 %q%q", glyphAt(m, 0, 0), glyphAt(m, 0, 1))
	}
	if glyphAt(m, 1, 0) != 'c' || glyphAt(m, 1, 1) != 'd' {
		t.Fatalf("row1 %q%q", glyphAt(m, 1, 0), glyphAt(m, 1, 1))
	}
}

func TestWrapLastShortLine(t *testing.T) {
	src := "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod " +
		"tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim " +
		"veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea " +
		"commodo consequat. Duis aute irure dolor in reprehenderit in voluptate " +
		"velit esse cillum dolore eu fugiat nulla pariatur."
	m := callWrap(t, src, 0, 0, 0)
	var rows []string
	for r := 0; r < 8; r++ {
		b := make([]byte, 80)
		for col := 0; col < 80; col++ {
			ch := glyphAt(m, r, col)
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
	m := callWrap(t, "aa bb", 0, 0, 3)
	m.CPU.A = 0
	m.CPU.X = 0
	m.CPU.Y = m.CPU.Memory[0x25]
	m.CPU.Memory[0x0e] = 0x00
	m.CPU.Memory[0x0f] = 0x20
	msg := "zz"
	for i := 0; i < len(msg); i++ {
		m.CPU.Memory[uint16(0x2000+i)] = msg[i]
	}
	m.CPU.Memory[0x2002] = 0
	cpu.CallFromMemory(m.CPU, wrapJSR, cpu.RunOptions{})
	if glyphAt(m, 1, 0) != 'b' || glyphAt(m, 1, 1) != 'b' {
		t.Fatalf("overwrote last line %q%q", glyphAt(m, 1, 0), glyphAt(m, 1, 1))
	}
	if glyphAt(m, 2, 0) != 'z' {
		t.Fatalf("next wrap row %q", glyphAt(m, 2, 0))
	}
}

func TestWrapStopsBeforeScroll(t *testing.T) {
	m := callWrap(t, "Hi", 0, 0, 0)
	m.Text()[0x0400] = 'Z'
	var b strings.Builder
	for i := 0; i < 80; i++ {
		b.WriteString("word ")
	}
	addr := 0x2000
	msg := b.String()
	for i := 0; i < len(msg); i++ {
		m.CPU.Memory[uint16(addr+i)] = msg[i]
	}
	m.CPU.Memory[uint16(addr+len(msg))] = 0
	m.CPU.Memory[0x0e] = byte(addr)
	m.CPU.Memory[0x0f] = byte(addr >> 8)
	m.CPU.A = 0
	m.CPU.X = 0
	m.CPU.Y = 20
	cpu.CallFromMemory(m.CPU, wrapJSR, cpu.RunOptions{Limit: 2000000})
	if m.Text()[0x0400] != 'Z' {
		t.Fatalf("scrolled away Z got %q", m.Text()[0x0400])
	}
	if m.CPU.Memory[0x25] != 24 {
		t.Fatalf("row after full page %d", m.CPU.Memory[0x25])
	}
}

func TestWrapAfterScrollKeepsMargin(t *testing.T) {
	var b strings.Builder
	for i := 0; i < 200; i++ {
		b.WriteString("xxxx ")
	}
	m := callWrap(t, b.String(), 5, 0, 20)
	for r := 0; r < 24; r++ {
		ch := glyphAt(m, r, 0)
		if ch != 0 && ch != ' ' {
			t.Fatalf("row %d col 0 is %q after scroll; margin should be 5", r, ch)
		}
	}
	saw := false
	for r := 0; r < 24; r++ {
		if glyphAt(m, r, 5) == 'x' {
			saw = true
			break
		}
	}
	if !saw {
		t.Fatal("no x at margin column 5")
	}
}

func jsrKernal(t *testing.T, m *computer.Computer, addr uint16, limit int) {
	t.Helper()
	cpu.CallFromMemory(m.CPU, addr, cpu.RunOptions{Limit: limit})
}

func TestRamWrtHitsAuxNotMain(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	was := m.CPU.Memory[0x2000]
	cpu.Store(m.CPU, computer.RamWrtOn, 1)
	cpu.Store(m.CPU, 0x2000, 0xaa)
	if m.Banks[1][0] != 0xaa {
		t.Fatalf("aux %02X", m.Banks[1][0])
	}
	if m.CPU.Memory[0x2000] != was {
		t.Fatalf("main %02X", m.CPU.Memory[0x2000])
	}
}

func TestRamWrtOffLeavesMain(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	cpu.Store(m.CPU, 0x2000, 0xbb)
	if m.CPU.Memory[0x2000] != 0xbb {
		t.Fatalf("%02X", m.CPU.Memory[0x2000])
	}
	if m.Banks[1][0] != 0 {
		t.Fatalf("aux %02X", m.Banks[1][0])
	}
}

func TestBankSelHighHalf(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if cpu.Load(m.CPU, computer.BankSel) != computer.BankSelReset {
		t.Fatal("reset BANKSEL")
	}
	cpu.Store(m.CPU, computer.RamWrtOn, 0)
	cpu.Store(m.CPU, computer.BankSel, 0x06)
	cpu.Store(m.CPU, 0x2000, 0x07)
	if m.Banks[1][32768] != 0x07 || cpu.Load(m.CPU, computer.BankSel) != 0x06 {
		t.Fatalf("%02X", m.Banks[1][32768])
	}
	cpu.Store(m.CPU, computer.BankSel, 0x07)
	cpu.Store(m.CPU, 0x2000, 0x55)
	if m.Banks[2][32768] != 0x55 {
		t.Fatal("bank 3 high half")
	}
	cpu.Store(m.CPU, computer.BankSel, 0x01)
	cpu.Store(m.CPU, 0x2400, 0x41)
	if m.Text()[0x0400] != 0x41 || m.CPU.Memory[0x2400] != 0 {
		t.Fatal("text bank through the window")
	}
	cpu.Store(m.CPU, computer.BankSel, 0x00)
	cpu.Store(m.CPU, 0x2000, 0x99)
	if m.CPU.Memory[0x2000] != 0x99 {
		t.Fatal("bank 0 leaves the window on main")
	}
	// PAGE2 picks the shown page, not the window.
	cpu.Store(m.CPU, computer.BankSel, 0x02)
	cpu.Store(m.CPU, computer.Page2Sw, 0)
	cpu.Store(m.CPU, 0x2001, 0x12)
	if m.Banks[1][1] != 0x12 || m.Shown() != &m.Banks[2] || m.ShownBank() != computer.Hires2 {
		t.Fatal("PAGE2 changed the window")
	}
	if m.Bank(0) != nil || m.Bank(4) != nil || m.BankSelect() != 0x02 {
		t.Fatal("Bank bounds")
	}
}

func TestC000IsPlainRAM(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	cpu.Store(m.CPU, 0xc005, 0x5a)
	if m.CPU.Memory[0xc005] != 0x5a || m.Banks[1][0] != 0 {
		t.Fatalf("$C005 %02X aux %02X", m.CPU.Memory[0xc005], m.Banks[1][0])
	}
	cpu.Store(m.CPU, 0x2000, 0x11)
	if m.Banks[1][0] != 0 || m.CPU.Memory[0x2000] != 0x11 {
		t.Fatal("$C005 turned RAMWRT on")
	}
}

func TestIOPageSwitchesAndReads(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	cpu.Store(m.CPU, 0x0805, 0)
	cpu.Store(m.CPU, 0x2000, 0xaa)
	if m.Banks[1][0] != 0xaa || cpu.Load(m.CPU, 0x0814) != 0x80 {
		t.Fatalf("aux %02X status %02X", m.Banks[1][0], cpu.Load(m.CPU, 0x0814))
	}
	cpu.Load(m.CPU, 0x0855)
	if cpu.Load(m.CPU, 0x081c) != 0 {
		t.Fatal("reading $0855 flipped PAGE2")
	}
	if cpu.Load(m.CPU, 0x08f0) != 0 {
		t.Fatal("unused I/O byte reads nonzero")
	}
	cpu.Store(m.CPU, 0x08f0, 0x77)
	if cpu.Load(m.CPU, 0x08f0) != 0 {
		t.Fatal("unused I/O byte kept a store")
	}
}

func TestROMStoresIgnored(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	for _, addr := range []uint16{0xd000, 0xe400, 0xf000, 0xffff} {
		was := m.CPU.Memory[addr]
		cpu.Store(m.CPU, addr, was^0xff)
		if m.CPU.Memory[addr] != was {
			t.Fatalf("$%04X changed", addr)
		}
	}
	// LDA #0, STA $F000, STA $CFFF, RTS
	copy(m.CPU.Memory[0xa000:], []byte{0xa9, 0x00, 0x8d, 0x00, 0xf0, 0x8d, 0xff, 0xcf, 0x60})
	m.CPU.Memory[0xcfff] = 0x99
	f000 := m.CPU.Memory[0xf000]
	result := computer.CallFromMemory(m.CPU, 0xa000, computer.HostedOptions{Limit: 100})
	if result.Stop != "rts" || m.CPU.Memory[0xf000] != f000 || m.CPU.Memory[0xcfff] != 0 {
		t.Fatalf("stop %q $F000 %02X $CFFF %02X", result.Stop, m.CPU.Memory[0xf000], m.CPU.Memory[0xcfff])
	}
}

func TestFirstFirmware(t *testing.T) {
	if _, bad := computer.FirstFirmware(0xa000, 0x3000); bad {
		t.Fatal("$A000-$CFFF flagged")
	}
	if addr, bad := computer.FirstFirmware(0xcfff, 2); !bad || addr != 0xd000 {
		t.Fatalf("$%04X %v", addr, bad)
	}
	if addr, bad := computer.FirstFirmware(0xffff, 2); !bad || addr != 0xffff {
		t.Fatalf("wrap $%04X %v", addr, bad)
	}
	var a, b [65536]byte
	if _, bad := computer.FirstFirmwareChange(&a, &b); bad {
		t.Fatal("no change flagged")
	}
	b[0xcfff], b[0xe000] = 1, 1
	if addr, bad := computer.FirstFirmwareChange(&a, &b); !bad || addr != 0xe000 {
		t.Fatalf("$%04X %v", addr, bad)
	}
	for addr := uint16(0x0800); addr != 0x0a00; addr++ {
		want := addr == 0x0802 || addr == 0x0803 || addr == 0x0804 || addr == 0x0805 || addr == 0x0854 || addr == 0x0855 || addr == 0x0870
		if computer.IsSwitch(addr) != want {
			t.Fatalf("IsSwitch $%04X", addr)
		}
	}
}

func TestMapperStatusAndRamRd(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if cpu.Load(m.CPU, computer.RamRdStat) != 0 || cpu.Load(m.CPU, computer.RamWrtSt) != 0 || cpu.Load(m.CPU, computer.Page2Stat) != 0 {
		t.Fatal("default status")
	}
	cpu.Store(m.CPU, computer.RamRdOn, 0)
	cpu.Store(m.CPU, computer.RamWrtOn, 0)
	cpu.Store(m.CPU, computer.Page2Sw, 0)
	if cpu.Load(m.CPU, computer.RamRdStat)&0x80 == 0 || cpu.Load(m.CPU, computer.RamWrtSt)&0x80 == 0 || cpu.Load(m.CPU, computer.Page2Stat)&0x80 == 0 {
		t.Fatal("on status")
	}
	cpu.Store(m.CPU, computer.BankSel, 0x06)
	m.Banks[1][32768] = 0x44
	if cpu.Load(m.CPU, 0x2000) != 0x44 {
		t.Fatalf("ramrd page2 %02X", cpu.Load(m.CPU, 0x2000))
	}
	cpu.Store(m.CPU, 0x9fff, 0x55)
	cpu.Store(m.CPU, computer.RamRdOff, 0)
	cpu.Store(m.CPU, computer.RamWrtOff, 0)
	cpu.Store(m.CPU, computer.Page1Sw, 0)
	if cpu.Load(m.CPU, computer.RamRdStat) != 0 {
		t.Fatal("rd off")
	}
	m.Banks[1][0] = 0x33
	cpu.Store(m.CPU, computer.BankSel, 0x02)
	cpu.Store(m.CPU, computer.RamRdOn, 0)
	if cpu.Load(m.CPU, 0x2000) != 0x33 {
		t.Fatalf("ramrd lo %02X", cpu.Load(m.CPU, 0x2000))
	}
	// Banks are a full 64KiB: the high half's last byte is offset 65535.
	cpu.Store(m.CPU, computer.BankSel, 0x06)
	if cpu.Load(m.CPU, 0x9fff) != 0x55 || m.Banks[1][65535] != 0x55 {
		t.Fatalf("tail %02X", cpu.Load(m.CPU, 0x9fff))
	}
}

func TestGraphThenText(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	jsrKernal(t, m, 0xffc3, 64)
	jsrKernal(t, m, 0xffc0, 64)
	if m.CPU.Memory[0x28] != 0 {
		t.Fatalf("$28 %02X", m.CPU.Memory[0x28])
	}
}

func TestUmul16(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0] = 2
	m.CPU.Memory[1] = 0
	m.CPU.Memory[2] = 3
	m.CPU.Memory[3] = 0
	jsrKernal(t, m, 0xffb0, 200000)
	if m.CPU.Memory[4] != 6 || m.CPU.Memory[5] != 0 || m.CPU.Memory[6] != 0 || m.CPU.Memory[7] != 0 {
		t.Fatalf("%02X %02X %02X %02X", m.CPU.Memory[4], m.CPU.Memory[5], m.CPU.Memory[6], m.CPU.Memory[7])
	}
}

func TestUmulTimesOne(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0] = 7
	m.CPU.Memory[1] = 0
	m.CPU.Memory[2] = 1
	m.CPU.Memory[3] = 0
	jsrKernal(t, m, 0xffb0, 200000)
	if m.CPU.Memory[4] != 7 || m.CPU.Memory[5] != 0 || m.CPU.Memory[6] != 0 || m.CPU.Memory[7] != 0 {
		t.Fatalf("%02X %02X %02X %02X", m.CPU.Memory[4], m.CPU.Memory[5], m.CPU.Memory[6], m.CPU.Memory[7])
	}
}

func TestUmul256Square(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0] = 0
	m.CPU.Memory[1] = 1
	m.CPU.Memory[2] = 0
	m.CPU.Memory[3] = 1
	jsrKernal(t, m, 0xffb0, 200000)
	if m.CPU.Memory[4] != 0 || m.CPU.Memory[5] != 0 || m.CPU.Memory[6] != 1 || m.CPU.Memory[7] != 0 {
		t.Fatalf("%02X %02X %02X %02X", m.CPU.Memory[4], m.CPU.Memory[5], m.CPU.Memory[6], m.CPU.Memory[7])
	}
}

func TestUdiv1000By10(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[4] = 0xe8
	m.CPU.Memory[5] = 0x03
	m.CPU.Memory[6] = 0
	m.CPU.Memory[7] = 0
	m.CPU.Memory[0] = 0x0a
	m.CPU.Memory[1] = 0
	jsrKernal(t, m, 0xffb6, 200000)
	if m.CPU.Memory[4] != 0x64 || m.CPU.Memory[5] != 0 || m.CPU.Memory[6] != 0 || m.CPU.Memory[7] != 0 {
		t.Fatalf("quot/rem %02X %02X %02X %02X", m.CPU.Memory[4], m.CPU.Memory[5], m.CPU.Memory[6], m.CPU.Memory[7])
	}
	if m.CPU.C {
		t.Fatal("carry")
	}
}

func TestUdivByZero(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[4] = 1
	m.CPU.Memory[0] = 0
	m.CPU.Memory[1] = 0
	jsrKernal(t, m, 0xffb6, 200000)
	if m.CPU.Memory[4] != 1 {
		t.Fatalf("$04 %02X", m.CPU.Memory[4])
	}
	if !m.CPU.C {
		t.Fatal("carry")
	}
}

func TestSdivNegOverPos(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[4] = 0xfe
	m.CPU.Memory[5] = 0xff
	m.CPU.Memory[6] = 0xff
	m.CPU.Memory[7] = 0xff
	m.CPU.Memory[0] = 2
	m.CPU.Memory[1] = 0
	jsrKernal(t, m, 0xffb9, 200000)
	if m.CPU.Memory[4] != 0xff || m.CPU.Memory[5] != 0xff {
		t.Fatalf("%02X %02X", m.CPU.Memory[4], m.CPU.Memory[5])
	}
	if m.CPU.C {
		t.Fatal("carry")
	}
}

func TestUsqrt100(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0] = 100
	m.CPU.Memory[1] = 0
	jsrKernal(t, m, 0xffbc, 200000)
	if m.CPU.Memory[0] != 10 || m.CPU.Memory[1] != 0 {
		t.Fatalf("%02X %02X", m.CPU.Memory[0], m.CPU.Memory[1])
	}
}

func TestFovalDiskCenter(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0x12] = 0x10
	m.CPU.Memory[0x13] = 0
	m.CPU.Memory[0x18] = 3
	m.CPU.Memory[0x19] = 0
	m.CPU.Memory[0x1a] = 3
	m.CPU.A = 0x0e
	m.CPU.Y = 0x10
	jsrKernal(t, m, 0xff00, 2000000)
	if m.Banks[1][16*320+16] != 0x0e {
		t.Fatalf("aux %02X", m.Banks[1][16*320+16])
	}
}

func TestFovalClipsNegative(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0x12] = 0
	m.CPU.Memory[0x13] = 0
	m.CPU.Memory[0x18] = 5
	m.CPU.Memory[0x19] = 0
	m.CPU.Memory[0x1a] = 5
	m.CPU.A = 1
	m.CPU.Y = 0
	jsrKernal(t, m, 0xff00, 2000000)
	if m.Banks[1][0] != 1 {
		t.Fatalf("origin %02X", m.Banks[1][0])
	}
	if m.Banks[1][319] != 0 {
		t.Fatalf("wrapped %02X", m.Banks[1][319])
	}
}

func TestSmulNegative(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0] = 0xfe
	m.CPU.Memory[1] = 0xff
	m.CPU.Memory[2] = 3
	m.CPU.Memory[3] = 0
	jsrKernal(t, m, 0xffb3, 200000)
	if m.CPU.Memory[4] != 0xfa || m.CPU.Memory[5] != 0xff || m.CPU.Memory[6] != 0xff || m.CPU.Memory[7] != 0xff {
		t.Fatalf("%02X %02X %02X %02X", m.CPU.Memory[4], m.CPU.Memory[5], m.CPU.Memory[6], m.CPU.Memory[7])
	}
}

func TestHlineCopiesRow(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0x1000] = 0x11
	m.CPU.Memory[0x1001] = 0x22
	m.CPU.Memory[0x1002] = 0x33
	m.CPU.Memory[0x12] = 1
	m.CPU.Memory[0x13] = 0
	m.CPU.Memory[0x14] = 3
	m.CPU.Memory[0x15] = 0
	m.CPU.Memory[0x16] = 0x00
	m.CPU.Memory[0x17] = 0x10
	m.CPU.Y = 0
	jsrKernal(t, m, 0xffcc, 200000)
	if m.Banks[1][0] != 0 || m.Banks[1][1] != 0x11 || m.Banks[1][2] != 0x22 || m.Banks[1][3] != 0x33 {
		t.Fatalf("%02X %02X %02X %02X", m.Banks[1][0], m.Banks[1][1], m.Banks[1][2], m.Banks[1][3])
	}
}

func TestHlineNoopBadY(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.Banks[1][0] = 0xaa
	m.CPU.Memory[0x12] = 0
	m.CPU.Memory[0x13] = 0
	m.CPU.Memory[0x14] = 1
	m.CPU.Memory[0x15] = 0
	m.CPU.Memory[0x16] = 0x00
	m.CPU.Memory[0x17] = 0x10
	m.CPU.Memory[0x1000] = 0x01
	m.CPU.Y = 200
	jsrKernal(t, m, 0xffcc, 200000)
	if m.Banks[1][0] != 0xaa {
		t.Fatalf("%02X", m.Banks[1][0])
	}
}

func TestHlineCrossesPage2(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0x1000] = 0x7e
	m.CPU.Memory[0x1001] = 0x7f
	m.CPU.Memory[0x12] = 127
	m.CPU.Memory[0x13] = 0
	m.CPU.Memory[0x14] = 2
	m.CPU.Memory[0x15] = 0
	m.CPU.Memory[0x16] = 0x00
	m.CPU.Memory[0x17] = 0x10
	m.CPU.Y = 102
	jsrKernal(t, m, 0xffcc, 200000)
	if m.Banks[1][32767] != 0x7e || m.Banks[1][32768] != 0x7f {
		t.Fatalf("%02X %02X", m.Banks[1][32767], m.Banks[1][32768])
	}
}

func TestHplotOriginAndCorner(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0x12] = 0
	m.CPU.Memory[0x13] = 0
	m.CPU.Y = 0
	m.CPU.A = 0x1a
	jsrKernal(t, m, 0xffc9, 200000)
	if m.Banks[1][0] != 0x1a {
		t.Fatalf("origin %02X", m.Banks[1][0])
	}
	m.CPU.Memory[0x12] = 0x3f
	m.CPU.Memory[0x13] = 0x01
	m.CPU.Y = 199
	m.CPU.A = 0x02
	jsrKernal(t, m, 0xffc9, 200000)
	if m.Banks[1][63999] != 0x02 {
		t.Fatalf("corner %02X", m.Banks[1][63999])
	}
}

func TestHplotOffScreen(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0x12] = 0x40
	m.CPU.Memory[0x13] = 0x01
	m.CPU.Y = 0
	m.CPU.A = 0x03
	jsrKernal(t, m, 0xffc9, 200000)
	if m.Banks[1][0] != 0 {
		t.Fatalf("%02X", m.Banks[1][0])
	}
}

func TestBclsClearsAuxOnly(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.Banks[1][0] = 0xff
	m.Banks[1][63999] = 0xff
	m.Text()[0x0400] = 'Z'
	jsrKernal(t, m, 0xffc6, 4000000)
	if m.Banks[1][0] != 0 || m.Banks[1][63999] != 0 {
		t.Fatalf("%02X %02X", m.Banks[1][0], m.Banks[1][63999])
	}
	if m.Text()[0x0400] != 'Z' {
		t.Fatalf("glyph %q", m.Text()[0x0400])
	}
}

func TestBcopyPageTwoOverPageOne(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	cpu.Store(m.CPU, computer.BankSel, 0x03)
	m.Banks[2][0], m.Banks[2][63999] = 0x11, 0x22
	m.Banks[1][0] = 0xff
	m.Text()[0x0400] = 'Z'
	before := m.CPU.Cycles
	jsrKernal(t, m, 0xfff0, 4000000)
	if m.Banks[1][0] != 0x11 || m.Banks[1][63999] != 0x22 {
		t.Fatalf("page 1 %02X %02X", m.Banks[1][0], m.Banks[1][63999])
	}
	if m.Banks[2][0] != 0x11 || m.Banks[2][63999] != 0x22 {
		t.Fatal("source page changed")
	}
	if m.Text()[0x0400] != 'Z' {
		t.Fatal("text bank changed")
	}
	if cpu.Load(m.CPU, computer.BankSel) != 0x03 {
		t.Fatal("BANKSEL changed")
	}
	if got := m.CPU.Cycles - before; got > 100 {
		t.Fatalf("BCOPY cost %d cycles", got)
	}
}

func TestBcopyPageOneSavedToPageTwo(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.Banks[1][100] = 0x33
	m.Banks[2][100] = 0xff
	jsrKernal(t, m, 0xfff0, 4000000)
	if m.Banks[2][100] != 0x33 {
		t.Fatalf("page 2 %02X", m.Banks[2][100])
	}
}

func TestBcopyTextBankSelectionDoesNothing(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	for _, sel := range []byte{0x00, 0x01, 0x04, 0x05} {
		cpu.Store(m.CPU, computer.BankSel, sel)
		m.Banks[1][0], m.Banks[2][0] = 0xff, 0xee
		text := m.Text()[0x0400]
		jsrKernal(t, m, 0xfff0, 4000000)
		if m.Banks[1][0] != 0xff || m.Banks[2][0] != 0xee || m.Text()[0x0400] != text {
			t.Fatalf("BANKSEL %02X changed memory", sel)
		}
	}
}

func TestSetpalSlot255(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[0xa000] = 0x51
	m.CPU.Memory[0xa001] = 0x52
	m.CPU.Memory[0xa002] = 0x53
	m.CPU.Memory[0xa003] = 0x54
	m.CPU.Memory[0x0a] = 0x00
	m.CPU.Memory[0x0b] = 0xa0
	m.CPU.X = 0xff
	before := m.Text()[0x1700]
	jsrKernal(t, m, 0xffde, 200000)
	if m.Text()[0x16fc] != 0x51 || m.Text()[0x16ff] != 0x54 {
		t.Fatalf("%02X %02X", m.Text()[0x16fc], m.Text()[0x16ff])
	}
	if m.Text()[0x1700] != before {
		t.Fatalf("$1700 %02X", m.Text()[0x1700])
	}
}

func TestDotsPausesAtRDKEY(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "dots.asm")); err != nil {
		t.Fatal(err)
	}
	result := computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	if result.Stop != "pause" || m.CPU.PC != computer.KeyWait {
		t.Fatalf("stop %q pc $%04X", result.Stop, m.CPU.PC)
	}
}

func TestMandelBreaksAfterRow(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "mandel.asm")); err != nil {
		t.Fatal(err)
	}
	result := computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 16000000})
	if result.Stop != "brk" {
		t.Fatalf("stop %q pc $%04X", result.Stop, m.CPU.PC)
	}
	if m.CPU.Memory[0x28] != 1 {
		t.Fatalf("$28 %02X", m.CPU.Memory[0x28])
	}
	var painted int
	for x := 0; x < 320; x++ {
		if m.Banks[1][x] != 0 {
			painted++
		}
	}
	if painted < 16 {
		t.Fatalf("row0 painted %d", painted)
	}
}

// countAux counts color pixels on hires page 1 (bank 2).
func countAux(m *computer.Computer, color byte) int { return countBank(m, 1, color) }

// countBank counts color pixels in m.Banks[idx] (idx 1 is hires page 1,
// idx 2 is hires page 2).
func countBank(m *computer.Computer, idx int, color byte) int {
	n := 0
	for i := 0; i < 64000; i++ {
		if m.Banks[idx][i] == color {
			n++
		}
	}
	return n
}

func TestOrbitsFirstFramePaintsSun(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	result := computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	if result.Stop != "brk" {
		t.Fatalf("stop %q pc $%04X", result.Stop, m.CPU.PC)
	}
	if countAux(m, 14) == 0 {
		t.Fatal("no sun pixels on page 1")
	}
	if countBank(m, 2, 14) == 0 {
		t.Fatal("no sun pixels on page 2")
	}
	if m.Banks[1][100*320+100] != 14 || m.Banks[2][100*320+100] != 14 {
		t.Fatal("sun center missing from a page")
	}
}

func TestOrbitsTitleIsGreenOnBothPages(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	const titleSlot = 12
	// "G" is the first glyph at x 8, y 4; "2" ends the title 19 cells later.
	for _, bank := range []int{1, 2} {
		if countBank(m, bank, titleSlot) < 40 {
			t.Fatalf("bank %d has %d title pixels", bank+1, countBank(m, bank, titleSlot))
		}
		for y := 0; y < 4; y++ {
			for x := 0; x < 320; x++ {
				if m.Banks[bank][y*320+x] == titleSlot {
					t.Fatalf("title pixel above row 4 at (%d,%d)", x, y)
				}
			}
		}
		for x := 8 + 20*8; x < 320; x++ {
			if m.Banks[bank][4*320+x] == titleSlot {
				t.Fatalf("title runs past 20 characters at x=%d", x)
			}
		}
	}
	if got := m.Text()[0x1300+titleSlot*4+1]; got != 255 {
		t.Fatalf("title green channel %d", got)
	}
}

// dateMatches reports whether page 1 shows text in the lower right corner
// at x 256, y 188, drawn from the font in the text bank with ink slot 12 on
// a black background.
func dateMatches(m *computer.Computer, text string) bool {
	for i, ch := range []byte(text) {
		for row := 0; row < 8; row++ {
			bits := m.Banks[0][0xf800+int(ch-0x20)*8+row]
			for col := 0; col < 8; col++ {
				want := byte(0)
				if bits&(0x80>>col) != 0 {
					want = 12
				}
				got := m.Banks[1][(188+row)*320+256+i*8+col]
				if got != want {
					return false
				}
			}
		}
	}
	return true
}

func TestOrbitsShowsMissionDate(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	if !dateMatches(m, "1977-08") {
		t.Fatal("first frame does not show 1977-08")
	}
	// Mission clock at 2 years and 100/256: 1977-08-20 plus that is 1980-01.
	pc := m.CPU.PC
	m.CPU.Memory[0x74], m.CPU.Memory[0x75], m.CPU.Memory[0x76] = 0, 100, 2
	computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
	if !dateMatches(m, "1980-01") {
		t.Fatal("clock 2y+100/256 does not show 1980-01")
	}
	// 23 years on, the year passes 1999.
	pc = m.CPU.PC
	m.CPU.Memory[0x74], m.CPU.Memory[0x75], m.CPU.Memory[0x76] = 0, 0, 23
	computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
	if !dateMatches(m, "2000-08") {
		t.Fatal("clock 23y does not show 2000-08")
	}
}

// pageText decodes n 8x8 cells on page 1 from (x, 188) by matching each cell
// to a font glyph drawn with ink slot 12 on black. A cell that matches no
// glyph reads as '?', so stray pixels make the text fail to compare.
func pageText(m *computer.Computer, x, n int) string {
	out := make([]byte, n)
	for i := range out {
		out[i] = '?'
		for ch := 0x20; ch <= 0x7e; ch++ {
			match := true
			for row := 0; row < 8 && match; row++ {
				bits := m.Banks[0][0xf800+(ch-0x20)*8+row]
				for col := 0; col < 8; col++ {
					want := byte(0)
					if bits&(0x80>>col) != 0 {
						want = 12
					}
					if m.Banks[1][(188+row)*320+x+i*8+col] != want {
						match = false
						break
					}
				}
			}
			if match {
				out[i] = byte(ch)
				break
			}
		}
	}
	return string(out)
}

// TestOrbitsLabelsLaunchAndEncounters runs to 14 years and checks the lower
// left label: Launch, then each planet with the date shown at that turn,
// each cleared one mission year after it was drawn, with nothing left over.
func TestOrbitsLabelsLaunchAndEncounters(t *testing.T) {
	type event struct {
		text string // label text without trailing spaces
		date string // lower right date on the same frame
		tm   int    // mission clock, years x 256
	}
	var events []event
	prev := "<none>"
	voyagerRun(t, func(m *computer.Computer, frame, tm int) bool {
		cur := strings.TrimRight(pageText(m, 8, 15), " ")
		if cur != prev {
			events = append(events, event{cur, pageText(m, 256, 7), tm})
			prev = cur
		}
		return tm < 14*256
	})
	names := []string{"Launch", "Jupiter", "Saturn", "Uranus", "Neptune"}
	// Each label, then a blank, in order.
	if len(events) != 2*len(names) {
		t.Fatalf("%d label changes, want %d: %+v", len(events), 2*len(names), events)
	}
	if events[0].text != "Launch 1977-08" {
		t.Fatalf("first label %q", events[0].text)
	}
	for i, name := range names {
		label, blank := events[2*i], events[2*i+1]
		if label.text != name+" "+label.date {
			t.Fatalf("label %q, want %q and the date %q", label.text, name, label.date)
		}
		if blank.text != "" {
			t.Fatalf("after %s the label reads %q, want it cleared", name, blank.text)
		}
		if d := blank.tm - label.tm; d < 256 || d > 258 {
			t.Fatalf("%s label lasted %d/256 years, want one year", name, d)
		}
	}
}

// TestOrbitsVoyagerEscapesRight checks the quarter-turned view: after Neptune
// Voyager is right of the Sun and still on screen at 13 and 20 years.
func TestOrbitsVoyagerEscapesRight(t *testing.T) {
	seen13, seen20 := false, false
	voyagerRun(t, func(m *computer.Computer, frame, tm int) bool {
		off := m.CPU.Memory[0x79] != 0
		switch {
		case tm >= 13*256 && !seen13:
			seen13 = true
			if p := voyagerAt(m); off || p.x <= 100 || p.x > 319 {
				t.Fatalf("at 13 years Voyager is at (%d,%d), off %v", p.x, p.y, off)
			}
		case tm >= 20*256 && !seen20:
			seen20 = true
			if p := voyagerAt(m); off || p.x <= 100 || p.x > 319 {
				t.Fatalf("at 20 years Voyager is at (%d,%d), off %v", p.x, p.y, off)
			}
		}
		return tm < 20*256+1
	})
	if !seen13 || !seen20 {
		t.Fatal("run ended before 20 years")
	}
}

func TestOrbitsSunIsDisk(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	if m.Banks[1][100*320+100] != 14 {
		t.Fatalf("center %02X", m.Banks[1][100*320+100])
	}
	if m.Banks[1][104*320+104] == 14 {
		t.Fatal("sun bbox corner filled")
	}
}

func TestOrbitsBodySizes(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	sun, jup, earth := countAux(m, 14), countAux(m, 8), countAux(m, 3)
	if sun <= jup || jup <= earth {
		t.Fatalf("sun %d jup %d earth %d", sun, jup, earth)
	}
	if countAux(m, 2) == 0 || countAux(m, 11) == 0 || countAux(m, 9) == 0 || countAux(m, 10) == 0 {
		t.Fatal("missing Mars, Saturn, Uranus, or Neptune")
	}
	// Mercury and Venus are gone: their old palette slots are unused.
	if countAux(m, 6) != 0 || countAux(m, 7) != 0 {
		t.Fatal("inner planet colors drawn")
	}
}

func TestOrbitsVoyagerGreen(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	// At launch Voyager sits under Earth's disk on page 1, but it is on
	// page 2, where the trail is kept.
	if countBank(m, 2, 5) == 0 {
		t.Fatal("no voyager pixel on page 2")
	}
	pc := m.CPU.PC
	for i := 0; i < 30; i++ {
		result := computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
		if result.Stop != "brk" {
			t.Fatalf("step %d stop %q", i, result.Stop)
		}
		pc = m.CPU.PC
	}
	if countAux(m, 5) == 0 {
		t.Fatal("voyager trail not on page 1")
	}
	if countBank(m, 2, 5) < 8 {
		t.Fatalf("trail has %d pixels after 30 frames", countBank(m, 2, 5))
	}
}

// TestOrbitsPlanetsStayOffPageTwo checks the planets are drawn on page 1
// only, so page 2 keeps just the Sun and the trail.
func TestOrbitsPlanetsStayOffPageTwo(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	pc := uint16(0x0A00)
	for i := 0; i < 2; i++ {
		computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
		pc = m.CPU.PC
	}
	for _, color := range []byte{3, 2, 8, 11, 9, 10} {
		if countBank(m, 2, color) != 0 {
			t.Fatalf("planet color %d on page 2", color)
		}
		if countAux(m, color) == 0 {
			t.Fatalf("planet color %d missing from page 1", color)
		}
	}
}

func TestOrbitsEarthOnScreenAfterSteps(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	pc := uint16(0x0A00)
	for i := 0; i < 8; i++ {
		result := computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
		if result.Stop != "brk" {
			t.Fatalf("step %d stop %q", i, result.Stop)
		}
		pc = m.CPU.PC
	}
	if countAux(m, 3) == 0 {
		t.Fatal("earth left the bitmap")
	}
}

func TestOrbitsFrameFitsOneMinuteYear(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	afterFirst := m.CPU.Cycles
	computer.CallFromMemory(m.CPU, m.CPU.PC, computer.HostedOptions{Limit: 4000000})
	delta := m.CPU.Cycles - afterFirst
	// 65536/STEPL frames per year; at 1023000 Hz a one-minute year is 61.4
	// million cycles, so STEPL/STEPH assume about 107000 cycles per frame.
	if delta < 98000 || delta > 116000 {
		t.Fatalf("frame cycles %d (STEPL/STEPH assume ~107000 for a 1 minute year)", delta)
	}
}

func TestOrbitsKeylatText(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	m.CPU.Memory[0x27] = 0x80
	result := computer.CallFromMemory(m.CPU, m.CPU.PC, computer.HostedOptions{Limit: 4000000})
	if result.Stop != "rts" {
		t.Fatalf("stop %q", result.Stop)
	}
	if m.CPU.Memory[0x28] != 0 {
		t.Fatalf("$28 %02X", m.CPU.Memory[0x28])
	}
}

// voyagerRun steps orbits.asm frame by frame and calls each with the
// mission clock T (years x 256) at every BRK, until each returns false.
func voyagerRun(t *testing.T, each func(m *computer.Computer, frame, tm int) bool) {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	pc := uint16(0x0A00)
	for frame := 0; ; frame++ {
		result := computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
		if result.Stop != "brk" {
			t.Fatalf("frame %d stop %q", frame, result.Stop)
		}
		pc = m.CPU.PC
		mem := &m.CPU.Memory
		if !each(m, frame, int(mem[0x75])|int(mem[0x76])<<8) {
			return
		}
	}
}

type pixel struct{ x, y int }

func (p pixel) dist(q pixel) float64 {
	dx, dy := float64(p.x-q.x), float64(p.y-q.y)
	return math.Sqrt(dx*dx + dy*dy)
}

func voyagerAt(m *computer.Computer) pixel {
	mem := &m.CPU.Memory
	return pixel{int(mem[0x5e]) | int(mem[0x5f])<<8, int(mem[0x60])}
}

// Planet index in the 6502's per-planet zero-page arrays: PXL $A4, PXH $AA,
// PYV $68. Earth 0, Mars 1, Jupiter 2, Saturn 3, Uranus 4, Neptune 5.
func planetPixel(mem *[65536]byte, i int) (int, int) {
	return int(mem[0xa4+i]) | int(mem[0xaa+i])<<8, int(mem[0x68+i])
}

// encounter tracks one flyby planet's closest pass inside its window.
type encounter struct {
	lo, hi, minAU float64
	at            pixel // Voyager's pixel at closest approach
	px            float64
}

// TestOrbitsVoyagerMission flies orbits.asm to 12.5 years beside the Go
// model. The 6502 must match the model every frame; the model then gives
// the distances and speeds in AU that the pixels cannot.
func TestOrbitsVoyagerMission(t *testing.T) {
	c := loadOrbitsConsts(t)
	model := newOrbitsModel(&c)
	var enc [nFly]*encounter
	for k, g := range giants {
		enc[k] = &encounter{lo: g.real - 0.05, hi: g.real + 0.05, minAU: math.Inf(1)}
	}
	radius := [nFly]float64{3, 2, 2, 2} // prad of Jupiter .. Neptune
	var launch, last pixel
	var lastR float64
	var page2 []byte // hires page 2 at 12.5 years: the Sun and the trail
	var lastCycles, cost2, cost125 uint64
	voyagerRun(t, func(m *computer.Computer, frame, _ int) bool {
		mem := &m.CPU.Memory
		x, y, vx, vy, px, py, off := orbitsState(mem)
		if x != model.x || y != model.y || vx != model.vx || vy != model.vy ||
			off != model.off || (!off && (px != model.posX || py != model.posY)) {
			t.Fatalf("frame %d: 6502 (%d,%d) v (%d,%d) px (%d,%d) off %v; model (%d,%d) v (%d,%d) px (%d,%d) off %v",
				frame, x, y, vx, vy, px, py, off, model.x, model.y, model.vx, model.vy, model.posX, model.posY, model.off)
		}
		for i := 0; i < nPlanets; i++ {
			gx, gy := model.planetPx(i)
			if hx, hy := planetPixel(mem, i); hx != gx || hy != gy {
				t.Fatalf("frame %d planet %d: 6502 (%d,%d) model (%d,%d)", frame, i, hx, hy, gx, gy)
			}
		}
		v := pixel{px, py}
		yr := model.years()
		if frame > 0 {
			switch d := m.CPU.Cycles - lastCycles; {
			case frame == 2:
				cost2 = d
			case yr >= 12.5 && cost125 == 0:
				cost125 = d
			}
		}
		lastCycles = m.CPU.Cycles
		if frame == 0 {
			launch = v
		} else if !off && (abs(v.x-last.x) > 1 || abs(v.y-last.y) > 1) {
			t.Fatalf("frame %d (%.3f yr): Voyager jumped %v -> %v", frame, yr, last, v)
		}
		last = v
		for k, e := range enc {
			if yr < e.lo || yr > e.hi {
				continue
			}
			if d := model.distAU(plJupiter + k); d < e.minAU {
				gx, gy := model.planetPx(plJupiter + k)
				e.minAU, e.at, e.px = d, v, v.dist(pixel{gx, gy})
			}
		}
		if yr >= 12.5 {
			r := float64(model.r) / 256
			if sp := model.speedAUyr(); sp < 3.2*0.85 || sp > 3.2*1.15 || r <= lastR {
				t.Fatalf("at %.3f yr: %.2f AU/yr at %.2f AU (was %.2f AU)", yr, sp, r, lastR)
			}
			page2 = append([]byte(nil), m.Banks[2][:64000]...)
			return false
		}
		lastR = float64(model.r) / 256
		model.step()
		return true
	})
	for k, e := range enc {
		if e.minAU > 0.05 || e.px > radius[k]+1 {
			t.Fatalf("%s: closest %.4f AU, %.1f px, in %.2f-%.2f yr", giants[k].name, e.minAU, e.px, e.lo, e.hi)
		}
	}
	// Exactly one turn per flyby planet.
	for k, f := range model.turn {
		if f < 0 {
			t.Fatalf("%s: no flyby turn", giants[k].name)
		}
	}
	// The trail on page 2 holds launch and the four encounters.
	near := func(p pixel) bool {
		for dy := -2; dy <= 2; dy++ {
			for dx := -2; dx <= 2; dx++ {
				x, y := p.x+dx, p.y+dy
				if x >= 0 && x < 320 && y >= 0 && y < 200 && page2[y*320+x] == 5 {
					return true
				}
			}
		}
		return false
	}
	if !near(launch) {
		t.Fatalf("trail misses launch %v", launch)
	}
	for k, e := range enc {
		if !near(e.at) {
			t.Fatalf("trail misses the %s encounter at %v", giants[k].name, e.at)
		}
	}
	// Frames cost the same at 12.5 years as at the start: no trail walk.
	if d := float64(cost125)/float64(cost2) - 1; d > 0.05 || d < -0.05 {
		t.Fatalf("frame cost %d at 12.5 yr vs %d at frame 2", cost125, cost2)
	}
}

func abs(v int) int {
	if v < 0 {
		return -v
	}
	return v
}

// TestOrbitsFlybys checks each turn: Jupiter and Saturn speed Voyager up,
// and every turn keeps the planet-relative speed.
func TestOrbitsFlybys(t *testing.T) {
	c := loadOrbitsConsts(t)
	m := newOrbitsModel(&c)
	for k := 0; k < nFly; k++ {
		before, rel := 0.0, 0.0
		for m.turn[k] < 0 {
			if m.years() > 13 {
				t.Fatalf("no flyby of %s", giants[k].name)
			}
			before, rel = m.speedAUyr(), m.relSpeedAUyr(plJupiter+k)
			m.step()
		}
		// The turn happens inside step; compare the velocities around it.
		after := m.relSpeedAUyr(plJupiter + k)
		if math.Abs(after-rel)/rel > 0.01 {
			t.Fatalf("%s: relative speed %.3f -> %.3f AU/yr", giants[k].name, rel, after)
		}
		if k < 2 && m.speedAUyr() <= before {
			t.Fatalf("%s: heliocentric %.3f -> %.3f AU/yr", giants[k].name, before, m.speedAUyr())
		}
	}
}

// TestOrbitsSquareRootScale checks Neptune's whole orbit is on screen and
// Voyager uses the same 17 px per √AU.
func TestOrbitsSquareRootScale(t *testing.T) {
	c := loadOrbitsConsts(t)
	m := newOrbitsModel(&c)
	for a := 0; a < 65536; a += 64 {
		m.ph[plNeptune] = uint32(a) << 8
		x, y := m.planetPx(plNeptune)
		if d := math.Hypot(float64(x-100), float64(y-100)); math.Abs(d-93) > 1 {
			t.Fatalf("Neptune at angle %d: %.2f px from the Sun", a, d)
		}
		if x-2 < 0 || x+2 > 319 || y-2 < 0 || y+2 > 199 {
			t.Fatalf("Neptune disk at (%d,%d) leaves the bitmap", x, y)
		}
	}
	for _, deg := range []float64{0, 37, 90, 145, 180, 270, 333} {
		th := deg * math.Pi / 180
		m.x, m.y = int32(16*math.Cos(th)*(1<<24)), int32(16*math.Sin(th)*(1<<24))
		m.geom()
		m.display()
		if d := math.Hypot(float64(m.posX-100), float64(m.posY-100)); math.Abs(d-68) > 1 {
			t.Fatalf("16 AU at %.0f°: %.2f px", deg, d)
		}
	}
}

// TestOrbitsPlanetPeriods checks the outer planets' steps against their
// real periods.
func TestOrbitsPlanetPeriods(t *testing.T) {
	c := loadOrbitsConsts(t)
	for k, g := range giants {
		got := float64(1<<24) / float64(c.steps[plJupiter+k]) * float64(c.stepE) / 65536
		if math.Abs(got-g.period)/g.period > 0.005 {
			t.Fatalf("%s: %.3f yr, want %.3f", g.name, got, g.period)
		}
	}
}

// palette returns text bank palette slot n as RGBA.
func palette(m *computer.Computer, n int) [4]byte {
	base := text.PaletteBase + n*text.PaletteEntryBytes
	t := m.Text()
	return [4]byte{t[base], t[base+1], t[base+2], t[base+3]}
}

// composite is the picture the display would paint now.
func composite(m *computer.Computer) *image.RGBA {
	return display.FormatBitmap(m.Text(), m.Shown(), m.Other())
}

func rgbNear(got color.RGBA, r, g, b int, tol int) bool {
	d := func(a byte, want int) bool { x := int(a) - want; return x >= -tol && x <= tol }
	return got.A == 255 && d(got.R, r) && d(got.G, g) && d(got.B, b)
}

func TestOrbitsPlanetsAreHalfAlpha(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	if _, err := load.File(m.CPU, filepath.Join("..", "..", "examples", "orbits.asm")); err != nil {
		t.Fatal(err)
	}
	computer.CallFromMemory(m.CPU, 0x0A00, computer.HostedOptions{Limit: 4000000})
	for _, slot := range []int{3, 2, 8, 11, 9, 10} { // Earth .. Neptune
		if a := palette(m, slot)[3]; a != 128 {
			t.Fatalf("planet slot %d alpha %d", slot, a)
		}
	}
	for _, slot := range []int{14, 5} { // Sun, Voyager
		if a := palette(m, slot)[3]; a != 255 {
			t.Fatalf("slot %d alpha %d", slot, a)
		}
	}
	// The Sun and trail stay opaque.
	sun := palette(m, 14)
	if px := composite(m).RGBAAt(100, 100); px != (color.RGBA{R: sun[0], G: sun[1], B: sun[2], A: 255}) {
		t.Fatalf("Sun pixel %v", px)
	}
	// A planet over black is half its palette color: Mars is far from the
	// trail, so page 2 is index 0 beneath it.
	mem := &m.CPU.Memory
	mx, my := planetPixel(mem, plMars)
	if m.Banks[2][my*320+mx] != 0 || m.Banks[1][my*320+mx] != 2 {
		t.Fatalf("Mars at (%d,%d): page 2 %d page 1 %d", mx, my, m.Banks[2][my*320+mx], m.Banks[1][my*320+mx])
	}
	mars := palette(m, 2)
	if px := composite(m).RGBAAt(mx, my); !rgbNear(px, int(mars[0])/2, int(mars[1])/2, int(mars[2])/2, 2) {
		t.Fatalf("Mars pixel %v from %v", px, mars)
	}
}

// TestOrbitsTrailShowsThroughJupiter runs to Voyager's Jupiter encounter and
// finds a pixel of Jupiter's disk that lies over the trail.
func TestOrbitsTrailShowsThroughJupiter(t *testing.T) {
	c := loadOrbitsConsts(t)
	model := newOrbitsModel(&c)
	found := false
	voyagerRun(t, func(m *computer.Computer, frame, _ int) bool {
		model.step()
		if model.years() < 1.8 {
			return true
		}
		mem := &m.CPU.Memory
		jx, jy := planetPixel(mem, plJupiter)
		img := composite(m)
		for dy := -3; dy <= 3; dy++ {
			for dx := -3; dx <= 3; dx++ {
				x, y := jx+dx, jy+dy
				if dx*dx+dy*dy > 9 || x < 0 || x > 319 || y < 0 || y > 199 {
					continue
				}
				if m.Banks[1][y*320+x] != 8 || m.Banks[2][y*320+x] != 5 {
					continue
				}
				jup, voy := palette(m, 8), palette(m, 5)
				if px := img.RGBAAt(x, y); !rgbNear(px, (int(jup[0])+int(voy[0]))/2, (int(jup[1])+int(voy[1]))/2, (int(jup[2])+int(voy[2]))/2, 2) {
					t.Fatalf("frame %d pixel (%d,%d) = %v, want Jupiter %v and Voyager %v averaged", frame, x, y, px, jup, voy)
				}
				found = true
			}
		}
		return !found && model.years() < 2.0
	})
	if !found {
		t.Fatal("the trail never showed through Jupiter")
	}
}

func TestOrbitsPage2SwapsTheLayers(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	copy(m.Text()[text.PaletteBase+5*4:], []byte{200, 100, 0, 128})
	copy(m.Text()[text.PaletteBase+6*4:], []byte{0, 0, 200, 255})
	m.Banks[1][0], m.Banks[2][0] = 5, 6
	if px := composite(m).RGBAAt(0, 0); !rgbNear(px, 100, 50, 100, 1) {
		t.Fatalf("PAGE2 off %v", px)
	}
	cpu.Store(m.CPU, computer.Page2Sw, 0)
	if px := composite(m).RGBAAt(0, 0); !rgbNear(px, 0, 0, 200, 1) {
		t.Fatalf("PAGE2 on %v", px)
	}
}

func TestUdivQuotientOverflowSetsCarry(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[6] = 2 // numerator $00020000, divisor 2: the quotient is $10000
	m.CPU.Memory[0] = 2
	jsrKernal(t, m, 0xffb6, 200000)
	if !m.CPU.C || m.CPU.Memory[4] != 0 || m.CPU.Memory[5] != 0 || m.CPU.Memory[6] != 2 || m.CPU.Memory[7] != 0 {
		t.Fatalf("C=%v bytes %v", m.CPU.C, m.CPU.Memory[4:8])
	}
}

func TestUdivHighWordBelowDivisorStillDivides(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[5] = 0xff // numerator $0001FF00 / 2 = $FF80, high word 1 < 2
	m.CPU.Memory[6] = 1
	m.CPU.Memory[0] = 2
	jsrKernal(t, m, 0xffb6, 200000)
	if m.CPU.C || m.CPU.Memory[4] != 0x80 || m.CPU.Memory[5] != 0xff || m.CPU.Memory[6] != 0 {
		t.Fatalf("C=%v bytes %v", m.CPU.C, m.CPU.Memory[4:8])
	}
}

func TestSdivQuotientOverflowSetsCarry(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	m.CPU.Memory[6] = 0xfe // numerator -$20000, divisor 2
	m.CPU.Memory[7] = 0xff
	m.CPU.Memory[0] = 2
	jsrKernal(t, m, 0xffb9, 200000)
	if !m.CPU.C {
		t.Fatalf("carry clear, bytes %v", m.CPU.Memory[4:8])
	}
}

func TestNewMatchesFreshAssembly(t *testing.T) {
	want := cpu.New()
	for _, source := range []func() (string, error){rom.Kernal, rom.Monitor, rom.Shell, rom.MonExt} {
		text, err := source()
		if err != nil {
			t.Fatal(err)
		}
		if _, err := assemble.Assemble(want, text); err != nil {
			t.Fatal(err)
		}
	}
	first, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	first.CPU.Memory[0xf000]++
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	for a := 0xd000; a <= 0xffff; a++ {
		if got := m.CPU.Memory[a]; got != want.Memory[a] {
			t.Fatalf("$%04X=$%02X want $%02X", a, got, want.Memory[a])
		}
	}
}

func TestProtectedCoversIOPageAndROM(t *testing.T) {
	for _, tc := range []struct {
		addr uint16
		want bool
	}{
		{0x07ff, false}, {0x0800, true}, {0x09ff, true}, {0x0a00, false},
		{0xcfff, false}, {0xd000, true}, {0xffff, true},
	} {
		if got := computer.Protected(tc.addr); got != tc.want {
			t.Fatalf("Protected($%04X) = %v", tc.addr, got)
		}
	}
	if addr, bad := computer.FirstFirmware(0x07ff, 2); !bad || addr != 0x0800 {
		t.Fatalf("$%04X %v", addr, bad)
	}
	if _, bad := computer.FirstFirmware(0x0a00, 0x100); bad {
		t.Fatal("$0A00 program space flagged")
	}
	var a, b [65536]byte
	b[0x0940] = 1
	if addr, bad := computer.FirstFirmwareChange(&a, &b); !bad || addr != 0x0940 {
		t.Fatalf("I/O page change $%04X %v", addr, bad)
	}
}

func TestStoresInUnassignedIOPageAndROMAreIgnored(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	rom := m.CPU.Memory[0xd000]
	cpu.Store(m.CPU, 0x0940, 0x55)
	cpu.Store(m.CPU, 0xd000, 0x55)
	if m.CPU.Memory[0x0940] != 0 || m.CPU.Memory[0xd000] != rom {
		t.Fatalf("$0940=%02X $D000=%02X", m.CPU.Memory[0x0940], m.CPU.Memory[0xd000])
	}
	cpu.Store(m.CPU, 0x0a00, 0x55)
	if m.CPU.Memory[0x0a00] != 0x55 {
		t.Fatal("$0A00 is RAM")
	}
}
