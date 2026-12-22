package monitor_test

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

type editSession struct {
	t    *testing.T
	m    *computer.Computer
	h    *monitor.Host
	out  *bytes.Buffer
	path string
}

var viImage struct {
	once sync.Once
	bin  []byte
	err  error
}

// viBinary assembles examples/bin/vi.asm once into a /bin binary: the load
// address, then the image. The image's extent is where two fills differ.
func viBinary(t *testing.T) []byte {
	t.Helper()
	viImage.once.Do(func() {
		var mems [2]*cpu.CPU
		var origin uint16
		for i, fill := range []byte{0x00, 0xff} {
			c := cpu.New()
			for a := range c.Memory {
				c.Memory[a] = fill
			}
			origin, viImage.err = assemble.AssembleFile(c, "../../examples/bin/vi.asm")
			if viImage.err != nil {
				return
			}
			mems[i] = c
		}
		end := int(origin)
		for a := int(origin); a < 0xd000; a++ {
			if mems[0].Memory[a] != 0x00 || mems[1].Memory[a] != 0xff {
				end = a + 1
			}
		}
		viImage.bin = append([]byte{byte(origin), byte(origin >> 8)}, mems[0].Memory[origin:end]...)
	})
	if viImage.err != nil {
		t.Fatal(viImage.err)
	}
	return viImage.bin
}

// newSession boots the OS shell on a temp root holding bin/vi and works in
// that root, so host paths and shell paths are the same relative names.
func newSession(t *testing.T) *editSession {
	t.Helper()
	root := t.TempDir()
	if err := os.MkdirAll(filepath.Join(root, "bin"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, "bin", "vi"), viBinary(t), 0o644); err != nil {
		t.Fatal(err)
	}
	t.Chdir(root)
	testroot.Install(t, root)
	fsys, err := osfs.Open(root)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	h := monitor.Attach(m.CPU, &out, monitor.WithFS(fsys), monitor.WithStart(monitor.Shell), monitor.WithPort(m))
	h.Keys("")
	return &editSession{t: t, m: m, h: h, out: &out}
}

// openEditor writes content (nil for no file) to name in the mounted root
// and enters vi name at the shell.
func openEditor(t *testing.T, name string, content []byte) *editSession {
	t.Helper()
	s := newSession(t)
	s.path = name
	if content != nil {
		if err := os.WriteFile(s.path, content, 0o644); err != nil {
			t.Fatal(err)
		}
	}
	s.h.Type("vi " + s.path)
	if !s.h.FullScreen() {
		t.Fatalf("editor did not open: %q", s.out.String())
	}
	return s
}

func (s *editSession) keys(raw string) {
	s.h.Keys(raw)
}

func (s *editSession) row(r int) string {
	base := 0x0400 + r*80
	return strings.TrimRight(string(s.m.Text()[base:base+80]), " ")
}

func (s *editSession) word(addr uint16) int {
	return int(s.m.CPU.Memory[addr]) | int(s.m.CPU.Memory[addr+1])<<8
}

func (s *editSession) text() string {
	gs := s.word(0x60) - 0x2000
	ge := s.word(0x62) - 0x2000
	return string(s.m.Banks[2][:gs]) + string(s.m.Banks[2][ge:0x8000])
}

// cursor returns the 0-based line and column.
func (s *editSession) cursor() (int, int) {
	return s.word(0x68), int(s.m.CPU.Memory[0x6d])
}

func (s *editSession) mode() byte {
	return s.m.CPU.Memory[0x6e]
}

func (s *editSession) wantCursor(line, col int) {
	s.t.Helper()
	l, c := s.cursor()
	if l != line || c != col {
		s.t.Fatalf("cursor line %d col %d, want %d %d", l, c, line, col)
	}
}

func (s *editSession) wantText(want string) {
	s.t.Helper()
	if got := s.text(); got != want {
		s.t.Fatalf("buffer %q, want %q", got, want)
	}
}

func lines(n int) []byte {
	var b strings.Builder
	for i := 1; i <= n; i++ {
		b.WriteString("L")
		b.WriteString(strings.Repeat("x", i%7))
		b.WriteString(itoa(i))
		b.WriteString("\n")
	}
	return []byte(b.String())
}

func itoa(n int) string {
	if n == 0 {
		return "0"
	}
	var d []byte
	for n > 0 {
		d = append([]byte{byte('0' + n%10)}, d...)
		n /= 10
	}
	return string(d)
}

func TestEditorShowsFile(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDA #1\nRTS\n"))
	if s.row(0) != "LDA #1" || s.row(1) != "RTS" || s.row(2) != "" {
		t.Fatalf("rows %q %q %q", s.row(0), s.row(1), s.row(2))
	}
	status := s.row(23)
	if !strings.HasPrefix(status, s.path) || !strings.Contains(status, "line 1") || strings.Contains(status, "[+]") {
		t.Fatalf("status %q", status)
	}
	s.wantCursor(0, 0)
	if s.mode() != 0 {
		t.Fatalf("mode %d", s.mode())
	}
}

func TestEditorCursorHighlight(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDA #1\n"))
	// $26 is $00 (black on black) after reset; the editor uses its own colors.
	if s.m.Text()[0x0b80] != 0x07 || s.m.Text()[0x0b81] != 0x70 || s.m.Text()[0x12ff] != 0x70 {
		t.Fatalf("colors %02X %02X %02X", s.m.Text()[0x0b80], s.m.Text()[0x0b81], s.m.Text()[0x12ff])
	}
}

func TestEditorNewFile(t *testing.T) {
	s := openEditor(t, "new.asm", nil)
	if !strings.Contains(s.row(23), "new.asm [new]") {
		t.Fatalf("status %q", s.row(23))
	}
	if _, err := os.Stat(s.path); !os.IsNotExist(err) {
		t.Fatalf("file created: %v", err)
	}
	s.wantText("")
}

func TestEditorRefusesOversizedFile(t *testing.T) {
	s := newSession(t)
	if err := os.WriteFile("big.asm", bytes.Repeat([]byte("A"), 40000), 0o644); err != nil {
		t.Fatal(err)
	}
	s.out.Reset()
	s.h.Type("vi big.asm")
	if s.h.FullScreen() {
		t.Fatal("editor opened")
	}
	if !strings.Contains(s.out.String(), "40000") || !strings.HasSuffix(s.out.String(), "/$ ") {
		t.Fatalf("out %q", s.out.String())
	}
	if s.m.Banks[2][0x7fff] != 0 || cpu.Load(s.m.CPU, 0x0813) != 0 {
		t.Fatal("memory changed")
	}
}

func TestEditorOpenErrorIsPrinted(t *testing.T) {
	s := newSession(t)
	s.out.Reset()
	s.h.Type("vi bin")
	if s.h.FullScreen() || !strings.Contains(s.out.String(), "vi: bin: Is a directory") {
		t.Fatalf("out %q", s.out.String())
	}
}

func TestEditorDownClampsColumn(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDA #1\nRTS\n"))
	s.keys("$")
	s.wantCursor(0, 5)
	s.keys("j")
	s.wantCursor(1, 2)
	s.keys("j")
	s.wantCursor(1, 2)
	s.keys("k")
	s.wantCursor(0, 2)
	s.keys("0")
	s.wantCursor(0, 0)
	s.keys("h")
	s.wantCursor(0, 0)
	s.keys("lll")
	s.wantCursor(0, 3)
	s.keys("llllllll")
	s.wantCursor(0, 5)
}

func TestEditorArrowKeys(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDA #1\nRTS\n"))
	s.keys("\x1b[C\x1b[C\x1b[B")
	s.wantCursor(1, 2)
	s.keys("\x1b[D\x1b[A")
	s.wantCursor(0, 1)
}

func TestEditorLineJumps(t *testing.T) {
	s := openEditor(t, "t.asm", lines(50))
	s.keys("G")
	s.wantCursor(49, 0)
	s.keys("gg")
	s.wantCursor(0, 0)
	s.keys("ll:30\r")
	s.wantCursor(29, 0)
	s.keys(":999\r")
	s.wantCursor(49, 0)
	s.keys(":1\r")
	s.wantCursor(0, 0)
	s.keys("gx")
	s.wantCursor(0, 0)
}

func TestEditorScrollsVertically(t *testing.T) {
	s := openEditor(t, "t.asm", lines(50))
	s.keys(":23\r")
	if s.row(0) != "Lx1" {
		t.Fatalf("row 0 %q", s.row(0))
	}
	s.keys("j")
	if s.row(0) != "Lxx2" || s.row(22) != "Lxxx24" {
		t.Fatalf("rows %q %q", s.row(0), s.row(22))
	}
	if !strings.Contains(s.row(23), "line 24") {
		t.Fatalf("status %q", s.row(23))
	}
	s.keys("G")
	if s.row(22) != "Lx50" {
		t.Fatalf("row 22 %q", s.row(22))
	}
	s.keys("gg")
	if s.row(0) != "Lx1" {
		t.Fatalf("row 0 %q", s.row(0))
	}
}

func TestEditorScrollsHorizontally(t *testing.T) {
	long := strings.Repeat("0123456789", 10)
	s := openEditor(t, "t.asm", []byte(long+"\nRTS\n"))
	if s.row(0) != long[:80] {
		t.Fatalf("row 0 %q", s.row(0))
	}
	s.keys("$")
	s.wantCursor(0, 99)
	if s.row(0) != long[20:] || s.row(1) != "" {
		t.Fatalf("rows %q %q", s.row(0), s.row(1))
	}
	s.keys("0")
	if s.row(0) != long[:80] {
		t.Fatalf("row 0 %q", s.row(0))
	}
}

func TestEditorShowsControlBytesAsDots(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("NOP\r\nA\tB\r\n"))
	if s.row(0) != "NOP" || s.row(1) != "A.B" {
		t.Fatalf("rows %q %q", s.row(0), s.row(1))
	}
	s.keys(":w\r")
	got, _ := os.ReadFile(s.path)
	if string(got) != "NOP\nA\tB\n" {
		t.Fatalf("file %q", got)
	}
}

func TestEditorInsertModes(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("NOP\nRTS\n"))
	s.keys("o")
	s.wantText("NOP\n\nRTS")
	s.wantCursor(1, 0)
	if s.mode() != 1 || !strings.Contains(s.row(23), "-- INSERT --") {
		t.Fatalf("mode %d status %q", s.mode(), s.row(23))
	}
	s.keys("CLC\x1b")
	s.wantText("NOP\nCLC\nRTS")
	s.wantCursor(1, 2)
	s.keys("O;x\x1b")
	s.wantText("NOP\n;x\nCLC\nRTS")
	s.wantCursor(1, 1)
	s.keys("jIa\x1b")
	s.wantText("NOP\n;x\naCLC\nRTS")
	s.keys("Az\x1b")
	s.wantText("NOP\n;x\naCLCz\nRTS")
	s.wantCursor(2, 4)
	s.keys("0ab\x1b")
	s.wantText("NOP\n;x\nabCLCz\nRTS")
	s.keys("0iq\x1b")
	s.wantText("NOP\n;x\nqabCLCz\nRTS")
}

func TestEditorTypeThenEscape(t *testing.T) {
	s := openEditor(t, "t.asm", nil)
	s.keys("iRTS\x1b")
	s.wantText("RTS")
	s.wantCursor(0, 2)
	if s.mode() != 0 || !strings.Contains(s.row(23), "[+]") {
		t.Fatalf("mode %d status %q", s.mode(), s.row(23))
	}
}

func TestEditorReturnAndBackspace(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("NOPRTS\n"))
	s.keys("llli\r")
	s.wantText("NOP\nRTS")
	s.wantCursor(1, 0)
	s.keys("\x7f")
	s.wantText("NOPRTS")
	s.wantCursor(0, 3)
	s.keys("\x08\x08")
	s.wantText("NRTS")
	s.keys("\x1b")
	s.wantCursor(0, 0)
}

func TestEditorInsertArrows(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("AB\nCD\n"))
	s.keys("i\x1b[C\x1b[C\x1b[B")
	s.wantCursor(1, 2)
	s.keys("\x1b[A\x1b[D")
	s.wantCursor(0, 1)
	s.keys("\x0bx\x1b")
	s.wantText("AxB\nCD")
}

func TestEditorDeletes(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("NOP\nRTS\n"))
	s.keys("x")
	s.wantText("OP\nRTS")
	s.keys("$x")
	s.wantText("O\nRTS")
	s.wantCursor(0, 0)
	s.keys("xx")
	s.wantText("\nRTS")
	s.keys("dd")
	s.wantText("RTS")
	s.keys("dd")
	s.wantText("")
	s.keys("ddx")
	s.wantText("")
}

func TestEditorDeleteLastLine(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("NOP\nRTS\n"))
	s.keys("jldd")
	s.wantText("NOP")
	s.wantCursor(0, 0)
	s.keys("P")
	s.wantText("RTS\nNOP")
	s.wantCursor(0, 0)
}

func TestEditorYankPut(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("NOP\n"))
	s.keys("p")
	s.wantText("NOP")
	s.keys("lyy")
	s.wantCursor(0, 1)
	s.keys("p")
	s.wantText("NOP\nNOP")
	s.wantCursor(1, 0)
	s.keys("ddkP")
	s.wantText("NOP\nNOP")
	s.wantCursor(0, 0)
	s.keys("dy")
	s.wantText("NOP\nNOP")
}

func TestEditorBufferFull(t *testing.T) {
	full := bytes.Repeat([]byte("A"), monitor.EditorBufBytes)
	s := openEditor(t, "t.asm", full)
	s.keys("iA")
	if s.text() != string(full) || !strings.Contains(s.row(23), "buffer full") {
		t.Fatalf("status %q len %d", s.row(23), len(s.text()))
	}
	s.keys("\x1byyp")
	if !strings.Contains(s.row(23), "buffer full") || s.text() != string(full) {
		t.Fatalf("status %q", s.row(23))
	}
}

func TestEditorWrite(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("RTS\n"))
	s.keys("ONOP\x1b:w\r")
	got, _ := os.ReadFile(s.path)
	if string(got) != "NOP\nRTS\n" {
		t.Fatalf("file %q", got)
	}
	if strings.Contains(s.row(23), "[+]") || !strings.Contains(s.row(23), "written") {
		t.Fatalf("status %q", s.row(23))
	}
	s.wantCursor(0, 2)
	s.wantText("NOP\nRTS")
}

func TestEditorWritePath(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("RTS\n"))
	other := "u.asm"
	s.keys("x:w " + other + "\r")
	got, _ := os.ReadFile(other)
	if string(got) != "TS\n" || !strings.HasPrefix(s.row(23), other) {
		t.Fatalf("file %q status %q", got, s.row(23))
	}
	orig, _ := os.ReadFile(s.path)
	if string(orig) != "RTS\n" {
		t.Fatalf("original %q", orig)
	}
}

func TestEditorWriteNewEmpty(t *testing.T) {
	s := openEditor(t, "new.asm", nil)
	s.keys(":w\r")
	got, err := os.ReadFile(s.path)
	if err != nil || len(got) != 0 || strings.Contains(s.row(23), "[new]") {
		t.Fatalf("file %q %v status %q", got, err, s.row(23))
	}
}

func TestEditorWriteFailure(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("RTS\n"))
	bad := s.path + "/nope.asm"
	s.keys("x:w " + bad + "\r")
	if !strings.Contains(s.row(23), "[+]") || !strings.Contains(s.row(23), "Not a directory") {
		t.Fatalf("status %q", s.row(23))
	}
	s.keys(":wq\r")
	if !s.h.FullScreen() {
		t.Fatal("wq quit after a failed write")
	}
}

func TestEditorQuit(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("RTS\n"))
	s.keys("x:q\r")
	if !s.h.FullScreen() || !strings.Contains(s.row(23), "unsaved changes") {
		t.Fatalf("status %q", s.row(23))
	}
	s.out.Reset()
	s.keys(":q!\r")
	if s.h.FullScreen() || !strings.HasSuffix(s.out.String(), "/$ ") {
		t.Fatalf("out %q", s.out.String())
	}
	got, _ := os.ReadFile(s.path)
	if string(got) != "RTS\n" {
		t.Fatalf("file %q", got)
	}
	if s.row(0) != "/$" {
		t.Fatalf("row 0 %q", s.row(0))
	}
}

func TestEditorQuitClean(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("RTS\n"))
	s.keys(":q\r")
	if s.h.FullScreen() {
		t.Fatal("still open")
	}
	s.out.Reset()
	s.h.Type("ls")
	if !strings.Contains(s.out.String(), "bin/") {
		t.Fatalf("shell after quit %q", s.out.String())
	}
}

func TestEditorWriteQuit(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("RTS\n"))
	s.keys("ONOP\x1b:wq\r")
	got, _ := os.ReadFile(s.path)
	if string(got) != "NOP\nRTS\n" || s.h.FullScreen() {
		t.Fatalf("file %q", got)
	}
}

func TestEditorCommandLine(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("RTS\n"))
	s.keys(":zz")
	if s.row(23) != ":zz" {
		t.Fatalf("command row %q", s.row(23))
	}
	s.keys("\r")
	if !strings.Contains(s.row(23), "unknown command") {
		t.Fatalf("status %q", s.row(23))
	}
	for _, cmd := range []string{":qq\r", ":q?\r", ":wx\r", ":x\r", ":w\x7f\x7f", ":ab\x1b", ":\r", ":\x01\r"} {
		s.keys(cmd)
	}
	s.wantText("RTS")
	if !s.h.FullScreen() {
		t.Fatal("left the editor")
	}
}

func TestEditorKeepsMainRAM(t *testing.T) {
	s := newSession(t)
	copy(s.m.CPU.Memory[0x3000:], []byte{0xa9, 0x42, 0x60})
	if err := os.WriteFile("t.asm", []byte("RTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	s.h.Type("vi t.asm")
	s.keys("ONOP\x1bdd:q!\r")
	if s.m.CPU.Memory[0x3000] != 0xa9 || s.m.CPU.Memory[0x3001] != 0x42 || s.m.CPU.Memory[0x3002] != 0x60 {
		t.Fatal("main RAM changed")
	}
	if cpu.Load(s.m.CPU, 0x0813) != 0 || cpu.Load(s.m.CPU, 0x0814) != 0 {
		t.Fatal("RAMRD or RAMWRT left on")
	}
}

func TestViNeedsPath(t *testing.T) {
	s := newSession(t)
	s.out.Reset()
	s.h.Type("vi")
	if !strings.Contains(s.out.String(), "vi: missing operand") || s.h.FullScreen() {
		t.Fatalf("out %q", s.out.String())
	}
}

func TestEditorScreenHooks(t *testing.T) {
	s := newSession(t)
	screen := &fakeScreen{}
	s.h.Screen = screen
	s.out.Reset()
	s.h.Type("vi t.asm")
	for _, k := range []string{"j", ":", "q", "\r"} {
		s.keys(k)
	}
	got := strings.Join(screen.calls, ",")
	if !strings.HasPrefix(got, "enter,paint,paint") || !strings.HasSuffix(got, "leave") {
		t.Fatalf("calls %s", got)
	}
	if strings.Contains(s.out.String(), "line") {
		t.Fatalf("editor text traced to output %q", s.out.String())
	}
}

func TestTranslateKeys(t *testing.T) {
	got := monitor.TranslateKeys([]byte("\x1b[A\x1b[B\x1bOC\x1b[D\x1b\x1b[Zq\x08\x7f\n"))
	want := []byte{0x10, 0x0e, 0x15, 0x08, 0x1b, 0x1b, '[', 'Z', 'q', 0x7f, 0x7f, 0x0d}
	if !bytes.Equal(got, want) {
		t.Fatalf("% X", got)
	}
}

func TestTranslateKeysTilde(t *testing.T) {
	got := monitor.TranslateKeys([]byte("\x1b[6~\x1b[5~\x1b[2~\x1b[3~\x06\x02\x1b[5"))
	want := []byte{0x06, 0x02, 0x0f, 0x7f, 0x06, 0x02, 0x1b, '[', '5'}
	if !bytes.Equal(got, want) {
		t.Fatalf("% X", got)
	}
}

func TestANSIScreen(t *testing.T) {
	var out bytes.Buffer
	screen := monitor.ANSIScreen{Out: &out, Text: new([65536]byte)}
	c := cpu.New()
	screen.Enter()
	screen.Paint(c)
	screen.Leave()
	if !strings.HasPrefix(out.String(), "\x1b[2J\x1b[H\x1b[H") || !strings.HasSuffix(out.String(), "\x1b[0m\x1b[2J\x1b[H") {
		t.Fatalf("%q", out.String())
	}
}

func (s *editSession) wantRow(r int, want string) {
	s.t.Helper()
	if got := s.row(r); got != want {
		s.t.Fatalf("row %d %q, want %q", r, got, want)
	}
}

func TestEditorPageForwardAndBack(t *testing.T) {
	s := openEditor(t, "t.asm", lines(100))
	s.keys("l\x06")
	s.wantRow(0, "Lx22")
	s.wantCursor(21, 0)
	s.keys("\x06")
	s.wantRow(0, "Lx43")
	s.wantCursor(42, 0)
	s.keys("\x02")
	s.wantRow(0, "Lx22")
	s.wantCursor(43, 0)
	s.keys("\x02")
	s.wantRow(0, "Lx1")
	s.wantCursor(22, 0)
	s.keys("\x02")
	s.wantRow(0, "Lx1")
	s.wantCursor(0, 0)
}

func TestEditorPageKeysFromTerminal(t *testing.T) {
	s := openEditor(t, "t.asm", lines(100))
	s.keys("\x1b[6~")
	s.wantCursor(21, 0)
	s.keys("\x1b[5~")
	s.wantCursor(22, 0)
	s.wantRow(0, "Lx1")
}

func TestEditorPageForwardStopsAtLastLine(t *testing.T) {
	s := openEditor(t, "t.asm", lines(30))
	s.keys("\x06")
	s.wantCursor(21, 0)
	s.wantRow(0, "Lx22")
	s.keys("\x06")
	s.wantCursor(29, 0)
	s.wantRow(0, "Lx22")
	s.keys("\x06")
	s.wantCursor(29, 0)
}

func TestEditorPageShortBuffer(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("NOP\nRTS\n"))
	s.keys("\x06")
	s.wantCursor(1, 0)
	s.keys("\x02")
	s.wantCursor(0, 0)
	s.wantText("NOP\nRTS")
}

func TestEditorColonDollar(t *testing.T) {
	s := openEditor(t, "t.asm", lines(50))
	s.keys(":$\r")
	s.wantCursor(49, 0)
	s.keys(":0\r")
	s.wantCursor(0, 0)
	s.keys(":$x\r")
	s.wantCursor(0, 0)
	if !strings.Contains(s.row(23), "unknown command") {
		t.Fatalf("status %q", s.row(23))
	}
}

func TestEditorColonNumberMovesBothWays(t *testing.T) {
	s := openEditor(t, "t.asm", lines(300))
	s.keys(":280\r")
	s.wantCursor(279, 0)
	s.keys(":256\r")
	s.wantCursor(255, 0)
	s.keys(":3\r")
	s.wantCursor(2, 0)
}

func TestEditorScreenTopAndBottom(t *testing.T) {
	s := openEditor(t, "t.asm", lines(50))
	s.keys("L")
	s.wantCursor(22, 0)
	s.wantRow(0, "Lx1")
	s.keys("jH")
	s.wantCursor(1, 0)
	s.wantRow(0, "Lxx2")
	short := openEditor(t, "s.asm", []byte("NOP\nRTS\n"))
	short.keys("L")
	short.wantCursor(1, 0)
}

func TestEditorWordMotions(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDA #$20\n  STA $0400,X ; hi_there\nRTS\n"))
	stops := [][2]int{{0, 0}, {0, 4}, {0, 6}, {1, 2}, {1, 6}, {1, 7}, {1, 11}, {1, 12}, {1, 14}, {1, 16}, {2, 0}}
	for _, at := range stops[1:] {
		s.keys("w")
		s.wantCursor(at[0], at[1])
	}
	s.keys("w")
	s.wantCursor(2, 2)
	for i := len(stops) - 1; i >= 0; i-- {
		s.keys("b")
		s.wantCursor(stops[i][0], stops[i][1])
	}
	s.keys("b")
	s.wantCursor(0, 0)
	s.wantText("LDA #$20\n  STA $0400,X ; hi_there\nRTS")
}

func TestEditorReplaceMode(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDA #1\nRTS\n"))
	s.keys("$R")
	if s.mode() != 2 || !strings.Contains(s.row(23), "-- REPLACE --") {
		t.Fatalf("mode %d status %q", s.mode(), s.row(23))
	}
	s.keys("42\x1b")
	s.wantText("LDA #42\nRTS")
	s.wantCursor(0, 6)
	if s.mode() != 0 || !strings.Contains(s.row(23), "[+]") {
		t.Fatalf("mode %d status %q", s.mode(), s.row(23))
	}
	s.keys("0RST\x1b")
	s.wantText("STA #42\nRTS")
	s.wantCursor(0, 1)
}

func TestEditorReplaceBackspaceAndReturn(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("ABCD\n"))
	s.keys("lRxy\x7f\x7f\x7f\x7f\x7f")
	s.wantText("AxyD")
	s.wantCursor(0, 0)
	s.keys("\x1bRq\r\x1b")
	s.wantText("q\nxyD")
	s.wantCursor(1, 0)
}

func TestEditorInsertKeyToggles(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("ABC\n"))
	s.keys("\x0f")
	if s.mode() != 1 {
		t.Fatalf("mode %d", s.mode())
	}
	s.keys("\x0fX")
	s.wantText("XBC")
	if s.mode() != 2 || !strings.Contains(s.row(23), "-- REPLACE --") {
		t.Fatalf("mode %d status %q", s.mode(), s.row(23))
	}
	s.keys("\x1b[2~Y\x1b")
	s.wantText("XYBC")
	if s.mode() != 0 || strings.Contains(s.row(23), "INSERT") {
		t.Fatalf("mode %d status %q", s.mode(), s.row(23))
	}
}

func TestEditorReplaceOneCharacter(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDX #1\n\nRTS\n"))
	s.keys("llrY")
	s.wantText("LDY #1\n\nRTS")
	s.wantCursor(0, 2)
	if s.mode() != 0 || !strings.Contains(s.row(23), "[+]") {
		t.Fatalf("mode %d status %q", s.mode(), s.row(23))
	}
	s.keys("r\x1br\x01rr")
	s.wantText("LDr #1\n\nRTS")
	s.keys("jrZ")
	s.wantText("LDr #1\n\nRTS")
	s.wantCursor(1, 0)
}

func TestEditorReplaceAtEndOfFullBuffer(t *testing.T) {
	full := bytes.Repeat([]byte("A"), monitor.EditorBufBytes)
	s := openEditor(t, "t.asm", full)
	s.keys("Rbc")
	if s.text()[:2] != "bc" || len(s.text()) != monitor.EditorBufBytes {
		t.Fatalf("len %d head %q", len(s.text()), s.text()[:2])
	}
}

func (s *editSession) wantRegister(kind byte, text string) {
	s.t.Helper()
	m := s.m.CPU.Memory
	got := string(m[0x0300 : 0x0300+int(m[0x72])])
	if m[0x73] != kind || got != text {
		s.t.Fatalf("register kind %d %q, want %d %q", m[0x73], got, kind, text)
	}
}

func TestEditorCountedMotions(t *testing.T) {
	s := openEditor(t, "t.asm", lines(50))
	s.keys("10j")
	s.wantCursor(10, 0)
	s.keys("3k")
	s.wantCursor(7, 0)
	s.keys("2l")
	s.wantCursor(7, 2)
	s.keys("1h")
	s.wantCursor(7, 1)
	s.keys("0")
	s.wantCursor(7, 0)
	s.keys("25G")
	s.wantCursor(24, 0)
	s.keys("3gg")
	s.wantCursor(2, 0)
	s.keys("100G")
	s.wantCursor(49, 0)
	s.keys("G")
	s.wantCursor(49, 0)
	s.keys("2\x1bj")
	s.wantCursor(49, 0)
	s.keys("gg2\x1bj")
	s.wantCursor(1, 0)
}

func TestEditorCountedWordAndDelete(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDA #$20 ; hi\n"))
	s.keys("3w")
	s.wantCursor(0, 9)
	s.keys("2b")
	s.wantCursor(0, 4)
	s.keys("0" + "3x")
	s.wantText(" #$20 ; hi")
	s.keys("20x")
	s.wantText("")
}

func TestEditorYankLineVariants(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("A\nB\nC\nD\n"))
	s.keys("j2Y")
	s.wantRegister(1, "B\nC")
	s.keys("GP")
	s.wantText("A\nB\nC\nB\nC\nD")
	s.wantCursor(3, 0)
	s.keys("gg3yyGp")
	s.wantText("A\nB\nC\nB\nC\nD\nA\nB\nC")
	s.wantCursor(6, 0)
	s.keys("9yy")
	s.wantRegister(1, "A\nB\nC")
	s.keys("ggY")
	s.wantRegister(1, "A")
}

func TestEditorCountedDeleteLines(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("A\nB\nC\n"))
	s.keys("2dd")
	s.wantText("C")
	s.wantRegister(1, "A\nB")
	s.keys("p")
	s.wantText("C\nA\nB")
	s.wantCursor(1, 0)
	s.keys("5dd")
	s.wantText("C")
	s.wantRegister(1, "A\nB")
}

func TestEditorYankWord(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("LDA #1\nRTS\n"))
	s.keys("yw")
	s.wantRegister(2, "LDA ")
	s.wantCursor(0, 0)
	s.keys("$p")
	s.wantText("LDA #1LDA \nRTS")
	s.wantCursor(0, 9)
	s.keys("04yw")
	s.wantRegister(2, "LDA #1LDA ")
	s.wantCursor(0, 0)
	s.keys("jyw")
	s.wantRegister(2, "RTS")
}

func TestEditorYankToEnd(t *testing.T) {
	s := openEditor(t, "t.asm", []byte("STA $0400\n\n"))
	s.keys("4ly$")
	s.wantRegister(2, "$0400")
	s.wantCursor(0, 4)
	s.keys("0P")
	s.wantText("$0400STA $0400\n")
	s.wantCursor(0, 4)
	s.keys("2p")
	s.wantText("$0400$0400$0400STA $0400\n")
	s.keys("jy$")
	s.wantRegister(0, "")
	s.keys("p")
	s.wantText("$0400$0400$0400STA $0400\n")
	s.wantCursor(1, 0)
}

func TestEditorColonClearsCount(t *testing.T) {
	s := openEditor(t, "t.asm", lines(50))
	s.keys("3:$\r")
	s.wantCursor(49, 0)
	s.keys("j")
	s.wantCursor(49, 0)
	s.keys(":20\r")
	s.wantCursor(19, 0)
}
