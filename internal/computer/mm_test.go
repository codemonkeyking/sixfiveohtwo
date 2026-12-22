package computer_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

// mmRun sets the memory-manager registers and stores cmd at MMCMD.
func mmRun(m *computer.Computer, bank byte, main, off, n, dst uint16, fill, cmd byte) byte {
	c := m.CPU
	cpu.Store(c, computer.MMMain, byte(main))
	cpu.Store(c, computer.MMMain+1, byte(main>>8))
	cpu.Store(c, computer.MMOff, byte(off))
	cpu.Store(c, computer.MMOff+1, byte(off>>8))
	cpu.Store(c, computer.MMBank, bank)
	cpu.Store(c, computer.MMLen, byte(n))
	cpu.Store(c, computer.MMLen+1, byte(n>>8))
	cpu.Store(c, computer.MMDst, byte(dst))
	cpu.Store(c, computer.MMDst+1, byte(dst>>8))
	cpu.Store(c, computer.MMFill, fill)
	cpu.Store(c, computer.MMCmd, cmd)
	return cpu.Load(c, computer.MMCmd)
}

func newMachine(t *testing.T) *computer.Computer {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	return m
}

func TestMemoryManagerRegistersReadBack(t *testing.T) {
	m := newMachine(t)
	for addr := uint16(computer.MMBase); addr <= computer.MMLast; addr++ {
		if addr == computer.MMCmd {
			continue
		}
		cpu.Store(m.CPU, addr, byte(addr))
		if cpu.Load(m.CPU, addr) != byte(addr) {
			t.Fatalf("$%04X", addr)
		}
	}
	if !computer.IsDevice(computer.MMCmd) || computer.IsDevice(0x088c) {
		t.Fatal("IsDevice")
	}
}

func TestMemoryManagerStashAndFetch(t *testing.T) {
	m := newMachine(t)
	m.CPU.Memory[0x26] = 0x70
	cycles := m.CPU.Cycles
	if st := mmRun(m, 1, 0x0026, 0x0b80, 1, 0, 0, computer.MMStash); st != computer.MMOK {
		t.Fatalf("status %02X", st)
	}
	if m.Text()[0x0b80] != 0x70 || m.CPU.Cycles != cycles {
		t.Fatalf("stash %02X cycles %d", m.Text()[0x0b80], m.CPU.Cycles-cycles)
	}
	m.Text()[0x0400], m.Text()[0x0401] = 0x11, 0x22
	rom := m.CPU.Memory[0xd000]
	mmRun(m, 1, 0xcfff, 0x0400, 2, 0, 0, computer.MMFetch)
	if m.CPU.Memory[0xcfff] != 0x11 || m.CPU.Memory[0xd000] != rom {
		t.Fatal("fetch wrote ROM")
	}
	if cpu.Load(m.CPU, computer.MMLen) != 2 {
		t.Fatal("registers kept")
	}
}

func TestMemoryManagerFillAndMove(t *testing.T) {
	m := newMachine(t)
	m.Text()[0x0b80] = 0x55
	mmRun(m, 1, 0, 0x0400, 1920, 0, 0x20, computer.MMFillC)
	if m.Text()[0x0400] != 0x20 || m.Text()[0x0b7f] != 0x20 || m.Text()[0x0b80] != 0x55 {
		t.Fatal("fill")
	}
	m.Text()[0x0450] = 0x41
	mmRun(m, 1, 0, 0x0450, 1840, 0x0400, 0, computer.MMMove)
	if m.Text()[0x0400] != 0x41 {
		t.Fatal("move up")
	}
	m.Text()[0x0400] = 0x42
	mmRun(m, 1, 0, 0x0400, 1840, 0x0450, 0, computer.MMMove)
	if m.Text()[0x0450] != 0x42 || m.Text()[0x0400] != 0x42 {
		t.Fatal("move down keeps the source")
	}
	mmRun(m, 3, 0, 0xffff, 2, 0, 0x7e, computer.MMFillC)
	if m.Banks[2][0xffff] != 0x7e || m.Banks[2][0] != 0x7e {
		t.Fatal("offset wrap")
	}
	before := m.Text()[0x0400]
	mmRun(m, 1, 0, 0x0400, 0, 0, 0x99, computer.MMFillC)
	if m.Text()[0x0400] != before {
		t.Fatal("length 0 moved")
	}
}

func TestMemoryManagerRefuses(t *testing.T) {
	m := newMachine(t)
	if st := mmRun(m, 0, 0, 0, 4, 0, 0x99, computer.MMFillC); st != computer.MMRefus {
		t.Fatalf("bank 0 status %02X", st)
	}
	if st := mmRun(m, 2, 0, 0, 4, 0, 0x99, 5); st != computer.MMRefus || m.Banks[1][0] != 0 {
		t.Fatal("bad command")
	}
}

func TestMemoryManagerDirtiesVideo(t *testing.T) {
	m := newMachine(t)
	n := 0
	m.OnVideo = func() { n++ }
	mmRun(m, 1, 0x26, 0x0400, 1, 0, 0, computer.MMStash)
	mmRun(m, 2, 0x26, 0, 1, 0, 0, computer.MMStash)
	mmRun(m, 1, 0x26, 0x2000, 1, 0, 0, computer.MMStash) // sprite area
	mmRun(m, 3, 0x26, 0, 1, 0, 0, computer.MMStash)      // hidden page shows through by alpha
	mmRun(m, 1, 0x26, 0xffff, 2, 0, 0, computer.MMStash) // wraps into the page
	mmRun(m, 1, 0x26, 0x0400, 1, 0, 0, computer.MMFetch) // reads only
	if n != 4 {
		t.Fatalf("video calls %d", n)
	}
}

func TestVideoStore(t *testing.T) {
	m := newMachine(t)
	if !m.VideoStore(0x28) || !m.VideoStore(computer.Page2Sw) || m.VideoStore(0x0400) {
		t.Fatal("plain stores")
	}
	cpu.Store(m.CPU, computer.RamWrtOn, 0)
	if !m.VideoStore(0x2000) {
		t.Fatal("shown page")
	}
	cpu.Store(m.CPU, computer.BankSel, 3)
	if !m.VideoStore(0x2000) {
		t.Fatal("hidden page can show through by alpha")
	}
	cpu.Store(m.CPU, computer.BankSel, 1)
	if !m.VideoStore(0x2400) || m.VideoStore(0x2000) || m.VideoStore(0xa000) {
		t.Fatal("text bank")
	}
}

func TestCodeInWindowRangeCallsChrout(t *testing.T) {
	m := newMachine(t)
	// LDA #'A', JSR CHROUT, RTS at $3000
	copy(m.CPU.Memory[0x3000:], []byte{0xa9, 0x41, 0x20, 0xd2, 0xff, 0x60})
	cpu.Store(m.CPU, computer.BankSel, 3)
	cpu.Store(m.CPU, computer.RamWrtOn, 0)
	result := computer.CallFromMemory(m.CPU, 0x3000, computer.HostedOptions{Limit: 1000})
	if result.Stop != "rts" || m.Text()[0x0400] != 0x41 {
		t.Fatalf("%q %02X", result.Stop, m.Text()[0x0400])
	}
	if m.BankSelect() != 3 || cpu.Load(m.CPU, computer.RamWrtSt) != 0x80 {
		t.Fatal("CHROUT changed the window")
	}
}

func TestDefaultPaletteInTextBank(t *testing.T) {
	m := newMachine(t)
	for a := 0x1300; a < 0x1700; a++ {
		if m.CPU.Memory[a] != 0 {
			t.Fatalf("main $%04X = %02X", a, m.CPU.Memory[a])
		}
	}
	if m.Text()[0x131f] != 0xff {
		t.Fatal("slot 7 alpha")
	}
}

func TestTextRoutinesLeaveSwitches(t *testing.T) {
	text := []byte("hi\x00")
	for _, entry := range []uint16{0xffd2, 0xfded, 0xffe7, 0xffea, 0xffd5, 0xffde, 0xffe1, 0xffcf, 0xffed} {
		m := newMachine(t)
		copy(m.CPU.Memory[0x0300:], text)
		m.CPU.Memory[0x0a], m.CPU.Memory[0x0b] = 0x10, 0x03 // PALPTR $0310
		m.CPU.Memory[0x0e], m.CPU.Memory[0x0f] = 0x00, 0x03 // TXTPTR $0300
		m.CPU.A, m.CPU.X, m.CPU.Y = 0x41, 1, 1
		cpu.Store(m.CPU, computer.BankSel, 7)
		cpu.Store(m.CPU, computer.RamRdOn, 0)
		cpu.Store(m.CPU, computer.RamWrtOn, 0)
		cpu.Store(m.CPU, computer.Page2Sw, 0)
		result := computer.CallFromMemory(m.CPU, entry, computer.HostedOptions{Limit: 200000})
		if result.Stop != "rts" {
			t.Fatalf("$%04X stop %q", entry, result.Stop)
		}
		if m.BankSelect() != 7 || cpu.Load(m.CPU, computer.RamRdStat) != 0x80 ||
			cpu.Load(m.CPU, computer.RamWrtSt) != 0x80 || cpu.Load(m.CPU, computer.Page2Stat) != 0x80 {
			t.Fatalf("$%04X changed the switches", entry)
		}
	}
}

func TestDrawBackPageThenFlip(t *testing.T) {
	m := newMachine(t)
	m.CPU.Memory[0x28] = 1
	cpu.Store(m.CPU, computer.BankSel, 3)
	m.CPU.Memory[0x12], m.CPU.Memory[0x13] = 5, 0 // BITX
	m.CPU.A, m.CPU.Y = 9, 2
	computer.CallFromMemory(m.CPU, 0xffc9, computer.HostedOptions{Limit: 10000})
	off := 2*320 + 5
	if m.Banks[2][off] != 9 || m.Banks[1][off] != 0 {
		t.Fatalf("pixel page2 %02X page1 %02X", m.Banks[2][off], m.Banks[1][off])
	}
	if m.Shown()[off] != 0 {
		t.Fatal("shown before the flip")
	}
	cpu.Store(m.CPU, computer.Page2Sw, 0)
	if m.Shown()[off] != 9 || m.ShownBank() != computer.Hires2 {
		t.Fatal("not shown after the flip")
	}
}

func TestOtherIsTheHiddenPage(t *testing.T) {
	m := newMachine(t)
	if m.Shown() != m.Bank(computer.Hires1) || m.Other() != m.Bank(computer.Hires2) {
		t.Fatal("PAGE2 off")
	}
	cpu.Store(m.CPU, computer.Page2Sw, 0)
	if m.Shown() != m.Bank(computer.Hires2) || m.Other() != m.Bank(computer.Hires1) {
		t.Fatal("PAGE2 on")
	}
}

// mmCopy copies n bytes from bank src at off to bank dst at at.
func mmCopy(m *computer.Computer, src, dst byte, off, at, n uint16) byte {
	cpu.Store(m.CPU, computer.MMDBank, dst)
	return mmRun(m, src, 0, off, n, at, 0, computer.MMCopy)
}

func TestMemoryManagerDestinationBankReadsBack(t *testing.T) {
	m := newMachine(t)
	cpu.Store(m.CPU, computer.MMDBank, 2)
	if got := cpu.Load(m.CPU, computer.MMDBank); got != 2 {
		t.Fatalf("MMDBANK %02X", got)
	}
}

func TestMemoryManagerCopyBetweenBanks(t *testing.T) {
	m := newMachine(t)
	m.Banks[2][0], m.Banks[2][63999] = 0x11, 0x22
	m.Banks[1][0], m.Banks[1][64000] = 0xff, 0x77
	before := m.CPU.Cycles
	if st := mmCopy(m, 3, 2, 0, 0, 64000); st != computer.MMOK {
		t.Fatalf("status %02X", st)
	}
	if m.Banks[1][0] != 0x11 || m.Banks[1][63999] != 0x22 {
		t.Fatalf("copy: %02X %02X", m.Banks[1][0], m.Banks[1][63999])
	}
	if m.Banks[1][64000] != 0x77 {
		t.Fatal("copy ran past its length")
	}
	if m.Banks[2][0] != 0x11 || m.Banks[2][63999] != 0x22 {
		t.Fatal("source changed")
	}
	// Cycles: only the stores and the load, not the 64000 bytes.
	if got := m.CPU.Cycles - before; got != 0 {
		t.Fatalf("copy added %d cycles from the host", got)
	}
}

func TestMemoryManagerCopyOffsetAndWrap(t *testing.T) {
	m := newMachine(t)
	m.Banks[2][0xfffe], m.Banks[2][0xffff], m.Banks[2][0] = 1, 2, 3
	mmCopy(m, 3, 1, 0xfffe, 0x0100, 3)
	if m.Text()[0x100] != 1 || m.Text()[0x101] != 2 || m.Text()[0x102] != 3 {
		t.Fatalf("wrap %v", m.Text()[0x100:0x103])
	}
}

func TestMemoryManagerCopySameBankActsAsMove(t *testing.T) {
	m := newMachine(t)
	m.Text()[0x0450] = 0x41
	mmCopy(m, 1, 1, 0x0450, 0x0400, 1840)
	if m.Text()[0x0400] != 0x41 {
		t.Fatal("same-bank copy")
	}
	m.Text()[0x0400] = 0x42
	mmCopy(m, 1, 1, 0x0400, 0x0450, 1840)
	if m.Text()[0x0450] != 0x42 || m.Text()[0x0400] != 0x42 {
		t.Fatal("overlap keeps the source")
	}
}

func TestMemoryManagerCopyRefusesBadDestination(t *testing.T) {
	m := newMachine(t)
	m.Banks[2][0] = 0x11
	for _, dst := range []byte{0, 4} {
		if st := mmCopy(m, 3, dst, 0, 0, 4); st != computer.MMRefus {
			t.Fatalf("dst %d status %02X", dst, st)
		}
	}
	if m.Banks[1][0] != 0 || m.Text()[0] != 0 {
		t.Fatal("refused copy moved memory")
	}
	if st := mmCopy(m, 0, 2, 0, 0, 4); st != computer.MMRefus {
		t.Fatalf("src 0 status %02X", st)
	}
}

func TestMemoryManagerCopyDirtiesEitherHiresPage(t *testing.T) {
	m := newMachine(t)
	dirty := 0
	m.OnVideo = func() { dirty++ }
	mmCopy(m, 3, 2, 0, 0, 16)
	if dirty != 1 {
		t.Fatalf("copy onto the shown page repainted %d times", dirty)
	}
	dirty = 0
	mmCopy(m, 2, 3, 0, 0, 16)
	if dirty != 1 {
		t.Fatalf("copy onto the hidden page repainted %d times", dirty)
	}
}

// The memory manager marks video dirty exactly over the text page, the color
// plane, and the palette: text.TextBase up to text.PaletteBase+text.PaletteBytes.
func TestMemoryManagerVideoRangeFollowsTextConstants(t *testing.T) {
	end := text.PaletteBase + text.PaletteBytes
	for _, tc := range []struct {
		off  int
		n    uint16
		want int
	}{
		{text.TextBase - 1, 1, 0},
		{text.TextBase, 1, 1},
		{end - 1, 1, 1},
		{end, 1, 0},
	} {
		m := newMachine(t)
		n := 0
		m.OnVideo = func() { n++ }
		mmRun(m, 1, 0x26, uint16(tc.off), tc.n, 0, 0, computer.MMStash)
		if n != tc.want {
			t.Fatalf("off $%04X: video calls %d, want %d", tc.off, n, tc.want)
		}
	}
}

func TestMemoryManagerFetchNotifiesStoreHook(t *testing.T) {
	m := newMachine(t)
	m.Banks[0][0x1000] = 0x55
	hits := 0
	m.CPU.OnStore = func(addr uint16, _ byte) {
		if addr == 0x28 {
			hits++
		}
	}
	mmRun(m, 1, 0x28, 0x1000, 1, 0, 0, computer.MMFetch)
	// the register stores that set up the command are at $D0xx, not $28
	if hits != 1 || m.CPU.Memory[0x28] != 0x55 {
		t.Fatalf("hook calls at $28: %d, $28=%02X", hits, m.CPU.Memory[0x28])
	}
}
