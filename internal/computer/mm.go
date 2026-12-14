package computer

// The memory manager (ADR 0067) is a DMA-style device in the I/O page,
// modeled on the C64 RAM Expansion Unit. The 6502 stores a main address,
// a bank and offset, a length, and a command; the host carries the command
// out before the next instruction and adds no cycles.
const (
	MMBase  = 0xd080
	MMMain  = 0xd080 // main address, low then high
	MMOff   = 0xd082 // bank offset, low then high
	MMBank  = 0xd084 // bank 1-3
	MMLen   = 0xd085 // length, low then high
	MMCmd   = 0xd087 // command; reads $00 after a run, $FF after a refusal
	MMFill  = 0xd088 // fill value
	MMDst   = 0xd089 // in-bank move destination, low then high
	MMLast  = 0xd08a
	MMStash = 0x00 // main -> bank
	MMFetch = 0x01 // bank -> main
	MMFillC = 0x02 // fill bank
	MMMove  = 0x03 // move within the bank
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
	if bank == nil || cmd > MMMove {
		return MMRefus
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
			if at < IOBase {
				mem[at] = bank[(off+i)&0xffff]
			}
		}
	case MMFillC:
		fill := mm.regs[MMFill-MMBase]
		for i := 0; i < n; i++ {
			bank[(off+i)&0xffff] = fill
		}
	case MMMove:
		tmp := make([]byte, n)
		for i := range tmp {
			tmp[i] = bank[(off+i)&0xffff]
		}
		for i, b := range tmp {
			bank[(dst+i)&0xffff] = b
		}
		off = dst
	}
	if n > 0 && cmd != MMFetch && m.OnVideo != nil && m.touchesVideo(int(mm.regs[MMBank-MMBase]), off, n) {
		m.OnVideo()
	}
	return MMOK
}

// touchesVideo reports whether n bytes from off in bank change the picture.
func (m *Computer) touchesVideo(bank, off, n int) bool {
	if bank != TextBank {
		return bank == m.ShownBank()
	}
	end := off + n
	return end > 0x0400 && off < 0x1700 || end > 0x10000
}
