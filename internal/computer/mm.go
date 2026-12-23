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

	// Block commands and their registers (ADR 0116). A rectangle is MMRows
	// rows of MMLen bytes; bank 0 as its source is main memory.
	MMMainMove = 0x05 // main MMMain -> main MMDst
	MMMainFill = 0x06 // fill main at MMMain
	MMRect     = 0x07 // MMBank at MMOff -> MMDBank at MMDst, by rows
	MMRectKey  = 0x08 // the same, leaving out bytes equal to MMKey

	MMRows = 0x0860 // row count
	MMSStr = 0x0861 // source stride, low then high
	MMDStr = 0x0863 // destination stride, low then high
	MMKey  = 0x0865 // the byte MMRectKey leaves out

	// The packed copy (ADR 0119) reads two 4-bit pixels a byte, the high
	// nibble first, and writes MMPal's palette row with each nonzero one.
	MMRectPack = 0x09
	MMPal      = 0x0866 // bits 7-4 palette row, and the two bits below
	MMPalLow   = 0x01   // start each row at the low nibble
	MMPalLeft  = 0x02   // read right to left

	MMOK    = 0x00
	MMRefus = 0xff
)

type memoryManager struct {
	regs   [MMLast - MMBase + 1]byte
	rect   [MMPal - MMRows + 1]byte
	status byte
}

func (mm *memoryManager) load(addr uint16) (byte, bool) {
	if addr >= MMRows && addr <= MMPal {
		return mm.rect[addr-MMRows], true
	}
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
	if addr >= MMRows && addr <= MMPal {
		mm.rect[addr-MMRows] = value
		return
	}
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
	switch cmd {
	case MMMainMove, MMMainFill:
		mm.runMain(m, cmd)
		return MMOK
	case MMRect, MMRectKey, MMRectPack:
		return mm.runRect(m, cmd)
	}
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
			m.storeMain(uint16(at), bank[(off+i)&0xffff])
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

// storeMain writes one main byte for the memory manager. Bytes aimed at the
// I/O page or ROM are dropped.
func (m *Computer) storeMain(at uint16, value byte) {
	if Protected(at) {
		return
	}
	m.CPU.Memory[at] = value
	if m.CPU.OnStore != nil {
		m.CPU.OnStore(at, value)
	}
}

// runMain moves or fills main memory. It does not use the bank registers.
func (mm *memoryManager) runMain(m *Computer, cmd byte) {
	from, to := mm.word(MMMain), mm.word(MMDst)
	data := make([]byte, mm.word(MMLen))
	if cmd == MMMainFill {
		to = from
	}
	for i := range data {
		if cmd == MMMainFill {
			data[i] = mm.regs[MMFill-MMBase]
		} else {
			data[i] = m.CPU.Memory[(from+i)&0xffff]
		}
	}
	for i, b := range data {
		m.storeMain(uint16((to+i)&0xffff), b)
	}
}

// runRect copies a rectangle, through a buffer so an overlap keeps its source.
func (mm *memoryManager) runRect(m *Computer, cmd byte) byte {
	source := int(mm.regs[MMBank-MMBase])
	target := int(mm.regs[MMDBank-MMBase])
	from, to := m.Bank(source), m.Bank(target)
	if source == 0 {
		from = &m.CPU.Memory
	}
	if from == nil || to == nil {
		return MMRefus
	}
	rows, width := int(mm.rect[0]), mm.word(MMLen)
	off, dst := mm.word(MMOff), mm.word(MMDst)
	sstep := int(mm.rect[MMSStr-MMRows]) | int(mm.rect[MMSStr+1-MMRows])<<8
	dstep := int(mm.rect[MMDStr-MMRows]) | int(mm.rect[MMDStr+1-MMRows])<<8
	keyed, key := cmd == MMRectKey, mm.rect[MMKey-MMRows]
	if cmd == MMRectPack {
		// An expanded pixel is 0 only when its nibble is.
		keyed, key = true, 0
	}
	data := make([]byte, 0, rows*width)
	for y := range rows {
		at := off + y*sstep
		for x := range width {
			if cmd == MMRectPack {
				data = append(data, packedPixel(from, at, x, mm.rect[MMPal-MMRows]))
			} else {
				data = append(data, from[(at+x)&0xffff])
			}
		}
	}
	video := false
	for y := range rows {
		at := (dst + y*dstep) & 0xffff
		for x, b := range data[y*width : (y+1)*width] {
			if !keyed || b != key {
				to[(at+x)&0xffff] = b
			}
		}
		video = video || width > 0 && m.touchesVideo(target, at, width)
	}
	if video && m.OnVideo != nil {
		m.OnVideo()
	}
	return MMOK
}

// packedPixel expands pixel x of the packed row at off, or returns 0 for a
// see-through one.
func packedPixel(from *[65536]byte, off, x int, pal byte) byte {
	if pal&MMPalLeft != 0 {
		x = -x
	}
	at := 2*off + int(pal&MMPalLow) + x
	b := from[(at>>1)&0xffff]
	if at&1 == 0 {
		b >>= 4
	}
	if b &= 0x0f; b == 0 {
		return 0
	}
	return pal&0xf0 | b
}

// touchesVideo reports whether n bytes from off in bank change the picture.
func (m *Computer) touchesVideo(bank, off, n int) bool {
	if bank != TextBank {
		return bank == Hires1 || bank == Hires2
	}
	end := off + n
	return end > text.TextBase && off < text.PaletteBase+text.PaletteBytes || end > 0x10000
}
