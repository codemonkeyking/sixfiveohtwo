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

// repoIncludeDir is the repo's include directory.
func repoIncludeDir(t *testing.T) string {
	t.Helper()
	return filepath.Dir(repoInclude(t))
}

func repoInclude(t *testing.T) string {
	_, file, _, _ := runtime.Caller(0)
	return filepath.Join(filepath.Dir(file), "..", "..", "include", "kernal.asm")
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

func TestFileCommandsAreRejected(t *testing.T) {
	s := newFileSession(t)
	src := s.write("hello.asm", "* = $A000\n  RTS\n")
	bin := s.write("in.bin", "\x00\xa0\xa9")
	out := filepath.Join(s.dir, "out.bin")
	before := s.m.CPU.Memory[0xa000]
	for _, line := range []string{"A " + src, "RUN " + src, "L " + bin, "S A00.AFF " + out, "RUN", "L", "S"} {
		if got := s.enter(line); !strings.Contains(got, "invalid command: "+line) {
			t.Fatalf("%q: %q", line, got)
		}
	}
	if s.m.CPU.Memory[0xa000] != before {
		t.Fatalf("$A000 %02X", s.m.CPU.Memory[0xa000])
	}
	if _, err := os.Stat(out); !os.IsNotExist(err) {
		t.Fatalf("out.bin: %v", err)
	}
}

func TestBareAExamines(t *testing.T) {
	s := newFileSession(t)
	s.m.CPU.Memory[0x0a] = 0x5a
	if got := s.enter("A"); !strings.Contains(got, "$000A: 5A") {
		t.Fatalf("%q", got)
	}
}

// longLoop is about 33,000 instructions, several slices of the host loop.
const longLoop = "  LDY #$40\nouter:\n  LDX #0\ninner:\n  DEX\n  BNE inner\n  DEY\n  BNE outer\n"

func TestShellProgramHooksPaceAndBreak(t *testing.T) {
	hooks := &countHooks{}
	s := newOS(t, map[string]string{
		"bin/quick.asm": "* = $A000\n  BRK\n  RTS\n",
		"bin/spin.asm":  "* = $A000\nspin:\n  JMP spin\n",
	}, monitor.WithRunHooks(hooks), monitor.WithTryKey(func() (byte, bool, bool) { return 'q', true, false }))
	s.enter("quick")
	if hooks.starts != 1 || hooks.syncs != 1 {
		t.Fatalf("%+v", hooks)
	}
	hooks.breakAfter = 3
	if got := s.enter("spin"); !strings.HasSuffix(got, "spin: interrupted\n/$ ") {
		t.Fatalf("%q", got)
	}
}

func TestShellProgramPollsTryKeyAtBRK(t *testing.T) {
	polls := 0
	s := newOS(t, map[string]string{"bin/frames.asm": framesAsm},
		monitor.WithTryKey(func() (byte, bool, bool) {
			polls++
			return 'q', polls == 3, false
		}))
	s.enter("frames")
	// Type does not wait, so each Keys call resumes the program one poll on.
	s.h.Keys("")
	s.h.Keys("")
	if polls != 3 || !strings.HasSuffix(s.out.String(), "frames\n/$ ") {
		t.Fatalf("polls %d %q", polls, s.out.String())
	}
}

func TestShellProgramHaltFromTryKey(t *testing.T) {
	s := newOS(t, map[string]string{"bin/frames.asm": framesAsm},
		monitor.WithTryKey(func() (byte, bool, bool) { return 0, false, true }))
	if got := s.enter("frames"); !strings.HasSuffix(got, "frames: interrupted\n/$ ") {
		t.Fatalf("%q", got)
	}
}

func TestShellProgramReadsAKey(t *testing.T) {
	s := newOS(t, map[string]string{
		"bin/key.asm": "* = $A000\n" + longLoop + "  JSR $FD0C\n  STA $3000\n  RTS\n",
	})
	if got := s.enter("key"); strings.HasSuffix(got, "/$ ") {
		t.Fatalf("returned before a key: %q", got)
	}
	s.h.Keys("x")
	if k := s.m.CPU.Memory[0x3000] & 0x7f; k != 'x' || !strings.HasSuffix(s.out.String(), "/$ ") {
		t.Fatalf("key %02X %q", k, s.out.String())
	}
}

func TestShellProgramCallsDoneOnceWhenItEnds(t *testing.T) {
	hooks := &countHooks{}
	s := newOS(t, map[string]string{
		"bin/quick.asm":  "* = $A000\n  RTS\n",
		"bin/crash":      string([]byte{0x00, 0xa0, 0xea, 0x02}),
		"bin/frames.asm": framesAsm,
	}, monitor.WithRunHooks(hooks))
	want := func(line string, ended int) {
		t.Helper()
		s.enter(line)
		if hooks.dones != ended || hooks.starts != ended {
			t.Fatalf("%s: %+v, want %d", line, hooks, ended)
		}
	}
	want("ls", 0)
	want("quick", 1)
	want("crash", 2)
	s.enter("frames")
	if hooks.dones != 2 {
		t.Fatalf("done while running: %+v", hooks)
	}
	s.h.Keys("\x03")
	if hooks.dones != 3 {
		t.Fatalf("interrupted: %+v", hooks)
	}
	want("quick | quick", 5)
	want("ls", 5)
}

// WithTyped types a line before any key of the session.
func TestTypedLineRunsFirst(t *testing.T) {
	s := newOS(t, map[string]string{"bin/one.asm": "* = $A000\n  INC $3000\n  RTS\n"}, monitor.WithTyped("one\r"))
	if got := s.out.String(); got != "/$ one\n/$ " || s.m.CPU.Memory[0x3000] != 1 {
		t.Fatalf("%q, ran %d times", got, s.m.CPU.Memory[0x3000])
	}
	s.want("one", "one\n/$ ")
}
