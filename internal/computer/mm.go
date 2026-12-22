package computer

import "github.com/codemonkeyking/sixfiveohtwo/internal/text"

// The memory manager (ADR 0067) is a DMA-style device in the I/O page,
// modeled on the C64 RAM Expansion Unit. The 6502 stores a main address,
// a bank and offset, a length, and a command; the host carries the command
// out before the next instruction and adds no cycles.
const (
	MMBase  = 0x0880
	MMMain  = 0x0880 // main address, low then high
	MMOff   = 0x0882 // bank offset, low then high
	MMBank  = 0x0884 // bank 1-3
	MMLen   = 0x0885 // length, low then high
	MMCmd   = 0x0887 // command; reads $00 after a run, $FF after a refusal
	MMFill  = 0x0888 // fill value
	MMDst   = 0x0889 // in-bank move destination, low then high
	MMDBank = 0x088b // destination bank 1-3 for copy
	MMLast  = 0x088b
	MMStash = 0x00 // main -> bank
	MMFetch = 0x01 // bank -> main
	MMFillC = 0x02 // fill bank
	MMMove  = 0x03 // move within the bank
	MMCopy  = 0x04 // bank MMBank at MMOff -> bank MMDBank at MMDst
	MMOK    = 0x00
	MMRefus = 0xff
)

type memoryManager struct {
	regs   [MMLast - MMBase + 1]byte
	status byte
}

func (mm *memoryManager) load(addr uint16) (byte, bool) {
	if addr < MMBase || addr > MMLast {
		return 0, false
	}
	if addr == MMCmd {
		return mm.status, true
	}
	return mm.regs[addr-MMBase], true
}

func (mm *memoryManager) word(addr uint16) int {
	return int(mm.regs[addr-MMBase]) | int(mm.regs[addr-MMBase+1])<<8
}

func (mm *memoryManager) store(m *Computer, addr uint16, value byte) {
	if addr < MMBase || addr > MMLast {
		return
	}
	mm.regs[addr-MMBase] = value
	if addr == MMCmd {
		mm.status = mm.run(m, value)
	}
}

// run carries out command cmd and returns the status byte.
func (mm *memoryManager) run(m *Computer, cmd byte) byte {
	bank := m.Bank(int(mm.regs[MMBank-MMBase]))
	if bank == nil || cmd > MMCopy {
		return MMRefus
	}
	dbank := bank
	if cmd == MMCopy {
		if dbank = m.Bank(int(mm.regs[MMDBank-MMBase])); dbank == nil {
			return MMRefus
		}
	}
	n := mm.word(MMLen)
	main, off, dst := mm.word(MMMain), mm.word(MMOff), mm.word(MMDst)
	mem := &m.CPU.Memory
	switch cmd {
	case MMStash:
		for i := 0; i < n; i++ {
			bank[(off+i)&0xffff] = mem[(main+i)&0xffff]
		}
	case MMFetch:
		for i := 0; i < n; i++ {
			at := (main + i) & 0xffff
			if !Protected(uint16(at)) {
				mem[at] = bank[(off+i)&0xffff]
				if m.CPU.OnStore != nil {
					m.CPU.OnStore(uint16(at), mem[at])
				}
			}
		}
	case MMFillC:
		fill := mm.regs[MMFill-MMBase]
		for i := 0; i < n; i++ {
			bank[(off+i)&0xffff] = fill
		}
	case MMMove, MMCopy:
		tmp := make([]byte, n)
		for i := range tmp {
			tmp[i] = bank[(off+i)&0xffff]
		}
		for i, b := range tmp {
			dbank[(dst+i)&0xffff] = b
		}
		off = dst
	}
	target := int(mm.regs[MMBank-MMBase])
	if cmd == MMCopy {
		target = int(mm.regs[MMDBank-MMBase])
	}
	if n > 0 && cmd != MMFetch && m.OnVideo != nil && m.touchesVideo(target, off, n) {
		m.OnVideo()
	}
	return MMOK
}

// touchesVideo reports whether n bytes from off in bank change the picture.
func (m *Computer) touchesVideo(bank, off, n int) bool {
	if bank != TextBank {
		return bank == Hires1 || bank == Hires2
	}
	end := off + n
	return end > text.TextBase && off < text.PaletteBase+text.PaletteBytes || end > 0x10000
}
