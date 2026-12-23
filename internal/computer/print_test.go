package computer_test

import (
	"bytes"
	"fmt"
	"hash/fnv"
	"math/rand/v2"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const (
	kPrint  = 0xe400
	kPrintN = 0xe403
	kMCopy  = 0xe406
	kMFill  = 0xe409
	kWrap   = 0xffcf
	kHChar  = 0xfff3
)

// callROM runs the routine at addr with the registers given and returns its
// cycles, from its first instruction through its RTS.
func callROM(t *testing.T, m *computer.Computer, addr uint16, a, x, y byte) uint64 {
	t.Helper()
	c := m.CPU
	c.A, c.X, c.Y = a, x, y
	before := c.Cycles
	if res := computer.CallFromMemory(c, addr, computer.HostedOptions{}); res.Stop != "rts" {
		t.Fatalf("$%04X stopped with %q at $%04X", addr, res.Stop, c.PC)
	}
	return uint64(c.Cycles - before)
}

func setWord(m *computer.Computer, at int, v int) {
	m.CPU.Memory[at], m.CPU.Memory[at+1] = byte(v), byte(v>>8)
}

// place puts s and a NUL at $3000, points $0E at it and sets the cursor.
func place(m *computer.Computer, s string, col, row byte) {
	copy(m.CPU.Memory[0x3000:], s+"\x00")
	setWord(m, 0x0e, 0x3000)
	setWord(m, 0x14, len(s))
	m.CPU.Memory[0x24], m.CPU.Memory[0x25], m.CPU.Memory[0x26] = col, row, 0x5a
}

func screen(m *computer.Computer) []byte { return m.Text()[0x0400:0x1300] }

// coutLoop prints s one byte at a time, as programs did before PRINT.
func coutLoop(t *testing.T, m *computer.Computer, s string) {
	for i := range len(s) {
		b := s[i]
		if b == '\n' {
			b = '\r'
		}
		callROM(t, m, 0xfded, b, 0, 0)
	}
}

func TestBlockEntriesAreJumps(t *testing.T) {
	m := newMachine(t)
	for _, at := range []int{kPrint, kPrintN, kMCopy, kMFill} {
		if m.CPU.Memory[at] != 0x4c {
			t.Errorf("$%04X holds %02X, want a JMP", at, m.CPU.Memory[at])
		}
	}
}

func TestMCopyAndMFill(t *testing.T) {
	m := newMachine(t)
	mem := &m.CPU.Memory
	for i := range 512 {
		mem[0x3000+i] = byte(i * 7)
	}
	setWord(m, 0x14, 512)
	setWord(m, 0x16, 0x3000)
	setWord(m, 0x18, 0x4000)
	args := bytes.Clone(mem[0x14:0x1a])
	callROM(t, m, kMCopy, 0, 0x12, 0x34)
	if !bytes.Equal(mem[0x3000:0x3200], mem[0x4000:0x4200]) || mem[0x4200] != 0 {
		t.Fatal("copy")
	}
	if m.CPU.X != 0x12 || m.CPU.Y != 0x34 || !bytes.Equal(args, mem[0x14:0x1a]) {
		t.Fatal("MCOPY changed X, Y or its arguments")
	}
	callROM(t, m, kMFill, 0x99, 0x12, 0x34)
	if mem[0x4000] != 0x99 || mem[0x41ff] != 0x99 || mem[0x4200] != 0 || mem[0x3fff] != 0 {
		t.Fatal("fill")
	}
	if m.CPU.X != 0x12 || m.CPU.Y != 0x34 || !bytes.Equal(args, mem[0x14:0x1a]) {
		t.Fatal("MFILL changed X, Y or its arguments")
	}
}

// PRINT and PRINTN leave the page and cursor a COUT loop leaves.
func TestPrintMatchesCOUT(t *testing.T) {
	r := rand.New(rand.NewPCG(1, 2))
	controls := "\r\n\b\t\x01\x0b\x0d\x0a"
	for i := range 150 {
		n := r.IntN(120)
		if i%10 == 0 {
			n = r.IntN(3000)
		}
		s := make([]byte, n)
		for j := range s {
			if s[j] = byte(0x0e + r.IntN(0xf2)); r.IntN(12) == 0 {
				s[j] = controls[r.IntN(len(controls))]
			}
		}
		col, row := byte(r.IntN(80)), byte(r.IntN(25))
		if i%7 == 0 {
			col = byte(80 + r.IntN(176))
		}
		want := newMachine(t)
		place(want, "", col, row)
		coutLoop(t, want, string(s))
		for _, entry := range []uint16{kPrint, kPrintN} {
			got := newMachine(t)
			place(got, string(s), col, row)
			callROM(t, got, entry, 0, 0, 0)
			if !bytes.Equal(screen(got), screen(want)) {
				t.Fatalf("$%04X page differs for %q at %d,%d", entry, s, col, row)
			}
			if !bytes.Equal(got.CPU.Memory[0x24:0x27], want.CPU.Memory[0x24:0x27]) {
				t.Fatalf("$%04X cursor %v, want %v", entry, got.CPU.Memory[0x24:0x27], want.CPU.Memory[0x24:0x27])
			}
			if end := int(got.CPU.Memory[0x0e]) | int(got.CPU.Memory[0x0f])<<8; end != 0x3000+n {
				t.Fatalf("$%04X left $0E at $%04X, want $%04X", entry, end, 0x3000+n)
			}
		}
	}
}

func TestPrintLineFeedStartsALine(t *testing.T) {
	m := newMachine(t)
	place(m, "A\nB", 0, 0)
	callROM(t, m, kPrint, 0, 0, 0)
	if p := screen(m); p[0] != 'A' || p[80] != 'B' || bytes.IndexByte(p[:1920], '\n') >= 0 {
		t.Fatal("line feed")
	}
}

func TestPrintNCountsBytes(t *testing.T) {
	m := newMachine(t)
	place(m, "HE\x00LO!", 0, 0)
	setWord(m, 0x14, 5)
	callROM(t, m, kPrintN, 0, 0, 0)
	if !bytes.Equal(screen(m)[:5], []byte("HE\x00LO")) || m.CPU.Memory[0x24] != 5 {
		t.Fatalf("%q, column %d", screen(m)[:6], m.CPU.Memory[0x24])
	}
	before := bytes.Clone(screen(m))
	place(m, "", 5, 0)
	callROM(t, m, kPrintN, 0, 0, 0)
	if !bytes.Equal(before, screen(m)) || m.CPU.Memory[0x24] != 5 {
		t.Fatal("length 0 printed")
	}
}

type fileOut struct{ out []byte }

func (f *fileOut) Redirects() (bool, bool) { return true, false }
func (f *fileOut) Put(b byte)              { f.out = append(f.out, b) }
func (f *fileOut) Get() byte               { return 4 }

func TestPrintFollowsRedirection(t *testing.T) {
	text := "one\rtwo\t\b\nthree" + string(bytes.Repeat([]byte("x"), 300))
	for _, entry := range []uint16{kPrint, kPrintN, kWrap} {
		m := newMachine(t)
		f := &fileOut{}
		m.SetStdIO(f)
		s := text
		if entry == kWrap {
			s = "one two"
		}
		place(m, s, 3, 4)
		before := bytes.Clone(screen(m))
		callROM(t, m, entry, 0, 3, 4)
		if string(f.out) != s {
			t.Errorf("$%04X wrote %q", entry, f.out)
		}
		if !bytes.Equal(before, screen(m)) {
			t.Errorf("$%04X changed the page", entry)
		}
		if entry != kWrap && (m.CPU.Memory[0x24] != 3 || m.CPU.Memory[0x25] != 4) {
			t.Errorf("$%04X moved the cursor", entry)
		}
		m.SetHold(true)
		n := len(f.out)
		place(m, "hi", 0, 0)
		callROM(t, m, entry, 0, 0, 0)
		if len(f.out) != n || !bytes.Equal(screen(m)[:2], []byte("hi")) {
			t.Errorf("$%04X ignored the hold bit", entry)
		}
	}
}

func TestCHROUTKeepsXAndY(t *testing.T) {
	for _, row := range []byte{0, 24} {
		m := newMachine(t)
		place(m, "", 7, row)
		callROM(t, m, 0xffd2, 'A', 0x12, 0x34)
		if m.CPU.X != 0x12 || m.CPU.Y != 0x34 {
			t.Fatalf("row %d: X=%02X Y=%02X", row, m.CPU.X, m.CPU.Y)
		}
	}
}

const cycleLine = "the quick brown fox jumps over the lazy dog and then it runs far away home"

func TestPrintingStaysWithinCycleLimits(t *testing.T) {
	limit := func(name string, got, most uint64) {
		t.Logf("%s: %d cycles", name, got)
		if got > most {
			t.Errorf("%s took %d cycles, want at most %d", name, got, most)
		}
	}
	m := newMachine(t)
	place(m, "", 0, 0)
	limit("CHROUT", callROM(t, m, 0xffd2, 'A', 0, 0), 150)
	for _, e := range []struct {
		name  string
		entry uint16
		most  uint64
	}{{"PRINT", kPrint, 2000}, {"PRINTN", kPrintN, 2000}, {"WRAP", kWrap, 9700}} {
		m := newMachine(t)
		place(m, cycleLine, 0, 0)
		limit(e.name, callROM(t, m, e.entry, 0, 0, 0), e.most)
		if string(screen(m)[:len(cycleLine)]) != cycleLine {
			t.Errorf("%s printed %q", e.name, screen(m)[:80])
		}
	}
	for _, flag := range []byte{0, 0x80} {
		m := newMachine(t)
		m.CPU.Memory[0x12], m.CPU.Memory[0x1b], m.CPU.Memory[0x1d] = 20, 5, flag
		limit(fmt.Sprintf("HCHAR flag %02X", flag), callROM(t, m, kHChar, 'A', 0, 10), 4000)
	}
}

// hcharPixels is the hash of every bank after the draws below, recorded from
// the HPLOT-per-pixel HCHAR that ADR 0116 replaced.
const hcharPixels = 0x64c146f8bb78a78b

func TestHCHARDrawsTheSamePixels(t *testing.T) {
	h := fnv.New64a()
	m := newMachine(t)
	mem := &m.CPU.Memory
	draw := func(ch byte, x int, y, ink, flag, bank byte) {
		cpu.Store(m.CPU, computer.BankSel, bank)
		setWord(m, 0x12, x)
		mem[0x1b], mem[0x1c], mem[0x1d] = ink, 0x44, flag
		callROM(t, m, kHChar, ch, 0, y)
		if int(mem[0x12])|int(mem[0x13])<<8 != x {
			t.Fatal("HCHAR changed $12/$13")
		}
	}
	for _, flag := range []byte{0, 0x80} {
		for _, bank := range []byte{2, 3, 0, 1} {
			for b := range m.Banks[1:] {
				for i := range m.Banks[b+1] {
					m.Banks[b+1][i] = 0x33
				}
			}
			for ch := range 256 {
				ink := []byte{0, 1, 0xff, 0x33}[ch%4]
				draw(byte(ch), ch%40*8, byte(ch/40*9), ink, flag, bank)
			}
			for i, x := range []int{0, 311, 312, 313, 316, 319, 320, 400, 511, 512, 0xffff} {
				for j, y := range []byte{0, 100, 191, 192, 193, 199, 200, 255} {
					draw(byte('A'+i+j), x, y, byte(i+j), flag, bank)
				}
			}
			for b := range m.Banks {
				h.Write(m.Banks[b][:])
			}
			copy(m.Text()[:], newMachine(t).Text()[:])
		}
	}
	if got := h.Sum64(); got != hcharPixels {
		t.Fatalf("pixels hash to %#x, want %#x", got, uint64(hcharPixels))
	}
}

// wrapPages is the hash of the pages and cursors the wraps below leave,
// recorded from the WRAP that wrote one character at a time.
const wrapPages = 0x57c4b2b1ad78acfe

func TestWRAPLaysOutTheSamePages(t *testing.T) {
	r := rand.New(rand.NewPCG(3, 4))
	h := fnv.New64a()
	for range 600 {
		s := make([]byte, r.IntN(700))
		for i, long := 0, 1+r.IntN(30); i < len(s); i++ {
			switch s[i] = byte(1 + r.IntN(255)); {
			case r.IntN(long+1) == 0:
				s[i] = ' '
			case r.IntN(40) == 0:
				s[i] = '\n'
			}
		}
		m := newMachine(t)
		place(m, string(s), byte(r.IntN(100)), byte(r.IntN(26)))
		callROM(t, m, kWrap, byte(r.IntN(100)), byte(r.IntN(80)), byte(r.IntN(24)))
		h.Write(screen(m))
		h.Write(m.CPU.Memory[0x24:0x27])
	}
	if got := h.Sum64(); got != wrapPages {
		t.Fatalf("pages hash to %#x, want %#x", got, uint64(wrapPages))
	}
}
