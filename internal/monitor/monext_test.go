package monitor_test

import (
	"bytes"
	"fmt"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

// listingRows returns the listing rows of D in output, one per line.
func listingRows(got string) []string {
	var rows []string
	for _, line := range strings.Split(got, "\n") {
		if strings.HasPrefix(line, "$") {
			rows = append(rows, line)
		}
	}
	return rows
}

func TestFirmwareListingMatchesProcessor(t *testing.T) {
	for _, operand := range [][2]byte{{0x12, 0x34}, {0xf0, 0x00}, {0x7f, 0xff}} {
		s := newFileSession(t)
		c := s.m.CPU
		for op := 0; op < 256; op++ {
			c.Memory[0xa000], c.Memory[0xa001], c.Memory[0xa002] = byte(op), operand[0], operand[1]
			want := cpu.Disassemble(c, 0xa000, 0xa000)
			got := listingRows(s.enter("D A000"))
			if strings.Join(got, "|") != strings.Join(want, "|") {
				t.Fatalf("opcode %02X: got %q want %q", op, got, want)
			}
		}
	}
}

func TestFirmwareListingRangeWrapsAndStopsAtOrigin(t *testing.T) {
	s := newFileSession(t)
	c := s.m.CPU
	c.Memory[0xfffe], c.Memory[0xffff], c.Memory[0x0000], c.Memory[0x0001] = 0xea, 0xa9, 0x42, 0x60
	got := listingRows(s.enter("D FFFE.0001"))
	want := cpu.Disassemble(c, 0xfffe, 0x0001)
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Fatalf("got %q want %q", got, want)
	}
}

// A listing longer than one monitor slice keeps going instead of hitting
// the host's instruction limit.
func TestFirmwareLongListingRunsInSlices(t *testing.T) {
	s := newFileSession(t)
	rows := listingRows(s.enter("D 1800.1FFF"))
	if len(rows) != 2048 || rows[2047][:6] != "$1FFF:" {
		t.Fatalf("%d rows, last %q", len(rows), rows[len(rows)-1])
	}
}

// documentedOps maps each documented opcode to the processor's listing
// text for it at $A000 with operand bytes $12 $34.
func documentedOps(t *testing.T) map[byte]string {
	t.Helper()
	c := cpu.New()
	ops := map[byte]string{}
	for op := 0; op < 256; op++ {
		c.Memory[0xa000], c.Memory[0xa001], c.Memory[0xa002] = byte(op), 0x12, 0x34
		row := cpu.Disassemble(c, 0xa000, 0xa000)[0]
		if !strings.Contains(row, ".BYTE") {
			ops[byte(op)] = row[17:]
		}
	}
	return ops
}

func TestFirmwareTablesHoldEveryDocumentedOpcode(t *testing.T) {
	m := newComputer(t)
	ops := documentedOps(t)
	if len(ops) != 151 {
		t.Fatalf("%d documented opcodes", len(ops))
	}
	ext := m.CPU.Memory[0xd100:0xe400]
	names := bytes.Index(ext, []byte("ADCANDASL"))
	if names < 0 {
		t.Fatal("no name table")
	}
	const count = 56
	table := ext[names : names+count*3]
	opmnem := ext[names+count*3 : names+count*3+256]
	for op := 0; op < 256; op++ {
		text, ok := ops[byte(op)]
		if !ok {
			if opmnem[op] != 0xff {
				t.Fatalf("undefined %02X has name index %02X", op, opmnem[op])
			}
			continue
		}
		i := int(opmnem[op])
		if i >= count || string(table[i*3:i*3+3]) != text[:3] {
			t.Fatalf("opcode %02X: index %d, want %s", op, i, text[:3])
		}
	}
}

func TestFirmwareAssemblesEveryListing(t *testing.T) {
	s := newFileSession(t)
	c := s.m.CPU
	for op, text := range documentedOps(t) {
		src := cpu.New()
		src.Memory[0xa000], src.Memory[0xa001], src.Memory[0xa002] = op, 0x12, 0x34
		want := []byte{op, 0x12, 0x34}[:len(strings.Fields(cpu.Disassemble(src, 0xa000, 0xa000)[0][7:17]))]
		// Branch targets were listed for $A000, above the text page.
		c.Memory[0xa000], c.Memory[0xa001], c.Memory[0xa002] = 0, 0, 0
		got := s.enter("A000: " + text)
		mem := append([]byte(nil), c.Memory[0xa000:0xa000+len(want)]...)
		s.enter("")
		if !bytes.Equal(mem, want) {
			t.Fatalf("%q: % X want % X (%q)", text, mem, want, got)
		}
		echo := fmt.Sprintf("$A000: % X\n$%04X: ", want, 0xa000+len(want))
		if !strings.Contains(got, echo) {
			t.Fatalf("%q: echo %q want %q", text, got, echo)
		}
	}
}

func TestFirmwareAssemblyModes(t *testing.T) {
	cases := []struct {
		line string
		want []byte
	}{
		{"LDA 10", []byte{0xa5, 0x10}},
		{"LDA 0010", []byte{0xa5, 0x10}},
		{"LDA $1234", []byte{0xad, 0x34, 0x12}},
		{"lda #1", []byte{0xa9, 0x01}},
		{"LDA # $1FF", []byte{0xa9, 0xff}},
		{"LDA 10,X", []byte{0xb5, 0x10}},
		{"LDA 10,Y", []byte{0xb9, 0x10, 0x00}},
		{"LDX 10,Y", []byte{0xb6, 0x10}},
		{"LDA 1234,x", []byte{0xbd, 0x34, 0x12}},
		{"LDA (10,X)", []byte{0xa1, 0x10}},
		{"LDA ( 10 ) , Y", []byte{0xb1, 0x10}},
		{"JMP (1234)", []byte{0x6c, 0x34, 0x12}},
		{"JMP 10", []byte{0x4c, 0x10, 0x00}},
		{"JSR FFD2", []byte{0x20, 0xd2, 0xff}},
		{"ASL A", []byte{0x0a}},
		{"ASL $A", []byte{0x06, 0x0a}},
		{"ASL AB", []byte{0x06, 0xab}},
		{"RTS", []byte{0x60}},
		{"BNE A010", []byte{0xd0, 0x0e}},
		{"BNE 9FF0", []byte{0xd0, 0xee}},
		{"BCC A081", []byte{0x90, 0x7f}},
		{"BCS 9F82", []byte{0xb0, 0x80}},
	}
	for _, tc := range cases {
		s := newFileSession(t)
		got := s.enter("A000: " + tc.line)
		if !bytes.Equal(s.m.CPU.Memory[0xa000:0xa000+len(tc.want)], tc.want) {
			t.Fatalf("%q: % X want % X (%q)", tc.line, s.m.CPU.Memory[0xa000:0xa003], tc.want, got)
		}
	}
}

func TestFirmwareAssemblyRejects(t *testing.T) {
	for _, line := range []string{
		"A000: BNE A100", "A000: BNE A082", "A000: BNE 9F81", "A000: ZZZ", "A000: LDA",
		"A000: LSR", "A000: LDA #", "A000: LDA 12345", "A000: LDX 10,X)", "A000: STA #1",
		"A000: LDA (10),X", "A000: JMP (10,X)", "A000: A9 4X", "A000: A9 4G",
	} {
		s := newFileSession(t)
		got := s.enter(line)
		if !strings.Contains(got, "invalid command: "+line) {
			t.Fatalf("%q: %q", line, got)
		}
		if s.m.CPU.Memory[0xa000] != 0 || s.m.CPU.Memory[0xa001] != 0 {
			t.Fatalf("%q wrote % X", line, s.m.CPU.Memory[0xa000:0xa002])
		}
		if !strings.HasSuffix(got, "\n* ") {
			t.Fatalf("%q did not return to the prompt: %q", line, got)
		}
	}
}

func TestFirmwareLineEntryHexDeposit(t *testing.T) {
	s := newFileSession(t)
	s.enter("800: LDA #1")
	got := s.enter("A9,42 $60 0x0D 7")
	want := []byte{0xa9, 0x01, 0xa9, 0x42, 0x60, 0x0d, 0x07}
	if !bytes.Equal(s.m.CPU.Memory[0x0800:0x0807], want) {
		t.Fatalf("% X (%q)", s.m.CPU.Memory[0x0800:0x0807], got)
	}
	if !strings.Contains(got, "$0802: A9 42 60 0D 07\n$0807: ") {
		t.Fatalf("%q", got)
	}
	if got := s.enter("A9 123"); !strings.Contains(got, "invalid command: A9 123") || s.m.CPU.Memory[0x0807] != 0 {
		t.Fatalf("%q % X", got, s.m.CPU.Memory[0x0807])
	}
}

func TestFirmwareListingAndAssemblyMakeNoRequest(t *testing.T) {
	m := newComputer(t)
	m.CPU.PC = monitor.MON
	keys := []byte("D 800.810\r800: LDA #01\rRTS\r\r")
	result := computer.RunHosted(m.CPU, 0xffff, computer.HostedOptions{
		ReadKey: func() (byte, bool) {
			if len(keys) == 0 {
				return 0, false
			}
			k := keys[0]
			keys = keys[1:]
			return k | 0x80, true
		},
	})
	if result.Stop != "pause" || m.CPU.PC != computer.KeyWait || len(keys) != 0 {
		t.Fatalf("stop %q at $%04X, %d keys left", result.Stop, m.CPU.PC, len(keys))
	}
	if m.CPU.Memory[computer.ReqByte] != 0 {
		t.Fatalf("request %d", m.CPU.Memory[computer.ReqByte])
	}
	if !bytes.Equal(m.CPU.Memory[0x0800:0x0803], []byte{0xa9, 0x01, 0x60}) {
		t.Fatalf("% X", m.CPU.Memory[0x0800:0x0803])
	}
}

func TestFirmwareKeepsOperatorZeroPage(t *testing.T) {
	s := newFileSession(t)
	for i := 0; i < 10; i++ {
		s.m.CPU.Memory[i] = byte(0xa0 + i)
	}
	s.enter("D 800.808")
	s.enter("900: LDA #1")
	s.enter("")
	for i := 0; i < 10; i++ {
		if s.m.CPU.Memory[i] != byte(0xa0+i) {
			t.Fatalf("$%02X = %02X", i, s.m.CPU.Memory[i])
		}
	}
}

func TestGoKeepsVideoMode(t *testing.T) {
	s := newFileSession(t)
	s.enter("800: A5 28 85 50 60")
	s.enter("G 800")
	if s.m.CPU.Memory[0x50] != 0 {
		t.Fatalf("GO saw VIDMOD %02X", s.m.CPU.Memory[0x50])
	}
}

func TestGoReturnsInTextMode(t *testing.T) {
	s := newFileSession(t)
	s.enter("800: 20 C3 FF 60")
	s.enter("G 800")
	if s.m.CPU.Memory[0x28] != 0 {
		t.Fatalf("$28 %02X", s.m.CPU.Memory[0x28])
	}
}

func TestRunReturnsInTextMode(t *testing.T) {
	s := newFileSession(t)
	path := s.write("b.asm", "* = $A000\n  JSR $FFC3\n  RTS\n")
	got := s.enter("RUN " + path)
	if s.m.CPU.Memory[0x28] != 0 || rowStarting(s, "A=$") < 0 {
		t.Fatalf("$28 %02X %q", s.m.CPU.Memory[0x28], got)
	}
}

func TestAssembleRefusesIOPage(t *testing.T) {
	s := newFileSession(t)
	before := s.m.CPU.Memory[0xd000]
	path := s.write("x.asm", "* = $D000\n  NOP\n")
	got := s.enter("A " + path)
	if !strings.Contains(got, "assembly writes firmware at $D000") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0xd000] != before {
		t.Fatalf("$D000 %02X", s.m.CPU.Memory[0xd000])
	}
	path = s.write("y.asm", "* = $C000\n  NOP\n")
	if got := s.enter("RUN " + path); strings.Contains(got, "firmware") {
		t.Fatalf("%q", got)
	}
}

func TestSaveAndLoadUseParsedAddresses(t *testing.T) {
	s := newFileSession(t)
	s.m.CPU.Memory[0xffff], s.m.CPU.Memory[0x0000] = 0xaa, 0xbb
	path := s.dir + "/w.bin"
	if got := s.enter("S $FFFF.0   " + path + "  "); strings.Contains(got, "invalid") {
		t.Fatalf("%q", got)
	}
	s.m.CPU.Memory[0xffff], s.m.CPU.Memory[0x0000] = 0, 0
	if data, _ := os.ReadFile(path); string(data) != "\xff\xff\xaa\xbb" {
		t.Fatalf("file % X", data)
	}
	s.m.CPU.Memory[0xffff], s.m.CPU.Memory[0x0000] = 0, 0
	if got := s.enter("L 0800 " + path); !strings.Contains(got, "$0800") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0x0800] != 0xaa || s.m.CPU.Memory[0x0801] != 0xbb {
		t.Fatalf("% X", s.m.CPU.Memory[0x0800:0x0802])
	}
}

func TestLoadReadsTheImageAddress(t *testing.T) {
	s := newFileSession(t)
	s.m.CPU.Memory[0xa000], s.m.CPU.Memory[0xa001] = 0xa9, 0x42
	path := s.dir + "/a.bin"
	s.enter("S A000.A001 " + path)
	s.m.CPU.Memory[0xa000], s.m.CPU.Memory[0xa001] = 0, 0
	if got := s.enter("L " + path); !strings.Contains(got, "\n$A000\n") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0xa000] != 0xa9 || s.m.CPU.Memory[0xa001] != 0x42 {
		t.Fatalf("% X", s.m.CPU.Memory[0xa000:0xa002])
	}
	if got := s.enter("L $900   " + path); !strings.Contains(got, "$0900") || s.m.CPU.Memory[0x0900] != 0xa9 {
		t.Fatalf("%q", got)
	}
	raw := s.write("raw.bin", "\xa9\x42")
	if got := s.enter("L " + raw); !strings.Contains(got, "not a load image: "+raw) || s.m.CPU.Memory[0x4200] != 0 {
		t.Fatalf("%q", got)
	}
	if got := s.enter("L"); !strings.Contains(got, "invalid command") {
		t.Fatalf("%q", got)
	}
	if got := s.enter("L 800"); !strings.Contains(got, "800") || s.m.CPU.Memory[0x0800] != 0 {
		t.Fatalf("%q", got)
	}
}

func TestWindowStartPageIsDrawnByFirmware(t *testing.T) {
	m := newComputer(t)
	for i := 0; i < 1920; i++ {
		m.Text()[0x0400+i] = 'X'
		m.Text()[0x0b80+i] = 0x1e
	}
	m.CPU.Memory[0x24], m.CPU.Memory[0x25], m.CPU.A, m.CPU.Cycles = 5, 7, 0x42, 99
	screen := &colorScreen{tb: m.Text()}
	monitor.StartWindow(m.CPU, func() (byte, bool) { return 0, false }, screen)
	if len(screen.shots) == 0 {
		t.Fatal("no paint")
	}
	for i, b := range screen.shots[0] {
		if b != 0x70 && i != 2 {
			t.Fatalf("color %d = %02X", i, b)
		}
	}
	if got := strings.TrimRight(string(m.Text()[0x0400:0x0400+1920]), " "); got != "*" {
		t.Fatalf("page %q", got)
	}
	if m.CPU.Memory[0x26] != 0x70 {
		t.Fatalf("PACKCOL %02X", m.CPU.Memory[0x26])
	}
}

func TestWindowStartKeepsOperatorState(t *testing.T) {
	m := newComputer(t)
	m.CPU.A, m.CPU.Cycles = 0x42, 99
	var out bytes.Buffer
	monitor.ClearPage(m.CPU)
	h := monitor.Attach(m.CPU, &out)
	if h.A() != 0x42 || h.Cycles() != 99 {
		t.Fatalf("A=%02X cycles %d", h.A(), h.Cycles())
	}
}

func TestCLSClearsAndShowsRegisters(t *testing.T) {
	s := newFileSession(t)
	s.enter("800: A9 42 60")
	s.enter("G 800")
	s.m.CPU.Memory[0x26] = 0x1e
	s.m.CPU.Memory[0x28] = 1
	got := s.enter("cls  ")
	if !strings.Contains(got, "A=$42") || !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("%q", got)
	}
	if r := pageRow(s, 0); !strings.HasPrefix(r, "A=$42 ") {
		t.Fatalf("row 0 %q", r)
	}
	if r := pageRow(s, 1); r != "*" {
		t.Fatalf("row 1 %q", r)
	}
	for r := 2; r < 24; r++ {
		if pageRow(s, r) != "" {
			t.Fatalf("row %d %q", r, pageRow(s, r))
		}
	}
	for i := 0; i < 1920; i++ {
		if b := s.m.Text()[0x0b80+i]; b != 0x70 && i != 82 { // 82: the input cursor
			t.Fatalf("color %d = %02X", i, b)
		}
	}
	if s.m.CPU.Memory[0x28] != 0 || s.m.CPU.Memory[0x26] != 0x70 {
		t.Fatalf("$28 %02X PACKCOL %02X", s.m.CPU.Memory[0x28], s.m.CPU.Memory[0x26])
	}
	if s.h.A() != 0x42 {
		t.Fatalf("A=%02X", s.h.A())
	}
}

func TestCLSClosesLineEntry(t *testing.T) {
	s := newFileSession(t)
	s.enter("800: LDA #1")
	if got := s.enter("CLS"); !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("%q", got)
	}
}

func TestCLSNeedsTheWholeWord(t *testing.T) {
	s := newFileSession(t)
	s.m.CPU.Memory[0x000c] = 0x5a
	if got := s.enter("C"); !strings.Contains(got, "$000C: 5A") {
		t.Fatalf("%q", got)
	}
	if got := s.enter("CLSX"); !strings.Contains(got, "invalid command: CLSX") {
		t.Fatalf("%q", got)
	}
}

// The firmware never stores into ROM, and its only I/O-page stores are soft
// switches (ADR 0064).
func TestFirmwareStoresNothingIntoROM(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	c := m.CPU
	var bad []uint16
	// Hook before Attach: the host restores CPU state, hooks included,
	// from the copy it takes there.
	c.OnStore = func(addr uint16, _ byte) {
		if addr >= computer.IOBase && !computer.IsSwitch(addr) && !computer.IsDevice(addr) {
			bad = append(bad, addr)
		}
	}
	var out bytes.Buffer
	h := monitor.Attach(c, &out)
	h.Type("")
	s := &fileSession{t: t, m: m, h: h, out: &out, dir: t.TempDir()}
	s.enter("D A000.A010")
	s.enter("A000: LDA #1")
	s.enter("")
	s.enter("CLS")
	inc := repoInclude(t)
	prog := s.write("k.asm", ".include \""+inc+"\"\n* = $A000\n"+
		"  JSR KCLS\n  LDA #$41\n  JSR KCHROUT\n  JSR KSCROLL\n  JSR KRSCROLL\n"+
		"  LDA #<pal\n  STA PALPTR\n  LDA #>pal\n  STA PALPTRH\n  LDX #9\n  JSR KSETPAL\n"+
		"  JSR KGRAPH\n  JSR KBCLS\n  LDA #10\n  STA BITX\n  LDA #0\n  STA BITXH\n  LDY #5\n  LDA #3\n  JSR KHPLOT\n"+
		"  JSR KTEXT\n  LDA #$77\n  STA $A100\n  RTS\npal:\n  .byte 1, 2, 3, 255\n")
	got := s.enter("RUN " + prog)
	if c.Memory[0xa100] != 0x77 {
		t.Fatalf("program did not finish: %q", got)
	}
	if len(bad) > 0 {
		t.Fatalf("firmware stored at $%04X (%d stores)", bad[0], len(bad))
	}
}

func TestShellAndViStoreNothingIntoROM(t *testing.T) {
	root := t.TempDir()
	if err := os.MkdirAll(filepath.Join(root, "bin"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, "bin", "vi"), viBinary(t), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, "e.asm"), []byte("LDA #1\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	fsys, err := osfs.Open(root)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var bad []uint16
	m.CPU.OnStore = func(addr uint16, _ byte) {
		if addr >= computer.IOBase && !computer.IsSwitch(addr) && !computer.IsDevice(addr) {
			bad = append(bad, addr)
		}
	}
	var out bytes.Buffer
	h := monitor.Attach(m.CPU, &out, monitor.WithFS(fsys), monitor.WithStart(monitor.Shell), monitor.WithPort(m))
	h.Keys("")
	for _, line := range []string{"ls -l", "ls > l.txt", "cat < l.txt | more", "rm l.txt", "cd bin", "ls", "cd ..", "mkdir d", "cat > n.txt"} {
		h.Type(line)
	}
	h.Keys("hi\r\x04")
	for _, line := range []string{"cat n.txt > m.txt", "cat m.txt nope", "frob", "vi e.asm"} {
		h.Type(line)
	}
	if !h.FullScreen() {
		t.Fatalf("vi did not open: %q", out.String())
	}
	h.Keys("jddONOP\x1b:w\r:q\r")
	h.Type("mon")
	if !strings.HasSuffix(out.String(), "* ") {
		t.Fatalf("out %q", out.String())
	}
	if len(bad) > 0 {
		t.Fatalf("firmware stored at $%04X (%d stores)", bad[0], len(bad))
	}
}
