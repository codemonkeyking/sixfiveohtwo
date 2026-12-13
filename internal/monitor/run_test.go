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
	h := monitor.Attach(m.CPU, &out, opts...)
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

const loadA42 = "* = $0C00\n  LDA #$42\n  RTS\n"

func TestAssembleFilePrintsOrigin(t *testing.T) {
	s := newFileSession(t)
	path := s.write("t.asm", loadA42)
	got := s.enter("A " + path)
	if !strings.Contains(got, "\n$0C00\n* ") {
		t.Fatalf("%q", got)
	}
	if !bytes.Equal(s.m.CPU.Memory[0x0c00:0x0c03], []byte{0xa9, 0x42, 0x60}) {
		t.Fatalf("% X", s.m.CPU.Memory[0x0c00:0x0c03])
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
	path := s.write("bad.asm", "* = $0C00\n  NOP\n  LDQ #1\n")
	before := s.m.CPU.Memory
	got := s.enter("A " + path)
	if !strings.Contains(got, "LDQ") || strings.Contains(got, "$0C00") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0x0c00] != before[0x0c00] {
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
	path := s.write("rom.asm", "* = $0C00\n  NOP\n* = $F000\n  NOP\n")
	monByte := s.m.CPU.Memory[0xf000]
	got := s.enter("RUN " + path)
	if !strings.Contains(got, "$F000") {
		t.Fatalf("%q", got)
	}
	if s.m.CPU.Memory[0xf000] != monByte || s.m.CPU.Memory[0x0c00] == 0xea {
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
	path := s.write("k.asm", "* = $0C00\n  JSR $FD0C\n  STA $0C80\n  LDA #$0D\n  JSR $FDED\n  RTS\n")
	got := s.enter("RUN " + path)
	if strings.Contains(got, "PC=") {
		t.Fatalf("returned before a key: %q", got)
	}
	start := s.out.Len()
	s.h.Keys("x")
	got = s.out.String()[start:]
	if s.m.CPU.Memory[0x0c80] != 'x'|0x80 && s.m.CPU.Memory[0x0c80] != 'x' {
		t.Fatalf("key %02X", s.m.CPU.Memory[0x0c80])
	}
	if !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("%q", got)
	}
}

func TestRunLongProgramInSlices(t *testing.T) {
	s := newFileSession(t)
	// About 33,000 instructions, so several GOSlice slices.
	path := s.write("loop.asm", "* = $0C00\n  LDY #$40\nouter:\n  LDX #0\ninner:\n  DEX\n  BNE inner\n  DEY\n  BNE outer\n  LDA #$77\n  RTS\n")
	if got := s.enter("RUN " + path); !strings.Contains(got, "A=$77") {
		t.Fatalf("%q", got)
	}
}

func TestRunBRKReports(t *testing.T) {
	s := newFileSession(t)
	path := s.write("b.asm", "* = $0C00\n  LDA #1\n  BRK\n")
	if got := s.enter("RUN " + path); !strings.Contains(got, "BRK stopped execution") {
		t.Fatalf("%q", got)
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
	spin := s.write("spin.asm", "* = $0C00\nspin:\n  JMP spin\n")
	hooks.breakAfter = 3
	got := s.enter("RUN " + spin)
	if !strings.Contains(got, "\n* ") || hooks.dones != 2 {
		t.Fatalf("%q %+v", got, hooks)
	}
	if strings.Contains(got, "BRK") {
		t.Fatalf("%q", got)
	}
}

func TestWindowRunPaintsAtKeyWait(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	path := filepath.Join(dir, "k.asm")
	if err := os.WriteFile(path, []byte("* = $0C00\n  JSR $FD0C\n  RTS\n"), 0o644); err != nil {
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
		return strings.TrimRight(string(m.CPU.Memory[base:base+80]), " ")
	}
	if !strings.HasPrefix(row(1), "A=") && !strings.Contains(row(1)+row(2), "PC=") {
		t.Fatalf("rows %q %q %q", row(0), row(1), row(2))
	}
}
