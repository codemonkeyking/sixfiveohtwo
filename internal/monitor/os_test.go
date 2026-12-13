package monitor_test

import (
	"bytes"
	"os"
	"path/filepath"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
)

type osSession struct {
	t   *testing.T
	m   *computer.Computer
	h   *monitor.Host
	out *bytes.Buffer
	dir string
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
		if err := os.WriteFile(p, []byte(body), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	fsys, err := osfs.Open(dir)
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	opts = append([]monitor.Option{monitor.WithFS(fsys), monitor.WithStart(monitor.Shell)}, opts...)
	h := monitor.Attach(m.CPU, &out, opts...)
	h.Keys("")
	return &osSession{t: t, m: m, h: h, out: &out, dir: dir}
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
	if s.m.CPU.Memory[0x0400] != '/' || s.m.CPU.Memory[0x0401] != '$' {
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
	s.want("ls", "ls\na.txt\nsrc/\n/$ ")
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
	s.want("ls bin", "ls bin\nvi\n/$ ")
	s.want("ls -l a.txt", "ls -l a.txt\n-        5 a.txt\n/$ ")
	s.want("ls nope", "ls nope\nls: nope: No such file or directory\n/$ ")
	s.want("ls -x", "ls -x\na.txt\nbin/\n/$ ")
}

func TestShellLsLargeSize(t *testing.T) {
	s := newOS(t, map[string]string{"big": strings.Repeat("a", 1234567)})
	s.want("ls -l", "ls -l\n-  1234567 big\n/$ ")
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
	s.want("cat >", "cat >\ncat: missing operand\n/$ ")
	s.want("cat a > bin", "cat a > bin\ncat: bin: Is a directory\n/$ ")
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
	inc := repoInclude(t)
	s := newOS(t, map[string]string{
		"bin/hello.asm": ".include \"" + inc + "\"\n* = $A000\n  LDA #$48\n  JSR KCOUT\n  LDA #$49\n  JSR KCOUT\n  LDA #$0D\n  JMP KCOUT\n",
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

func TestShellExamplesRoot(t *testing.T) {
	fsys, err := osfs.Open("../../examples")
	if err != nil {
		t.Fatal(err)
	}
	t.Cleanup(func() { _ = fsys.Close() })
	m, err := computer.New()
	if err != nil {
		t.Fatal(err)
	}
	var out bytes.Buffer
	var titles []string
	h := monitor.Attach(m.CPU, &out, monitor.WithFS(fsys), monitor.WithStart(monitor.Shell),
		monitor.WithTitle(func(name string) { titles = append(titles, name) }))
	h.Keys("")
	h.Type("echo one  two")
	if !strings.HasSuffix(out.String(), "echo one  two\none  two\n/$ ") {
		t.Fatalf("echo %q", out.String())
	}
	h.Type("vi hello.asm")
	if !h.FullScreen() || !strings.HasPrefix(rowText(m.CPU, 23), "hello.asm") {
		t.Fatalf("vi %q", rowText(m.CPU, 23))
	}
	h.Keys(":q\r")
	if h.FullScreen() || strings.Join(titles, ",") != "echo,vi" {
		t.Fatalf("full %v titles %v", h.FullScreen(), titles)
	}
}

func rowText(c *cpu.CPU, r int) string {
	base := 0x0400 + r*80
	return strings.TrimRight(string(c.Memory[base:base+80]), " ")
}

func TestShellScreenSyscall(t *testing.T) {
	s := newOS(t, map[string]string{
		"bin/full": string([]byte{0x00, 0xa0, 0xa9, 0x01, 0x20, 0x1b, 0xda, 0x4c, 0x0c, 0xfd}),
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

func TestShellMonAndExit(t *testing.T) {
	s := newOS(t, nil)
	if got := s.enter("mon"); !strings.HasSuffix(got, "* ") {
		t.Fatalf("mon %q", got)
	}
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
	h.Type("ls")
	if !strings.Contains(out.String(), "ls: .: I/O error") {
		t.Fatalf("out %q", out.String())
	}
}

type fakeScreen struct {
	calls []string
}

func (f *fakeScreen) Enter()         { f.calls = append(f.calls, "enter") }
func (f *fakeScreen) Paint(*cpu.CPU) { f.calls = append(f.calls, "paint") }
func (f *fakeScreen) Leave()         { f.calls = append(f.calls, "leave") }
