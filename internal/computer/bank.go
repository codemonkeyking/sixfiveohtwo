package computer

import (
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
)

// The I/O page $0800-$09FF holds the soft switches at their IIe low bytes,
// BANKSEL, the memory manager, and the standard-I/O port. $D000-$FFFF is ROM:
// processor stores there are ignored (ADR 0105).
//
// Three aux banks hold video memory (ADR 0067): bank 1 is the text bank
// (glyphs, colors, palette), bank 2 hires page 1, bank 3 hires page 2.
// BANKSEL bits 1-0 pick the bank the $2000-$9FFF window reaches while
// RAMRD or RAMWRT is on, and bit 2 its high 32KiB half. PAGE2 picks the
// hires page that is shown.
const (
	IOBase    = 0x0800
	IOLast    = 0x09ff
	ROMBase   = 0xd000
	RamRdOff  = 0x0802
	RamRdOn   = 0x0803
	RamWrtOff = 0x0804
	RamWrtOn  = 0x0805
	Page1Sw   = 0x0854
	Page2Sw   = 0x0855
	RamRdStat = 0x0813
	RamWrtSt  = 0x0814
	Page2Stat = 0x081c
	BankSel   = 0x0870
	WinBase   = video.WindowBase
	WinLast   = video.WindowLast
	PageSpan  = video.PageBytes

	// TextBank, Hires1, and Hires2 number the aux banks.
	TextBank = 1
	Hires1   = 2
	Hires2   = 3
	// BankSelReset is BANKSEL after create: hires page 1, low half.
	BankSelReset = 0x02
)

// Bank returns aux bank n (1-3), or nil for any other n.
func (m *Computer) Bank(n int) *[65536]byte {
	if n < 1 || n > len(m.Banks) {
		return nil
	}
	return &m.Banks[n-1]
}

// Text returns the text bank.
func (m *Computer) Text() *[65536]byte { return &m.Banks[TextBank-1] }

// ShownBank is the hires bank PAGE2 shows: 2 when off, 3 when on.
func (m *Computer) ShownBank() int {
	if m.page2 {
		return Hires2
	}
	return Hires1
}

// Shown returns the hires bank PAGE2 shows.
func (m *Computer) Shown() *[65536]byte { return m.Bank(m.ShownBank()) }

// Other returns the hires bank PAGE2 does not show. The display blends the
// shown bank over it by palette alpha (ADR 0070).
func (m *Computer) Other() *[65536]byte { return m.Bank(Hires1 + Hires2 - m.ShownBank()) }

// BankSelect is the current BANKSEL value.
func (m *Computer) BankSelect() byte { return m.banksel }

func (m *Computer) attachMapper() {
	m.CPU.MapLoad = m.mapLoad
	m.CPU.MapStore = m.mapStore
}

// windowOffset maps a $2000-$9FFF address to the BANKSEL bank and offset.
func (m *Computer) windowOffset(addr uint16) (int, int, bool) {
	if addr < WinBase || addr > WinLast {
		return 0, 0, false
	}
	bank := int(m.banksel & 3)
	if bank == 0 {
		return 0, 0, false
	}
	off := int(addr - WinBase)
	if m.banksel&4 != 0 {
		off += PageSpan
	}
	return bank, off, true
}

func flag(on bool) byte {
	if on {
		return 0x80
	}
	return 0
}

func (m *Computer) mapLoad(addr uint16) (byte, bool) {
	switch addr {
	case RamRdStat:
		return flag(m.ramrd), true
	case RamWrtSt:
		return flag(m.ramwrt), true
	case Page2Stat:
		return flag(m.page2), true
	case BankSel:
		return m.banksel, true
	}
	if addr >= IOBase && addr <= IOLast {
		if v, ok := m.stdLoad(addr); ok {
			return v, true
		}
		if v, ok := m.mm.load(addr); ok {
			return v, true
		}
		if v, ok := m.timerLoad(addr); ok {
			return v, true
		}
		if v, ok := m.soundLoad(addr); ok {
			return v, true
		}
		if v, ok := m.rtcLoad(addr); ok {
			return v, true
		}
		if v, ok := m.fileLoad(addr); ok {
			return v, true
		}
		return 0, true
	}
	if m.ramrd {
		if bank, off, ok := m.windowOffset(addr); ok {
			return m.Banks[bank-1][off], true
		}
	}
	return 0, false
}

func (m *Computer) mapStore(addr uint16, value byte) bool {
	switch addr {
	case RamRdOff:
		m.ramrd = false
		return true
	case RamRdOn:
		m.ramrd = true
		return true
	case RamWrtOff:
		m.ramwrt = false
		return true
	case RamWrtOn:
		m.ramwrt = true
		return true
	case Page1Sw:
		m.page2 = false
		return true
	case Page2Sw:
		m.page2 = true
		return true
	case BankSel:
		m.banksel = value
		return true
	}
	if addr >= IOBase && addr <= IOLast {
		if !m.stdStore(addr, value) && !m.timerStore(addr, value) && !m.soundStore(addr, value) && !m.rtcStore(addr) && !m.fileStore(addr, value) {
			m.mm.store(m, addr, value)
		}
		return true
	}
	if addr >= ROMBase {
		return true
	}
	if m.ramwrt {
		if bank, off, ok := m.windowOffset(addr); ok {
			m.Banks[bank-1][off] = value
			return true
		}
	}
	return false
}

// textRange reports whether bank offset off holds the text page or palette.
func textRange(off int) bool {
	return off >= text.TextBase && off < text.PaletteBase+text.PaletteBytes
}

// VideoBank reports whether a write to bank at offset off changes the picture.
// Either hires bank counts: the one that is not shown can show through the
// shown one by palette alpha.
func (m *Computer) VideoBank(bank, off int) bool {
	if bank == TextBank {
		return textRange(off)
	}
	return bank == Hires1 || bank == Hires2
}

// VideoStore reports whether the processor store just made at addr changed
// the picture: the mode byte, PAGE2, or a window store into the text page,
// the palette, or either hires page. Call it from OnStore.
func (m *Computer) VideoStore(addr uint16) bool {
	switch addr {
	case 0x28, Page1Sw, Page2Sw:
		return true
	}
	if !m.ramwrt {
		return false
	}
	bank, off, ok := m.windowOffset(addr)
	return ok && m.VideoBank(bank, off)
}

// IsSwitch reports whether addr is a soft-switch or BANKSEL store address.
func IsSwitch(addr uint16) bool {
	switch addr {
	case RamRdOff, RamRdOn, RamWrtOff, RamWrtOn, Page1Sw, Page2Sw, BankSel:
		return true
	}
	return false
}

// IsDevice reports whether addr is a memory-manager, timer, sound,
// standard-I/O, file, or clock register.
func IsDevice(addr uint16) bool {
	return addr >= MMBase && addr <= MMLast || addr >= MMRows && addr <= MMKey || addr >= TMRCtl && addr <= TMRLast || addr >= SNDCtl && addr <= SNDLast || addr == StdStat || addr == StdPut || addr >= RTCSnap && addr <= RTCLast || addr >= FileBase && addr <= FileLast
}

// Protected reports whether addr is in the I/O page ($0800-$09FF) or ROM
// ($D000-$FFFF), where loaders refuse to write and bulk copies drop bytes.
func Protected(addr uint16) bool {
	return addr >= IOBase && addr <= IOLast || addr >= ROMBase
}

// FirstFirmware returns the first address in the I/O page or ROM that
// writing n bytes from start would touch, wrapping at 16 bits.
func FirstFirmware(start uint16, n int) (uint16, bool) {
	for i := range n {
		addr := start + uint16(i)
		if Protected(addr) {
			return addr, true
		}
	}
	return 0, false
}

// FirstFirmwareChange returns the first I/O-page or ROM address whose byte
// differs between before and after.
func FirstFirmwareChange(before, after *[65536]byte) (uint16, bool) {
	for addr := IOBase; addr <= 0xffff; addr++ {
		if Protected(uint16(addr)) && before[addr] != after[addr] {
			return uint16(addr), true
		}
	}
	return 0, false
}
