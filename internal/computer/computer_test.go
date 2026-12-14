package computer_test

import (
	"math"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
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
	cpu.Store(m.CPU, 0xd005, 0)
	cpu.Store(m.CPU, 0x2000, 0xaa)
	if m.Banks[1][0] != 0xaa || cpu.Load(m.CPU, 0xd014) != 0x80 {
		t.Fatalf("aux %02X status %02X", m.Banks[1][0], cpu.Load(m.CPU, 0xd014))
	}
	cpu.Load(m.CPU, 0xd055)
	if cpu.Load(m.CPU, 0xd01c) != 0 {
		t.Fatal("reading $D055 flipped PAGE2")
	}
	if cpu.Load(m.CPU, 0xd0f0) != 0 {
		t.Fatal("unused I/O byte reads nonzero")
	}
	cpu.Store(m.CPU, 0xd0f0, 0x77)
	if cpu.Load(m.CPU, 0xd0f0) != 0 {
		t.Fatal("unused I/O byte kept a store")
	}
}

func TestROMStoresIgnored(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	for _, addr := range []uint16{0xd100, 0xe400, 0xf000, 0xffff} {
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
	for addr := uint16(0xd000); addr != 0xd100; addr++ {
		want := addr == 0xd002 || addr == 0xd003 || addr == 0xd004 || addr == 0xd005 || addr == 0xd054 || addr == 0xd055 || addr == 0xd070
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
	result := computer.CallFromMemory(m.CPU, 0x0800, computer.HostedOptions{Limit: 4000000})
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
	result := computer.CallFromMemory(m.CPU, 0x0800, computer.HostedOptions{Limit: 16000000})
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

func countAux(m *computer.Computer, color byte) int {
	n := 0
	for i := 0; i < 64000; i++ {
		if m.Banks[1][i] == color {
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
	result := computer.CallFromMemory(m.CPU, 0x0800, computer.HostedOptions{Limit: 4000000})
	if result.Stop != "brk" {
		t.Fatalf("stop %q pc $%04X", result.Stop, m.CPU.PC)
	}
	if countAux(m, 14) == 0 {
		t.Fatal("no sun pixels")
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
	computer.CallFromMemory(m.CPU, 0x0800, computer.HostedOptions{Limit: 4000000})
	if m.Banks[1][100*320+160] != 14 {
		t.Fatalf("center %02X", m.Banks[1][100*320+160])
	}
	if m.Banks[1][104*320+164] == 14 {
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
	computer.CallFromMemory(m.CPU, 0x0800, computer.HostedOptions{Limit: 4000000})
	sun, jup, earth := countAux(m, 14), countAux(m, 8), countAux(m, 3)
	if sun <= jup || jup <= earth {
		t.Fatalf("sun %d jup %d earth %d", sun, jup, earth)
	}
	if countAux(m, 6) == 0 || countAux(m, 7) == 0 || countAux(m, 2) == 0 || countAux(m, 11) == 0 {
		t.Fatal("missing Mercury, Venus, Mars, or Saturn")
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
	computer.CallFromMemory(m.CPU, 0x0800, computer.HostedOptions{Limit: 4000000})
	if countAux(m, 5) == 0 {
		t.Fatal("no voyager pixel")
	}
	pc := m.CPU.PC
	for i := 0; i < 8; i++ {
		result := computer.CallFromMemory(m.CPU, pc, computer.HostedOptions{Limit: 4000000})
		if result.Stop != "brk" {
			t.Fatalf("step %d stop %q", i, result.Stop)
		}
		pc = m.CPU.PC
	}
	if countAux(m, 5) == 0 {
		t.Fatal("voyager trail cleared")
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
	pc := uint16(0x0800)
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
	computer.CallFromMemory(m.CPU, 0x0800, computer.HostedOptions{Limit: 4000000})
	afterFirst := m.CPU.Cycles
	computer.CallFromMemory(m.CPU, m.CPU.PC, computer.HostedOptions{Limit: 4000000})
	delta := m.CPU.Cycles - afterFirst
	if delta < 90000 || delta > 115000 {
		t.Fatalf("frame cycles %d (STEPL/STEPH assume ~102000 for a 1 minute year)", delta)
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
	computer.CallFromMemory(m.CPU, 0x0800, computer.HostedOptions{Limit: 4000000})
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
	pc := uint16(0x0800)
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

func TestOrbitsVoyagerMissionTimeline(t *testing.T) {
	const tj, ts, t35 = 383, 816, 896 // 1.495, 3.187, 3.5 years x 256
	var launch, atJup, atSat pixel
	jupSeen, satSeen := false, false
	lastR, satR := -1, 0
	voyagerRun(t, func(m *computer.Computer, frame, tm int) bool {
		mem := &m.CPU.Memory
		v := voyagerAt(m)
		if frame == 0 {
			launch = v
		}
		r := int(mem[0x3b])
		if lastR >= 0 && (r-lastR > 1 || lastR-r > 1) {
			t.Fatalf("frame %d (T %d): radius %d -> %d", frame, tm, lastR, r)
		}
		lastR = r
		if !jupSeen && tm >= tj {
			jupSeen, atJup = true, v
			jup := pixel{int(mem[0x4c]) | int(mem[0x4d])<<8, int(mem[0x4e])}
			if d := v.dist(jup); d > 3+1 {
				t.Fatalf("Jupiter encounter frame %d: voyager %v jupiter %v (%.1f px)", frame, v, jup, d)
			}
		}
		if !satSeen && tm >= ts {
			satSeen, atSat, satR = true, v, r
			sat := pixel{int(mem[0x4f]) | int(mem[0x50])<<8, int(mem[0x51])}
			if d := v.dist(sat); d > 2+1 {
				t.Fatalf("Saturn encounter frame %d: voyager %v saturn %v (%.1f px)", frame, v, sat, d)
			}
		}
		if tm >= t35 {
			// The trail holds launch, Jupiter, and Saturn, within one step of
			// the 256-direction angle (about 4 px at Saturn's 152 px).
			end := int(mem[0x68]) | int(mem[0x69])<<8
			near := func(p pixel) bool {
				for a := 0x4000; a+3 <= end; a += 3 {
					q := pixel{int(mem[a]) | int(mem[a+1])<<8, int(mem[a+2])}
					if q.dist(p) <= 4 {
						return true
					}
				}
				return false
			}
			if !near(launch) || !near(atJup) || !near(atSat) {
				t.Fatalf("trail misses launch %v %v Jupiter %v %v Saturn %v %v", launch, near(launch), atJup, near(atJup), atSat, near(atSat))
			}
			// Jupiter and Saturn periods in Earth years, from their phase
			// gain against the mission clock (24-bit, 1/65536 orbit units).
			clock := float64(int(mem[0x74]) | int(mem[0x75])<<8 | int(mem[0x76])<<16)
			jGain := float64(int(mem[0x77])|int(mem[0x36])<<8|int(mem[0x37])<<16-0x3a1900) / 256
			sGain := float64(int(mem[0x78])|int(mem[0x38])<<8|int(mem[0x39])<<16-0x646c00) / 256
			if jp := clock / jGain; math.Abs(jp-11.862)/11.862 > 0.005 {
				t.Fatalf("Jupiter period %.3f yr", jp)
			}
			if sp := clock / sGain; math.Abs(sp-29.457)/29.457 > 0.005 {
				t.Fatalf("Saturn period %.3f yr", sp)
			}
			years := float64(tm-ts) / 256
			rate := float64(r-satR) / years
			if rate < 56*0.9 || rate > 56*1.1 {
				t.Fatalf("outbound %.1f px/yr (radius %d -> %d over %.3f yr)", rate, satR, r, years)
			}
			return false
		}
		return true
	})
	if !jupSeen || !satSeen {
		t.Fatal("encounters not reached")
	}
}
