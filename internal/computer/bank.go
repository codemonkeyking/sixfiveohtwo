package computer

import "github.com/codemonkeyking/sixfiveohtwo/internal/video"

const (
	RamRdOff  = 0xc002
	RamRdOn   = 0xc003
	RamWrtOff = 0xc004
	RamWrtOn  = 0xc005
	Page1Sw   = 0xc054
	Page2Sw   = 0xc055
	RamRdStat = 0xc013
	RamWrtSt  = 0xc014
	Page2Stat = 0xc01c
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
