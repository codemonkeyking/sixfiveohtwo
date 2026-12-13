package computer

import "github.com/codemonkeyking/sixfiveohtwo/internal/video"

// The I/O page $D000-$D0FF holds the soft switches at their IIe low bytes.
// $D100-$FFFF is ROM: processor stores there are ignored (ADR 0064).
const (
	IOBase    = 0xd000
	IOLast    = 0xd0ff
	ROMBase   = 0xd100
	RamRdOff  = 0xd002
	RamRdOn   = 0xd003
	RamWrtOff = 0xd004
	RamWrtOn  = 0xd005
	Page1Sw   = 0xd054
	Page2Sw   = 0xd055
	RamRdStat = 0xd013
	RamWrtSt  = 0xd014
	Page2Stat = 0xd01c
	WinBase   = video.WindowBase
	WinLast   = video.WindowLast
	PageSpan  = video.PageBytes
	Pixels    = video.PixelBytes
)

func (m *Computer) attachMapper() {
	m.CPU.MapLoad = m.mapLoad
	m.CPU.MapStore = m.mapStore
}

func (m *Computer) pixelOffset(addr uint16) (int, bool) {
	if addr < WinBase || addr > WinLast {
		return 0, false
	}
	off := int(addr - WinBase)
	if m.page2 {
		off += PageSpan
	}
	if off >= Pixels {
		return 0, false
	}
	return off, true
}

func (m *Computer) mapLoad(addr uint16) (byte, bool) {
	switch addr {
	case RamRdStat:
		if m.ramrd {
			return 0x80, true
		}
		return 0, true
	case RamWrtSt:
		if m.ramwrt {
			return 0x80, true
		}
		return 0, true
	case Page2Stat:
		if m.page2 {
			return 0x80, true
		}
		return 0, true
	}
	if addr >= IOBase && addr <= IOLast {
		return 0, true
	}
	if m.ramrd {
		if off, ok := m.pixelOffset(addr); ok {
			return m.Aux[off], true
		}
		if addr >= WinBase && addr <= WinLast {
			return 0, true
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
	}
	if addr >= IOBase {
		return true
	}
	if m.ramwrt {
		if off, ok := m.pixelOffset(addr); ok {
			m.Aux[off] = value
			return true
		}
		if addr >= WinBase && addr <= WinLast {
			return true
		}
	}
	return false
}

// IsSwitch reports whether addr is a soft-switch store address.
func IsSwitch(addr uint16) bool {
	switch addr {
	case RamRdOff, RamRdOn, RamWrtOff, RamWrtOn, Page1Sw, Page2Sw:
		return true
	}
	return false
}

// FirstFirmware returns the first address in the I/O page or ROM
// ($D000-$FFFF) that writing n bytes from start would touch, wrapping at 16
// bits.
func FirstFirmware(start uint16, n int) (uint16, bool) {
	for i := range n {
		addr := start + uint16(i)
		if addr >= IOBase {
			return addr, true
		}
	}
	return 0, false
}

// FirstFirmwareChange returns the first I/O-page or ROM address whose byte
// differs between before and after.
func FirstFirmwareChange(before, after *[65536]byte) (uint16, bool) {
	for addr := IOBase; addr <= 0xffff; addr++ {
		if before[addr] != after[addr] {
			return uint16(addr), true
		}
	}
	return 0, false
}
