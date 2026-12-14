package monitor_test

import (
	"bytes"
	"os"
	"path/filepath"
	"runtime"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
)

type fileSession struct {
	t   *testing.T
	m   *computer.Computer
	h   *monitor.Host
	out *bytes.Buffer
	dir string
}

func newFileSession(t *testing.T, opts ...monitor.Option) *fileSession {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	h := monitor.Attach(m.CPU, &out, append([]monitor.Option{monitor.WithBanks(m.Bank)}, opts...)...)
	h.Type("")
	return &fileSession{t: t, m: m, h: h, out: &out, dir: t.TempDir()}
}

func (s *fileSession) write(name, body string) string {
	s.t.Helper()
	path := filepath.Join(s.dir, name)
	if err := os.WriteFile(path, []byte(body), 0o644); err != nil {
		s.t.Fatal(err)
	}
	return path
}

// enter types a line and returns only the output it produced.
func (s *fileSession) enter(line string) string {
	start := s.out.Len()
	s.h.Type(line)
	return s.out.String()[start:]
}

func repoInclude(t *testing.T) string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Join(filepath.Dir(file), "..", "..", "include", "kernal.asm")
}

const loadA42 = "* = $A000\n  LDA #$42\n  RTS\n"

func TestAssembleFilePrintsOrigin(t *testing.T) {
	s := newFileSession(t)
	path := s.write("t.asm", loadA42)
	got := s.enter("A " + path)
	if !strings.Contains(got, "\n$A000\n* ") {
		t.Fatalf("%q", got)
	}
	if !bytes.Equal(s.m.CPU.Memory[0xa000:0xa003], []byte{0xa9, 0x42, 0x60}) {
		t.Fatalf("% X", s.m.CPU.Memory[0xa000:0xa003])
	}
	if s.h.A() != 0 {
		t.Fatalf("A ran the program: A=%02X", s.h.A())
	}
}

func TestAssembleFileResolvesIncludeFromItsFolder(t *testing.T) {
	s := newFileSession(t)
	inc, err := os.ReadFile(repoInclude(t))
	if err != nil {
		t.Fatal(err)
	}
	if err := os.Mkdir(filepath.Join(s.dir, "include"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(s.dir, "include", "kernal.asm"), inc, 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.Mkdir(filepath.Join(s.dir, "src"), 0o755); err != nil {
		t.Fatal(err)
	}
	path := s.write(filepath.Join("src", "k.asm"), ".include \"../include/kernal.asm\"\n* = $0D00\n  JSR KCLS\n  RTS\n")
	if got := s.enter("a " + path); !strings.Contains(got, "$0D00") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0x0d00] != 0x20 || s.m.CPU.Memory[0x0d01] != 0xe7 || s.m.CPU.Memory[0x0d02] != 0xff {
		t.Fatalf("% X", s.m.CPU.Memory[0x0d00:0x0d03])
	}
}

func TestBareAExamines(t *testing.T) {
	s := newFileSession(t)
	s.m.CPU.Memory[0x0a] = 0x5a
	if got := s.enter("A"); !strings.Contains(got, "$000A: 5A") {
		t.Fatalf("%q", got)
	}
}

func TestAssembleErrorLeavesMemory(t *testing.T) {
	s := newFileSession(t)
	path := s.write("bad.asm", "* = $A000\n  NOP\n  LDQ #1\n")
	before := s.m.CPU.Memory
	got := s.enter("A " + path)
	if !strings.Contains(got, "LDQ") || strings.Contains(got, "$A000") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0xa000] != before[0xa000] {
		t.Fatal("memory changed")
	}
	if !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("prompt %q", got)
	}
}

func TestAssembleMissingFile(t *testing.T) {
	s := newFileSession(t)
	missing := filepath.Join(s.dir, "nope.asm")
	if got := s.enter("RUN " + missing); !strings.Contains(got, "nope.asm") || strings.Contains(got, "PC=") {
		t.Fatalf("%q", got)
	}
}

func TestAssembleRefusesFirmware(t *testing.T) {
	s := newFileSession(t)
	path := s.write("rom.asm", "* = $A000\n  NOP\n* = $F000\n  NOP\n")
	monByte := s.m.CPU.Memory[0xf000]
	got := s.enter("RUN " + path)
	if !strings.Contains(got, "$F000") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0xf000] != monByte || s.m.CPU.Memory[0xa000] == 0xea {
		t.Fatal("memory changed")
	}
	if got := s.enter("R"); !strings.Contains(got, "A=$00") {
		t.Fatalf("ran: %q", got)
	}
}

func TestIncompleteFileCommands(t *testing.T) {
	s := newFileSession(t)
	for _, line := range []string{"RUN", "RUN  ", "A "} {
		if got := s.enter(line); !strings.Contains(got, "invalid command") {
			t.Fatalf("%q: %q", line, got)
		}
	}
	if got := s.enter("RUNX"); !strings.Contains(got, "invalid command") {
		t.Fatalf("RUNX: %q", got)
	}
}

func TestRunReturnsToPrompt(t *testing.T) {
	s := newFileSession(t)
	path := s.write("t.asm", loadA42)
	got := s.enter("run " + path)
	if !strings.Contains(got, "A=$42") || !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("%q", got)
	}
	if got := s.enter("R"); !strings.Contains(got, "A=$42") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0x28] != 0 {
		t.Fatalf("$28 %02X", s.m.CPU.Memory[0x28])
	}
}

func TestRunServesRDKEY(t *testing.T) {
	s := newFileSession(t)
	path := s.write("k.asm", "* = $A000\n  JSR $FD0C\n  STA $A080\n  LDA #$0D\n  JSR $FDED\n  RTS\n")
	got := s.enter("RUN " + path)
	if strings.Contains(got, "PC=") {
		t.Fatalf("returned before a key: %q", got)
	}
	start := s.out.Len()
	s.h.Keys("x")
	got = s.out.String()[start:]
	if s.m.CPU.Memory[0xa080] != 'x'|0x80 && s.m.CPU.Memory[0xa080] != 'x' {
		t.Fatalf("key %02X", s.m.CPU.Memory[0xa080])
	}
	if !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("%q", got)
	}
}

func TestRunLongProgramInSlices(t *testing.T) {
	s := newFileSession(t)
	// About 33,000 instructions, so several GOSlice slices.
	path := s.write("loop.asm", "* = $A000\n  LDY #$40\nouter:\n  LDX #0\ninner:\n  DEX\n  BNE inner\n  DEY\n  BNE outer\n  LDA #$77\n  RTS\n")
	if got := s.enter("RUN " + path); !strings.Contains(got, "A=$77") {
		t.Fatalf("%q", got)
	}
}

// frameLoop BRKs once per frame until KEYLAT is set, then returns the key.
const frameLoop = "* = $A000\nframe:\n  INC $A080\n  BRK\n  LDA $27\n  BEQ frame\n  RTS\n"

func TestRunBRKContinuesUntilKey(t *testing.T) {
	s := newFileSession(t)
	path := s.write("f.asm", frameLoop)
	got := s.enter("RUN " + path)
	if strings.Contains(got, "BRK stopped") || strings.Contains(got, "PC=") {
		t.Fatalf("stopped at BRK: %q", got)
	}
	s.h.Keys("")
	s.h.Keys("")
	if s.m.CPU.Memory[0xa080] < 2 {
		t.Fatalf("frames %d", s.m.CPU.Memory[0xa080])
	}
	start := s.out.Len()
	s.h.Keys("q")
	got = s.out.String()[start:]
	if !strings.Contains(got, "A=$F1") || strings.Contains(got, "BRK stopped") || !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("%q", got)
	}
}

func TestRunCtrlCAtBRKBreaks(t *testing.T) {
	s := newFileSession(t)
	path := s.write("f.asm", frameLoop)
	s.enter("RUN " + path)
	start := s.out.Len()
	s.h.Keys("\x03")
	if got := s.out.String()[start:]; !strings.HasSuffix(got, "\n* ") || strings.Contains(got, "BRK stopped") {
		t.Fatalf("%q", got)
	}
}

func TestRunBRKPollsTryKey(t *testing.T) {
	polls := 0
	s := newFileSession(t, monitor.WithTryKey(func() (byte, bool, bool) {
		polls++
		if polls < 3 {
			return 0, false, false
		}
		return 'q', true, false
	}))
	path := s.write("f.asm", frameLoop)
	s.enter("RUN " + path)
	// Type does not wait, so each Keys call resumes the program one poll on.
	s.h.Keys("")
	s.h.Keys("")
	if got := s.out.String(); !strings.Contains(got, "A=$F1") || polls != 3 {
		t.Fatalf("polls %d %q", polls, got)
	}
}

func TestRunBRKHaltFromTryKeyBreaks(t *testing.T) {
	s := newFileSession(t, monitor.WithTryKey(func() (byte, bool, bool) { return 0, false, true }))
	path := s.write("f.asm", frameLoop)
	if got := s.enter("RUN " + path); !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("%q", got)
	}
}

func TestRunRestoresPalette(t *testing.T) {
	s := newFileSession(t)
	inc := repoInclude(t)
	before := append([]byte(nil), s.m.Text()[0x131c:0x1320]...)
	// SETPAL slot 7, then GETPAL it back into $0300 to prove it changed.
	path := s.write("p.asm", ".include \""+inc+"\"\n* = $0800\n  LDA #<tan\n  STA PALPTR\n  LDA #>tan\n  STA PALPTRH\n  LDX #7\n  JSR KSETPAL\n  LDA #0\n  STA PALPTR\n  LDA #3\n  STA PALPTRH\n  LDX #7\n  JSR KGETPAL\n  LDA $0300\n  RTS\ntan:\n  .byte 230, 210, 160, 255\n")
	got := s.enter("RUN " + path)
	if !strings.Contains(got, "A=$E6") {
		t.Fatalf("SETPAL did not run: %q", got)
	}
	if !bytes.Equal(s.m.Text()[0x131c:0x1320], before) {
		t.Fatalf("slot 7 % X want % X", s.m.Text()[0x131c:0x1320], before)
	}
}

type countHooks struct {
	starts, syncs, dones int
	breakAfter           int
}

func (c *countHooks) Start(uint64) { c.starts++ }
func (c *countHooks) Sync(uint64)  { c.syncs++ }
func (c *countHooks) Done()        { c.dones++ }
func (c *countHooks) Break() bool {
	if c.breakAfter == 0 {
		return false
	}
	c.breakAfter--
	return c.breakAfter == 0
}

func TestRunHooksPaceAndBreak(t *testing.T) {
	hooks := &countHooks{}
	s := newFileSession(t, monitor.WithRunHooks(hooks))
	path := s.write("t.asm", loadA42)
	s.enter("RUN " + path)
	if hooks.starts != 1 || hooks.syncs < 1 || hooks.dones != 1 {
		t.Fatalf("%+v", hooks)
	}
	spin := s.write("spin.asm", "* = $A000\nspin:\n  JMP spin\n")
	hooks.breakAfter = 3
	got := s.enter("RUN " + spin)
	if !strings.Contains(got, "\n* ") || hooks.dones != 2 {
		t.Fatalf("%q %+v", got, hooks)
	}
	if strings.Contains(got, "BRK") {
		t.Fatalf("%q", got)
	}
}

func TestRunFramedProgramSyncsOnlyAtBRK(t *testing.T) {
	hooks := &countHooks{}
	polls := 0
	s := newFileSession(t, monitor.WithRunHooks(hooks), monitor.WithTryKey(func() (byte, bool, bool) {
		polls++
		return 'q', polls == 3, false
	}))
	// Each frame runs about 33,000 instructions, several GOSlice slices.
	path := s.write("w.asm", "* = $A000\nframe:\n  BRK\n  LDA $27\n  BNE done\n  LDY #$40\nouter:\n  LDX #0\ninner:\n  DEX\n  BNE inner\n  DEY\n  BNE outer\n  JMP frame\ndone:\n  RTS\n")
	s.enter("RUN " + path)
	s.h.Keys("")
	s.h.Keys("")
	if !strings.HasSuffix(s.out.String(), "\n* ") {
		t.Fatalf("%q", s.out.String())
	}
	// One sync per BRK (3) and one when the program returns.
	if hooks.syncs != 4 {
		t.Fatalf("syncs %d, want 4", hooks.syncs)
	}
}

func TestWindowRunPaintsAtKeyWait(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	path := filepath.Join(dir, "k.asm")
	if err := os.WriteFile(path, []byte("* = $A000\n  JSR $FD0C\n  RTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	screen := &fakeScreen{}
	queue := []byte("RUN " + path + "\rq")
	monitor.StartWindow(m.CPU, func() (byte, bool) {
		if len(queue) == 0 {
			return 0, false
		}
		k := queue[0]
		queue = queue[1:]
		return k, true
	}, screen)
	if len(screen.calls) < 2 {
		t.Fatalf("%v", screen.calls)
	}
	row := func(r int) string {
		base := 0x0400 + r*80
		return strings.TrimRight(string(m.Text()[base:base+80]), " ")
	}
	if !strings.HasPrefix(row(1), "A=") && !strings.Contains(row(1)+row(2), "PC=") {
		t.Fatalf("rows %q %q %q", row(0), row(1), row(2))
	}
}

// pageRow returns text row r of the page with trailing blanks removed.
func pageRow(s *fileSession, r int) string {
	base := 0x0400 + r*80
	return strings.TrimRight(string(s.m.Text()[base:base+80]), " \x00")
}

// rowStarting returns the first row that starts with prefix, or -1.
func rowStarting(s *fileSession, prefix string) int {
	for r := 0; r < 24; r++ {
		if strings.HasPrefix(pageRow(s, r), prefix) {
			return r
		}
	}
	return -1
}

func colorAt(s *fileSession, r, col int) byte {
	return s.m.Text()[0x0b80+r*80+col]
}

const colorHI = "* = $A000\n  LDA #$1E\n  STA $26\n  LDA #$48\n  JSR $FDED\n  LDA #$49\n  JSR $FDED\n"

func TestRunEndsMidLineStartsFreshLineInMonitorColor(t *testing.T) {
	s := newFileSession(t)
	path := s.write("c.asm", colorHI+"  RTS\n")
	got := s.enter("RUN " + path)
	if !strings.Contains(got, "HI\nA=") {
		t.Fatalf("%q", got)
	}
	hi := rowStarting(s, "HI")
	if hi < 0 || !strings.HasPrefix(pageRow(s, hi+1), "A=") {
		t.Fatalf("HI row %d next %q", hi, pageRow(s, hi+1))
	}
	if s.m.CPU.Memory[0x26] != 0x70 {
		t.Fatalf("PACKCOL %02X", s.m.CPU.Memory[0x26])
	}
	if c := colorAt(s, hi+1, 0); c != 0x70 {
		t.Fatalf("state color %02X", c)
	}
	prompt := rowStarting(s, "*")
	for r := hi + 1; r < 24; r++ {
		if strings.HasPrefix(pageRow(s, r), "*") {
			prompt = r
		}
	}
	if colorAt(s, prompt, 0) != 0x70 {
		t.Fatalf("prompt row %d color %02X", prompt, colorAt(s, prompt, 0))
	}
}

func TestRunEndingWithCRAddsNoBlankRow(t *testing.T) {
	s := newFileSession(t)
	path := s.write("n.asm", colorHI+"  LDA #$0D\n  JSR $FDED\n  RTS\n")
	got := s.enter("RUN " + path)
	if !strings.Contains(got, "HI\nA=") {
		t.Fatalf("%q", got)
	}
	hi := rowStarting(s, "HI")
	if hi < 0 || !strings.HasPrefix(pageRow(s, hi+1), "A=") {
		t.Fatalf("HI row %d next %q", hi, pageRow(s, hi+1))
	}
}

func TestRunUnknownOpcodeReportsAtColumnZeroInMonitorColor(t *testing.T) {
	s := newFileSession(t)
	path := s.write("u.asm", "* = $A000\n  LDA #$1E\n  STA $26\n  LDA #$58\n  JSR $FDED\n  .byte $02\n")
	got := s.enter("RUN " + path)
	if !strings.Contains(got, "X\nA=") {
		t.Fatalf("%q", got)
	}
	r := rowStarting(s, "unimplemented opcode")
	if r < 0 || colorAt(s, r, 0) != 0x70 {
		t.Fatalf("unknown row %d %q", r, got)
	}
}

func TestFailedRunKeepsPACKCOL(t *testing.T) {
	s := newFileSession(t)
	s.m.CPU.Memory[0x26] = 0x1e
	path := s.write("bad.asm", "* = $A000\n  LDQ #1\n")
	s.enter("RUN " + path)
	if s.m.CPU.Memory[0x26] != 0x1e {
		t.Fatalf("PACKCOL %02X", s.m.CPU.Memory[0x26])
	}
}

// The window's starting color and the color RUN restores are the same byte.
func TestRunRestoresWindowStartColor(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	monitor.StartWindow(m.CPU, func() (byte, bool) { return 0, false }, &fakeScreen{})
	seed := m.CPU.Memory[0x26]
	// run_reset: LDA #MONCOL / STA $26 / LDA $24 / BNE crout
	pattern := []byte{0x85, 0x26, 0xa5, 0x24, 0xd0}
	for addr := 0xf002; addr < 0xf7f0; addr++ {
		if bytes.Equal(m.CPU.Memory[addr:addr+5], pattern) && m.CPU.Memory[addr-2] == 0xa9 {
			if got := m.CPU.Memory[addr-1]; got != seed {
				t.Fatalf("run_reset loads %02X, StartWindow seeds %02X", got, seed)
			}
			return
		}
	}
	t.Fatal("run_reset not found in the monitor image")
}

func TestAssembledFileNamesTitle(t *testing.T) {
	var names []string
	s := newFileSession(t, monitor.WithTitle(func(name string) { names = append(names, name) }))
	s.enter("RUN " + s.write("hello.asm", loadA42))
	s.enter("A " + s.write("ttt.asm", loadA42))
	s.enter("A " + s.write("bad.asm", "* = $A000\n  LDQ #1\n"))
	s.enter("A " + s.dir + "/missing.asm")
	if strings.Join(names, ",") != "hello,ttt" {
		t.Fatalf("names %q", names)
	}
}
