package monitor_test

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

type osSession struct {
	t   *testing.T
	m   *computer.Computer
	h   *monitor.Host
	out *bytes.Buffer
	dir string
	fs  *osfs.FS
}

// newOS mounts a temp dir holding files (a trailing / makes a directory)
// and boots the shell on it.
func newOS(t *testing.T, files map[string]string, opts ...monitor.Option) *osSession {
	t.Helper()
	dir := t.TempDir()
	for name, body := range files {
		p := filepath.Join(dir, name)
		if strings.HasSuffix(name, "/") {
			if err := os.MkdirAll(p, 0o755); err != nil {
				t.Fatal(err)
			}
			continue
		}
		if err := os.MkdirAll(filepath.Dir(p), 0o755); err != nil {
			t.Fatal(err)
		}
		// @INC@ names the repo's include directory, relative to the file: a
		// root-absolute include would be read from the root (ADR 0086).
		inc, err := filepath.Rel(filepath.Dir(p), repoIncludeDir(t))
		if err != nil {
			t.Fatal(err)
		}
		body = strings.ReplaceAll(body, "@INC@", filepath.ToSlash(inc))
		if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	testroot.Install(t, dir)
	fsys, err := osfs.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	if fsys.IncludeDir, err = filepath.Abs("../../include"); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	opts = append([]monitor.Option{monitor.WithFS(fsys), monitor.WithStart(monitor.Shell), monitor.WithPort(m)}, opts...)
	h := monitor.Attach(m.CPU, &out, opts...)
	h.Keys("")
	return &osSession{t: t, m: m, h: h, out: &out, dir: dir, fs: fsys}
}

// enter types a line and returns the output it produced.
func (s *osSession) enter(line string) string {
	start := s.out.Len()
	s.h.Type(line)
	return s.out.String()[start:]
}

func (s *osSession) file(name string) string {
	s.t.Helper()
	b, err := os.ReadFile(filepath.Join(s.dir, name))
	if err != nil {
		s.t.Fatal(err)
	}
	return string(b)
}

func (s *osSession) want(line, want string) {
	s.t.Helper()
	if got := s.enter(line); got != want {
		s.t.Fatalf("%s:\n got %q\nwant %q", line, got, want)
	}
}

func TestShellBootPrompt(t *testing.T) {
	s := newOS(t, nil)
	if s.out.String() != "/$ " || s.h.FullScreen() {
		t.Fatalf("boot %q", s.out.String())
	}
	if s.m.Text()[0x0400] != '/' || s.m.Text()[0x0401] != '$' {
		t.Fatal("prompt not on row 0")
	}
}

func TestShellCd(t *testing.T) {
	s := newOS(t, map[string]string{"bin/": "", "a.txt": "x"})
	s.want("cd bin", "cd bin\n/bin$ ")
	s.want("cd nope", "cd nope\ncd: nope: No such file or directory\n/bin$ ")
	s.want("cd ../a.txt", "cd ../a.txt\ncd: ../a.txt: Not a directory\n/bin$ ")
	s.want("cd ../../..", "cd ../../..\n/$ ")
	s.want("cd bin", "cd bin\n/bin$ ")
	s.want("cd", "cd\n/$ ")
}

func TestShellMkdir(t *testing.T) {
	s := newOS(t, map[string]string{"a.txt": "x"})
	s.want("mkdir src", "mkdir src\n/$ ")
	s.want("ls", "ls\na.txt  bin/   src/\n/$ ")
	s.want("mkdir src", "mkdir src\nmkdir: src: File exists\n/$ ")
	s.want("mkdir x/y", "mkdir x/y\nmkdir: x/y: No such file or directory\n/$ ")
	s.want("mkdir", "mkdir\nmkdir: missing operand\n/$ ")
	if info, err := os.Stat(filepath.Join(s.dir, "src")); err != nil || !info.IsDir() {
		t.Fatalf("host dir %v", err)
	}
}

func TestShellLs(t *testing.T) {
	s := newOS(t, map[string]string{"a.txt": "12345", "bin/": "", "bin/vi": "xx"})
	s.want("ls -l", "ls -l\n-        5 a.txt\nd        - bin/\n/$ ")
	s.want("ls bin", "ls bin\nsh.asm  vi\n/$ ")
	s.want("ls -l a.txt", "ls -l a.txt\n-        5 a.txt\n/$ ")
	s.want("ls nope", "ls nope\nls: nope: No such file or directory\n/$ ")
	s.want("ls -x", "ls -x\na.txt  bin/\n/$ ")
}

func TestShellLsLargeSize(t *testing.T) {
	s := newOS(t, map[string]string{"big": strings.Repeat("a", 1234567)})
	s.want("ls -l", "ls -l\n-  1234567 big\nd        - bin/\n/$ ")
}

func TestShellCat(t *testing.T) {
	s := newOS(t, map[string]string{"a": "1\n", "b": "2\n", "bin/": "", "big": strings.Repeat("x", 300) + "\n"})
	s.want("cat a b", "cat a b\n1\n2\n/$ ")
	s.want("cat nope a", "cat nope a\ncat: nope: No such file or directory\n1\n/$ ")
	s.want("cat bin", "cat bin\ncat: bin: Is a directory\n/$ ")
	if got := s.enter("cat big"); !strings.Contains(got, strings.Repeat("x", 300)) {
		t.Fatalf("big %q", got)
	}
}

func TestShellCatRedirect(t *testing.T) {
	s := newOS(t, map[string]string{"a": "xyz", "bin/": ""})
	s.want("cat a > b", "cat a > b\n/$ ")
	if got := s.file("b"); got != "xyz" {
		t.Fatalf("b %q", got)
	}
	s.enter("cat > n.txt")
	s.h.Keys("hello\rworld\r\x04")
	if got := s.file("n.txt"); got != "hello\nworld\n" {
		t.Fatalf("n.txt %q", got)
	}
	if !strings.HasSuffix(s.out.String(), "world\n/$ ") {
		t.Fatalf("out %q", s.out.String())
	}
	s.want("cat >", "cat >\nmissing file after >\n/$ ")
	s.want("cat a > bin", "cat a > bin\nbin: Is a directory\n/$ ")
}

func TestShellLineEditing(t *testing.T) {
	s := newOS(t, map[string]string{"bin/": ""})
	s.h.Keys("lx\x7f\x08\x08ls\x01\r")
	if !strings.HasSuffix(s.out.String(), "bin/\n/$ ") {
		t.Fatalf("out %q", s.out.String())
	}
	s.h.Keys("\r   \r\x04")
	if !strings.HasSuffix(s.out.String(), "/$ ") {
		t.Fatalf("blank %q", s.out.String())
	}
}

func TestShellBinPrograms(t *testing.T) {
	s := newOS(t, map[string]string{
		"bin/hello.asm": ".include \"@INC@/kernal.asm\"\n* = $A000\n  LDA #$48\n  JSR KCOUT\n  LDA #$49\n  JSR KCOUT\n  LDA #$0D\n  JMP KCOUT\n",
		"bin/hi":        string([]byte{0x00, 0xb0, 0xa9, 0x5a, 0x8d, 0x00, 0x30, 0x60}),
		"bin/bad.asm":   "* = $F000\nRTS\n",
		"bin/oops.asm":  "* = $A000\nLDQ #1\n",
	})
	s.want("hello", "hello\nHI\n/$ ")
	s.want("hi", "hi\n/$ ")
	if s.m.CPU.Memory[0x3000] != 0x5a {
		t.Fatal("binary did not run")
	}
	s.want("frob", "frob\nfrob: command not found\n/$ ")
	s.want("bad", "bad\nbad: writes firmware at $F000\n/$ ")
	if got := s.enter("oops"); !strings.Contains(got, "oops: ") || !strings.Contains(got, "LDQ") {
		t.Fatalf("oops %q", got)
	}
}

// binaryOf assembles a source file into a /bin binary: the load address,
// then the image, whose extent is where two memory fills differ.
func binaryOf(t *testing.T, path string) []byte {
	t.Helper()
	var mems [2]*cpu.CPU
	var origin uint16
	for i, fill := range []byte{0x00, 0xff} {
		c := cpu.New()
		for a := range c.Memory {
			c.Memory[a] = fill
		}
		o, err := assemble.AssembleFile(c, path)
		if err != nil {
			t.Fatal(err)
		}
		origin, mems[i] = o, c
	}
	end := int(origin)
	for a := int(origin); a < 0xd000; a++ {
		if mems[0].Memory[a] != 0x00 || mems[1].Memory[a] != 0xff {
			end = a + 1
		}
	}
	return append([]byte{byte(origin), byte(origin >> 8)}, mems[0].Memory[origin:end]...)
}

func TestShellRunsByPath(t *testing.T) {
	echo := binaryOf(t, "../../examples/bin/echo.asm")
	var titles []string
	s := newOS(t, map[string]string{
		"games/hi.asm": ".include \"@INC@/kernal.asm\"\n* = $A000\n  LDA #$48\n  JSR KCOUT\n  LDA #$49\n  JSR KCOUT\n  LDA #$0D\n  JMP KCOUT\n",
		"tools/echo":   string(echo),
		"bin/hi.asm":   "* = $A000\nRTS\n",
		"bad.asm":      "* = $F000\nRTS\n",
		"lone.asm":     "* = $A000\nRTS\n",
	}, monitor.WithTitle(func(name string) { titles = append(titles, name) }))
	s.want("cd games", "cd games\n/games$ ")
	s.want("./hi.asm", "./hi.asm\nHI\n/games$ ")
	s.want("/tools/echo one two", "/tools/echo one two\none two\n/games$ ")
	s.want("cd ..", "cd ..\n/$ ")
	s.want("x/hi", "x/hi\nx/hi: No such file or directory\n/$ ")
	s.want("./bin", "./bin\n./bin: Is a directory\n/$ ")
	s.want("./bad.asm", "./bad.asm\n./bad.asm: writes firmware at $F000\n/$ ")
	s.want("lone.asm", "lone.asm\nlone.asm: command not found\n/$ ")
	s.want("hi.asm", "hi.asm\n/$ ")
	if s.m.CPU.Memory[0xf000] == 0x60 {
		t.Fatal("firmware written")
	}
	if strings.Join(titles, ",") != "hi,echo,hi" {
		t.Fatalf("titles %v", titles)
	}
}

const framesAsm = "* = $A000\nloop:\n  INC $3000\n  BRK\n  LDA $27\n  BPL loop\n  RTS\n"

func TestShellProgramDrawsFramesUntilKey(t *testing.T) {
	s := newOS(t, map[string]string{"bin/frames.asm": framesAsm})
	s.enter("frames")
	if s.m.CPU.Memory[0x3000] != 1 || strings.HasSuffix(s.out.String(), "/$ ") {
		t.Fatalf("first frame: $3000=%d out %q", s.m.CPU.Memory[0x3000], s.out.String())
	}
	s.h.Keys("x")
	if s.m.CPU.Memory[0x3000] != 2 || !strings.HasSuffix(s.out.String(), "frames\n/$ ") {
		t.Fatalf("$3000=%d out %q", s.m.CPU.Memory[0x3000], s.out.String())
	}
	if s.m.CPU.Memory[0x27] != 0 {
		t.Fatal("key left latched")
	}
	s.want("ls", "ls\nbin/\n/$ ")
}

func TestShellProgramCtrlCAndCrash(t *testing.T) {
	s := newOS(t, map[string]string{
		"bin/frames.asm": framesAsm,
		"bin/crash":      string([]byte{0x00, 0xa0, 0xea, 0x02}),
	})
	s.enter("frames")
	s.h.Keys("\x03")
	if !strings.HasSuffix(s.out.String(), "frames: interrupted\n/$ ") {
		t.Fatalf("out %q", s.out.String())
	}
	s.want("crash", "crash\ncrash: stopped at $A001 (unknown)\n/$ ")
	s.want("ls", "ls\nbin/\n/$ ")
}

func TestShellRunsLifeByPath(t *testing.T) {
	fsys, err := osfs.Open("../../examples")
	if err != nil {
		t.Fatal(err)
	}
	if fsys.IncludeDir, err = filepath.Abs("../../include"); err != nil {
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
	h.Type("./life.asm")
	if strings.Contains(out.String(), "life.asm:") || strings.HasSuffix(out.String(), "/$ ") {
		t.Fatalf("life did not keep running: %q", out.String())
	}
	h.Keys("q")
	if !strings.HasSuffix(out.String(), "/$ ") {
		t.Fatalf("no prompt after a key: %q", out.String())
	}
}

func TestShellExamplesRoot(t *testing.T) {
	fsys, err := osfs.Open("../../examples")
	if err != nil {
		t.Fatal(err)
	}
	if fsys.IncludeDir, err = filepath.Abs("../../include"); err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	var titles []string
	h := monitor.Attach(m.CPU, &out, monitor.WithFS(fsys), monitor.WithStart(monitor.Shell), monitor.WithPort(m),
		monitor.WithTitle(func(name string) { titles = append(titles, name) }))
	h.Keys("")
	h.Type("echo one  two")
	if !strings.HasSuffix(out.String(), "echo one  two\none  two\n/$ ") {
		t.Fatalf("echo %q", out.String())
	}
	h.Type("vi hello.asm")
	if !h.FullScreen() || !strings.HasPrefix(rowText(m, 23), "hello.asm") {
		t.Fatalf("vi %q", rowText(m, 23))
	}
	h.Keys(":q\r")
	if h.FullScreen() || strings.Join(titles, ",") != "echo,vi" {
		t.Fatalf("full %v titles %v", h.FullScreen(), titles)
	}
}

func rowText(m *computer.Computer, r int) string {
	base := 0x0400 + r*80
	return strings.TrimRight(string(m.Text()[base:base+80]), " ")
}

func TestShellScreenSyscall(t *testing.T) {
	s := newOS(t, map[string]string{
		"bin/full": string([]byte{0x00, 0xa0, 0xa9, 0x01, 0x20, 0x1b, 0xd9, 0x4c, 0x0c, 0xfd}),
	})
	screen := &fakeScreen{}
	s.h.Screen = screen
	s.h.Type("full")
	if !s.h.FullScreen() {
		t.Fatal("not full screen")
	}
	s.h.Keys("x")
	if s.h.FullScreen() || !strings.HasPrefix(strings.Join(screen.calls, ","), "enter,paint") || !strings.HasSuffix(strings.Join(screen.calls, ","), "leave") {
		t.Fatalf("calls %v full %v", screen.calls, s.h.FullScreen())
	}
}

func TestShellMonLoadsFile(t *testing.T) {
	s := newOS(t, map[string]string{
		"hi.asm":      "* = $A100\nLDA #$42\nRTS\n",
		"img":         string([]byte{0x00, 0xb0, 0xa9, 0x07, 0x60}),
		"bad.asm":     "* = $F000\nRTS\n",
		"bin/x.asm":   "* = $A000\nRTS\n",
		"games/g.asm": "* = $A200\nRTS\n",
	})
	if got := s.enter("mon hi.asm"); !strings.HasSuffix(got, "mon hi.asm\n$A100\n* ") {
		t.Fatalf("mon hi.asm %q", got)
	}
	if s.m.CPU.Memory[0xa100] != 0xa9 || s.m.CPU.Memory[0xa101] != 0x42 || s.m.CPU.Memory[0xa102] != 0x60 {
		t.Fatal("not loaded")
	}
	s.enter("X")
	if got := s.enter("mon img"); !strings.HasSuffix(got, "$B000\n* ") || s.m.CPU.Memory[0xb000] != 0xa9 {
		t.Fatalf("mon img %q", got)
	}
	s.enter("X")
	s.want("cd games", "cd games\n/games$ ")
	if got := s.enter("mon ../games/g.asm"); !strings.HasSuffix(got, "$A200\n* ") {
		t.Fatalf("relative %q", got)
	}
	s.enter("X")
	s.want("mon nope.asm", "mon nope.asm\nmon: nope.asm: No such file or directory\n/games$ ")
	s.want("mon x.asm", "mon x.asm\nmon: x.asm: No such file or directory\n/games$ ")
	s.want("mon ../bad.asm", "mon ../bad.asm\nmon: ../bad.asm: writes firmware at $F000\n/games$ ")
	s.want("mon ..", "mon ..\nmon: ..: Is a directory\n/games$ ")
}

func TestShellMonAndExit(t *testing.T) {
	s := newOS(t, nil)
	if got := s.enter("mon"); !strings.HasSuffix(got, "* ") {
		t.Fatalf("mon %q", got)
	}
	if got := s.enter("X"); !strings.HasSuffix(got, "/$ ") {
		t.Fatalf("X from mon %q", got)
	}
	s.enter("mon")
	if got := s.enter("Q"); !strings.HasSuffix(got, "/$ ") {
		t.Fatalf("Q from mon %q", got)
	}
	s.want("mkdir d", "mkdir d\n/$ ")
	s2 := newOS(t, nil)
	s2.enter("exit")
	before := s2.out.Len()
	s2.h.Type("ls")
	if s2.out.Len() != before {
		t.Fatalf("session still running: %q", s2.out.String()[before:])
	}
}

func TestShellWithoutRoot(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	h := monitor.Attach(m.CPU, &out, monitor.WithStart(monitor.Shell))
	h.Keys("")
	if got := out.String(); got != "no /bin/sh\n* " {
		t.Fatalf("out %q", got)
	}
}

func TestBrokenShellDropsToTheMonitor(t *testing.T) {
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	dir := t.TempDir()
	if err := os.MkdirAll(filepath.Join(dir, "bin"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(dir, "bin", "sh.asm"), []byte("  BOGUS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	fsys, err := osfs.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	var out bytes.Buffer
	h := monitor.Attach(m.CPU, &out, monitor.WithFS(fsys), monitor.WithStart(monitor.Shell))
	h.Keys("")
	if got := out.String(); !strings.HasPrefix(got, "no /bin/sh: ") || !strings.HasSuffix(got, "\n* ") {
		t.Fatalf("out %q", got)
	}
}

type fakeScreen struct {
	calls []string
}

func (f *fakeScreen) Enter()         { f.calls = append(f.calls, "enter") }
func (f *fakeScreen) Paint(*cpu.CPU) { f.calls = append(f.calls, "paint") }
func (f *fakeScreen) Leave()         { f.calls = append(f.calls, "leave") }

// row returns text row r of the 80-column text page, blanks trimmed.
func (s *osSession) row(r int) string {
	text := s.m.Text()
	line := make([]byte, 80)
	for i := range line {
		line[i] = text[0x0400+r*80+i]
		if line[i] == 0 {
			line[i] = ' '
		}
	}
	return strings.TrimRight(string(line), " ")
}

func TestShellClearBlanksTheScreen(t *testing.T) {
	s := newOS(t, map[string]string{"alpha": "x", "beta": "y"})
	s.enter("ls")
	if s.row(1) == "" {
		t.Fatal("ls printed nothing")
	}
	s.enter("clear")
	if got := s.row(0); got != "/$" {
		t.Fatalf("row 0 %q", got)
	}
	for r := 1; r < 24; r++ {
		if got := s.row(r); got != "" {
			t.Fatalf("row %d %q", r, got)
		}
	}
	s.want("cd /", "cd /\n/$ ")
}

func TestShellClearRedirectedLeavesTheScreen(t *testing.T) {
	s := newOS(t, map[string]string{"alpha": "x"})
	s.enter("ls")
	before := s.row(1)
	if before == "" {
		t.Fatal("ls printed nothing")
	}
	s.enter("clear > out.txt")
	if got := s.file("out.txt"); got != "" {
		t.Fatalf("out.txt %q", got)
	}
	if got := s.row(1); got != before {
		t.Fatalf("row 1 %q, was %q", got, before)
	}
}

func TestShellClearInAPipeWritesNothing(t *testing.T) {
	s := newOS(t, map[string]string{"alpha": "x"})
	s.enter("ls")
	before := s.row(1)
	s.enter("clear | cat > out.txt")
	if got := s.file("out.txt"); got != "" {
		t.Fatalf("out.txt %q", got)
	}
	if got := s.row(1); got != before {
		t.Fatalf("row 1 %q, was %q", got, before)
	}
}

const (
	colorPlane  = 0x0B80 // row 0, column 0 of the color plane
	paletteBase = 0x1300
)

func setSlot(s *osSession, slot int, rgba ...byte) {
	copy(s.m.Text()[paletteBase+slot*4:], rgba)
}

func slot(s *osSession, slot int) []byte {
	return append([]byte(nil), s.m.Text()[paletteBase+slot*4:paletteBase+slot*4+4]...)
}

func TestShellClearResetsColorsToWhiteOnBlack(t *testing.T) {
	s := newOS(t, nil)
	setSlot(s, 0, 9, 9, 9, 255)
	setSlot(s, 15, 1, 2, 3, 255)
	setSlot(s, 7, 4, 5, 6, 255)
	setSlot(s, 16, 1, 1, 1, 0)
	setSlot(s, 200, 9, 8, 7, 128)
	setSlot(s, 255, 0, 0, 0, 255)
	if got := s.m.Text()[colorPlane]; got != 0x70 {
		t.Fatalf("boot color $%02X", got)
	}
	s.enter("clear")
	if got := slot(s, 0); !bytes.Equal(got, []byte{0, 0, 0, 255}) {
		t.Fatalf("slot 0 % X", got)
	}
	if got := slot(s, 15); !bytes.Equal(got, []byte{255, 255, 255, 255}) {
		t.Fatalf("slot 15 % X", got)
	}
	if got := slot(s, 7); !bytes.Equal(got, []byte{170, 170, 170, 255}) {
		t.Fatalf("slot 7 % X, want the default gray", got)
	}
	for _, i := range []int{16, 200, 255} {
		if got := slot(s, i); !bytes.Equal(got, []byte{byte(i), byte(i), byte(i), 255}) {
			t.Fatalf("hires slot %d % X", i, got)
		}
	}
	if got := s.m.Text()[colorPlane]; got != 0xF0 {
		t.Fatalf("prompt color $%02X, want $F0", got)
	}
	s.enter("cd")
	s.enter("")
	if got := s.m.Text()[colorPlane+80]; got == 0xF0 {
		t.Fatalf("later prompts stay white: $%02X", got)
	}
}

func TestShellClearRedirectedKeepsPalette(t *testing.T) {
	s := newOS(t, nil)
	setSlot(s, 0, 9, 9, 9, 255)
	setSlot(s, 200, 9, 8, 7, 128)
	s.enter("clear > out.txt")
	if got := slot(s, 0); !bytes.Equal(got, []byte{9, 9, 9, 255}) {
		t.Fatalf("slot 0 % X", got)
	}
	if got := slot(s, 200); !bytes.Equal(got, []byte{9, 8, 7, 128}) {
		t.Fatalf("slot 200 % X", got)
	}
}
