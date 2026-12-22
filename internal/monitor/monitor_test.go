package monitor_test

import (
	"bytes"
	"io"
	"os"
	"path/filepath"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

func TestFillKeySetsBit7(t *testing.T) {
	c := cpu.New()
	c.PC = 0xfd0c
	monitor.FillKey(c, 'A')
	if c.Memory[0x27] != ('A' | 0x80) {
		t.Fatalf("%02X", c.Memory[0x27])
	}
	if c.PC != 0xfd0c {
		t.Fatal("pc reset")
	}
}

func TestHostDoesNotParseCommands(t *testing.T) {
	if monitor.ParsesMonitorCommands() {
		t.Fatal("host must not dispatch examine/deposit/GO")
	}
}

func TestRDKEYPauseThenFill(t *testing.T) {
	c := cpu.New()
	c.PC = computer.KeyWait
	c.Memory[0x27] = 0
	if !computer.HostPause(c) {
		t.Fatal("should pause at RDKEY")
	}
	pc := c.PC
	computer.FillKey(c, func() (byte, bool) { return 'Q', true })
	if c.Memory[0x27] != ('Q' | 0x80) {
		t.Fatalf("%02X", c.Memory[0x27])
	}
	if c.PC != pc {
		t.Fatalf("pc %04X", c.PC)
	}
}

func TestStartWaitsAtRDKEYUntilStdinCloses(t *testing.T) {
	machine, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	in, writer := io.Pipe()
	var out bytes.Buffer
	done := make(chan struct{})
	go func() {
		monitor.Start(machine.CPU, in, &out)
		close(done)
	}()
	select {
	case <-done:
		t.Fatal("session returned before a key or stdin EOF")
	case <-time.After(150 * time.Millisecond):
	}
	if !strings.Contains(out.String(), "*") {
		t.Fatalf("prompt: %q", out.String())
	}
	if err := writer.Close(); err != nil {
		t.Fatal(err)
	}
	select {
	case <-done:
	case <-time.After(2 * time.Second):
		t.Fatal("session did not return after stdin EOF")
	}
}

type blankScreen struct{}

func (blankScreen) Enter()         {}
func (blankScreen) Paint(*cpu.CPU) {}
func (blankScreen) Leave()         {}

// windowRows runs keys through a window session and returns rows 0-3.
func windowRows(t *testing.T, keys string) []string {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	queue := []byte(keys)
	monitor.StartWindow(m.CPU, func() (byte, bool) {
		if len(queue) == 0 {
			return 0, false
		}
		k := queue[0]
		queue = queue[1:]
		return k, true
	}, blankScreen{})
	rows := make([]string, 4)
	for r := range rows {
		base := 0x0400 + r*80
		rows[r] = strings.TrimRight(string(m.Text()[base:base+80]), " ")
	}
	return rows
}

func TestWindowUnknownCommandIsOnItsOwnLine(t *testing.T) {
	got := windowRows(t, "zz\r")
	want := []string{"* zz", "invalid command: zz", "*", ""}
	if strings.Join(got, "|") != strings.Join(want, "|") {
		t.Fatalf("rows %q", got)
	}
}

func TestWindowBackspaceErases(t *testing.T) {
	got := windowRows(t, "10X\x7f\r")
	if got[0] != "* 10" || !strings.HasPrefix(got[1], "$0010:") || got[2] != "*" {
		t.Fatalf("rows %q", got)
	}
}

func TestTerminalBackspaceErases(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	h := monitor.Attach(m.CPU, &out)
	h.Type("")
	h.Keys("10X\x7f\r")
	if !strings.Contains(out.String(), "* 10X\b \b\n$0010:") {
		t.Fatalf("%q", out.String())
	}
}

// colorScreen records text-bank color RAM at every paint; the window paints
// at each RDKEY wait, so shots[i] is the screen while waiting for key i.
type colorScreen struct {
	tb    *[65536]byte
	shots [][]byte
}

func (s *colorScreen) Enter() {}
func (s *colorScreen) Leave() {}
func (s *colorScreen) Paint(*cpu.CPU) {
	s.shots = append(s.shots, append([]byte(nil), s.tb[0x0b80:0x1300]...))
}

func cursorShots(t *testing.T, m *computer.Computer, keys string, opts ...monitor.Option) [][]byte {
	t.Helper()
	screen := &colorScreen{tb: m.Text()}
	queue := []byte(keys)
	monitor.StartWindow(m.CPU, func() (byte, bool) {
		if len(queue) == 0 {
			return 0, false
		}
		k := queue[0]
		queue = queue[1:]
		return k, true
	}, screen, opts...)
	return screen.shots
}

func newComputer(t *testing.T) *computer.Computer {
	t.Helper()
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	return m
}

// cursorCells lists the indexes of cells colored $07 (PACKCOL $70 swapped).
func cursorCells(shot []byte) []int {
	var cells []int
	for i, b := range shot {
		if b == 0x07 {
			cells = append(cells, i)
		}
	}
	return cells
}

func TestWindowCursorFollowsTyping(t *testing.T) {
	shots := cursorShots(t, newComputer(t), "12\x7f\r")
	if len(shots) < 5 {
		t.Fatalf("paints %d", len(shots))
	}
	want := [][]int{{2}, {3}, {4}, {3}, {162}} // "1" dumps $0001 on row 1
	for i, cells := range want {
		got := cursorCells(shots[i])
		if len(got) != 1 || got[0] != cells[0] {
			t.Fatalf("wait %d cursor at %v, want %v", i, got, cells)
		}
	}
	if shots[1][2] != 0x70 || shots[4][4] != 0x70 {
		t.Fatalf("restored %02X %02X", shots[1][2], shots[4][4])
	}
}

func TestWindowCursorScrollsAfterWrap(t *testing.T) {
	m := newComputer(t)
	keys := strings.Repeat("\r", 23) + strings.Repeat("x", 78) + "\x7f"
	shots := cursorShots(t, m, keys)
	atWrap, afterBS := shots[23+78], shots[23+78+1]
	if got := cursorCells(atWrap); len(got) != 1 || got[0] != 23*80 {
		t.Fatalf("wrap cursor %v", got)
	}
	if got := cursorCells(afterBS); len(got) != 1 || got[0] != 22*80+79 {
		t.Fatalf("backspace cursor %v", got)
	}
	row22 := string(m.Text()[0x0400+22*80 : 0x0400+23*80])
	if row22 != "* "+strings.Repeat("x", 77)+" " {
		t.Fatalf("row 22 %q", row22)
	}
}

func TestWindowProgramKeyWaitHasNoCursor(t *testing.T) {
	root := t.TempDir()
	if err := os.WriteFile(filepath.Join(root, "k.asm"), []byte("* = $A000\n  JSR $FD0C\n  RTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	testroot.Install(t, root)
	fsys, err := osfs.Open(root)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	line := "./k.asm\r"
	mach := newComputer(t)
	shots := cursorShots(t, mach, line+"q", monitor.WithFS(fsys), monitor.WithStart(monitor.Shell), monitor.WithPort(mach))
	if len(shots) <= len(line) {
		t.Fatalf("paints %d", len(shots))
	}
	if got := cursorCells(shots[len(line)]); len(got) != 0 {
		t.Fatalf("program key wait shows cursor at %v", got)
	}
}
