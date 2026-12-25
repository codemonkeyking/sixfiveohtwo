// Command sessiontrace is the Go side of `make parity` for files, sessions and
// C programs (ADR 0138). crates/monitor/examples/sessiontrace.rs does the same
// in Rust; see cputrace for the rules.
//
//	sessiontrace [-block name] [-cc toolchain] examples
//	sessiontrace -cache dir -cc toolchain source.c
//
// The second form compiles with a cache and prints the image, for a check that
// both versions can use the same cache.
package main

import (
	"bytes"
	"flag"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"sort"
	"strings"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cc"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/parity/trace"
)

const (
	fileBlocks    = 40
	fileSteps     = 400
	loadBlocks    = 10
	loadCases     = 60
	shellBlocks   = 24
	shellLines    = 40
	monitorBlocks = 8
	monitorLines  = 80
	// old is the time of the files a root starts with.
	old = 1_700_000_000
)

func check(err error) {
	if err != nil {
		panic(err)
	}
}

func sum(b []byte) string { return fmt.Sprintf("%d:%016X", len(b), trace.Digest(trace.Basis, b)) }

func pick(r *trace.Random, from []string) string { return from[r.Below(uint64(len(from)))] }

func some(r *trace.Random, n uint64) []byte {
	b := make([]byte, n)
	for i := range b {
		// Some bytes that mean something in a redirect.
		switch v := r.Next(); v % 16 {
		case 0:
			b[i] = '\r'
		case 1:
			b[i] = '\n'
		default:
			b[i] = byte(v >> 32)
		}
	}
	return b
}

// place is a directory with a root and what is around it.
type place struct{ dir string }

func newPlace() place {
	dir, err := os.MkdirTemp("", "go65-parity-")
	check(err)
	for _, d := range []string{"root", "outside", "include", "tmp"} {
		check(os.Mkdir(filepath.Join(dir, d), 0o755))
	}
	return place{dir}
}

func (p place) remove() { _ = os.RemoveAll(p.dir) }

func (p place) write(name string, body []byte) {
	path := filepath.Join(p.dir, name)
	check(os.MkdirAll(filepath.Dir(path), 0o755))
	check(os.WriteFile(path, body, 0o644))
	check(os.Chtimes(path, time.Unix(old, 0), time.Unix(old, 0)))
}

func (p place) link(to, name string) { check(os.Symlink(to, filepath.Join(p.dir, name))) }

// hide takes the place's own path out of a text.
func (p place) hide(s string) string { return strings.ReplaceAll(s, p.dir, "PLACE") }

func (p place) mount() *osfs.FS {
	f, err := osfs.Open(filepath.Join(p.dir, "root"))
	check(err)
	f.IncludeDir = filepath.Join(p.dir, "include")
	f.TempDir = filepath.Join(p.dir, "tmp")
	f.Now = func() time.Time { return time.Date(2026, 12, 24, 18, 5, 9, 0, time.UTC) }
	return f
}

// tree digests the names, kinds and contents of all that is below the place.
func (p place) tree() uint64 {
	h, pipes := uint64(trace.Basis), uint64(0)
	var walk func(dir string)
	walk = func(dir string) {
		entries, err := os.ReadDir(dir)
		check(err)
		sort.Slice(entries, func(i, j int) bool { return entries[i].Name() < entries[j].Name() })
		for _, e := range entries {
			path := filepath.Join(dir, e.Name())
			name, _ := filepath.Rel(p.dir, path)
			if strings.HasPrefix(name, "tmp/") {
				// The names of pipes are random, and so is their order.
				body, err := os.ReadFile(path)
				check(err)
				pipes += trace.Digest(trace.Basis, body)
				continue
			}
			switch {
			case e.Type()&os.ModeSymlink != 0:
				to, err := os.Readlink(path)
				check(err)
				h = trace.Digest(h, []byte("l "+name+" "+p.hide(to)+"\n"))
			case e.IsDir():
				h = trace.Digest(h, []byte("d "+name+"\n"))
				walk(path)
			default:
				body, err := os.ReadFile(path)
				if err != nil {
					body = []byte("closed")
				}
				h = trace.Digest(trace.Digest(h, []byte("f "+name+"\n")), body)
			}
		}
	}
	walk(p.dir)
	return h + pipes
}

func (p place) files(r *trace.Random) {
	p.write("root/a", []byte("first\nsecond\r\nthird"))
	p.write("root/big", some(r, 9000))
	p.write("root/d/x", some(r, 300))
	p.write("root/d/e/y", nil)
	p.write("root/dev/null", []byte("shadowed"))
	p.write("root/closed", []byte("closed"))
	p.write("outside/secret", []byte("secret"))
	p.write("include/sys.asm", []byte("SYS = 1\n"))
	p.write("include/a.asm", []byte("A = 1\n"))
	p.link("a", "root/in")
	p.link("d", "root/dirlink")
	p.link("../d/x", "root/d/e/up")
	p.link("../outside/secret", "root/out")
	p.link("/usr/share", "root/outdir") // not the place's own, whose length differs
	p.link("/etc/hosts", "root/absolute")
	p.link("../root/a", "root/back")
	p.link("later", "root/broken")
	p.link("loop", "root/loop")
	check(os.Chmod(filepath.Join(p.dir, "root/closed"), 0))
}

var paths = []string{
	"a", "/a", "./a", "big", "d", "d/", "d/x", "d/e", "d/e/y", "d/e/up", "d/../a", "..", "/", ".", "../../a",
	"in", "dirlink", "dirlink/x", "dirlink/new", "out", "outdir", "outdir/secret", "outdir/new", "absolute", "back",
	"broken", "later", "loop", "closed", "a/b", "d/x/y", "new", "new2", "d/new", "n/m", "none/new", "x y",
	"/dev", "/dev/", "/dev/null", "/dev/zero", "/dev/stdin", "/dev/stdout", "/dev/stderr", "/dev/tty", "/dev/rtc",
	"/dev/random", "/dev/image", "/dev/none", "/dev/null/x", "dev/null", "../dev/tty",
	"/include/sys.asm", "/include/a.asm", "/include", "/include/", "/include/none", "../include/sys.asm", "",
}

func errno(e osfs.Errno) string {
	if e == osfs.OK {
		return "ok"
	}
	return fmt.Sprintf("errno %d", e)
}

func entry(e osfs.Entry) string {
	return fmt.Sprintf("%s dir=%t size=%d", e.Name, e.Dir, e.Size)
}

// step does one random operation and tells what came of it.
func step(r *trace.Random, f *osfs.FS, screen *[]byte) string {
	h := int(r.Below(5))
	path := pick(r, paths)
	switch kind := r.Below(100); {
	case kind < 22:
		mode := int(r.Below(8)) / 2 // 3 is no mode
		if r.Below(3) != 0 {
			mode = osfs.ModeRead
		}
		h, e, err := f.OpenFile(path, mode)
		if err != osfs.OK {
			return fmt.Sprintf("open %s %d: %s", path, mode, errno(err))
		}
		return fmt.Sprintf("open %s %d: %d %s", path, mode, h, entry(e))
	case kind < 38:
		buf := make([]byte, r.Below(300))
		n, err := f.Read(h, buf)
		if err != osfs.OK {
			return fmt.Sprintf("read %d %d: %s", h, len(buf), errno(err))
		}
		return fmt.Sprintf("read %d %d: %s", h, len(buf), sum(buf[:n]))
	case kind < 48:
		data := some(r, r.Below(200))
		err := f.Write(h, data)
		shown := sum(*screen)
		*screen = nil
		return fmt.Sprintf("write %d %d: %s, screen %s", h, len(data), errno(err), shown)
	case kind < 52:
		at := r.Below(400)
		return fmt.Sprintf("seek %d %d: %s", h, at, errno(f.Seek(h, int64(at))))
	case kind < 58:
		return fmt.Sprintf("close %d: %s", h, errno(f.CloseHandle(h)))
	case kind < 62:
		e, ok, err := f.ReadDir(h)
		if err != osfs.OK {
			return fmt.Sprintf("readdir %d: %s", h, errno(err))
		}
		if !ok {
			return fmt.Sprintf("readdir %d: end", h)
		}
		return fmt.Sprintf("readdir %d: %s", h, entry(e))
	case kind < 65:
		err := f.Chdir(path)
		return fmt.Sprintf("chdir %s: %s, in %s", path, errno(err), f.Cwd())
	case kind < 68:
		return fmt.Sprintf("mkdir %s: %s", path, errno(f.Mkdir(path)))
	case kind < 71:
		return fmt.Sprintf("remove %s: %s", path, errno(f.Remove(path)))
	case kind < 76:
		to := pick(r, paths)
		return fmt.Sprintf("rename %s %s: %s", path, to, errno(f.Rename(path, to)))
	case kind < 80:
		e, err := f.Stat(path)
		if err != osfs.OK {
			return fmt.Sprintf("stat %s: %s", path, errno(err))
		}
		return fmt.Sprintf("stat %s: dir=%t size=%d old=%t", path, e.Dir, e.Size, e.Mtime == old)
	case kind < 82:
		file, left, err := f.Take(h)
		if err != osfs.OK {
			return fmt.Sprintf("take %d: %s", h, errno(err))
		}
		body, rerr := io.ReadAll(file)
		check(rerr)
		check(file.Close())
		return fmt.Sprintf("take %d: %d left, %s", h, left, sum(body))
	case kind < 84:
		return fmt.Sprintf("< %s: %s", path, errno(f.RedirectIn(path)))
	case kind < 86:
		return fmt.Sprintf("> %s: %s", path, errno(f.RedirectOut(path)))
	case kind < 88:
		return "pipe out: " + errno(f.PipeOut())
	case kind < 90:
		return "pipe in: " + errno(f.PipeIn())
	case kind < 93:
		data := some(r, r.Below(6000))
		for _, b := range data {
			f.Put(b)
		}
		return fmt.Sprintf("put %d", len(data))
	case kind < 96:
		got := make([]byte, r.Below(300))
		for i := range got {
			got[i] = f.Get()
		}
		return "get " + sum(got)
	case kind < 98:
		f.StageDone()
		return "stage done"
	case kind < 99:
		f.CloseAll()
		return "close all"
	default:
		return "resolve " + f.Resolve(path)
	}
}

func files(r *trace.Random, line func(string)) {
	p := newPlace()
	defer p.remove()
	p.files(r)
	f := p.mount()
	defer func() { _ = f.Close() }()
	keys := trace.Random{State: r.Next()}
	var screen []byte
	f.Screen = func(b byte) { screen = append(screen, b) }
	f.Random = func() byte { return byte(keys.Next()) }
	f.Key = func(wait bool) (byte, bool) {
		v := keys.Next()
		return byte(v >> 32), v%4 != 0 || wait && v%8 != 0
	}
	for range fileSteps {
		what := p.hide(step(r, f, &screen))
		out, in := f.Redirects()
		line(fmt.Sprintf("%s out=%t in=%t", what, out, in))
	}
	line(fmt.Sprintf("tree %016X", p.tree()))
	f.CloseAll()
	line(fmt.Sprintf("closed, tree %016X", p.tree()))
}

// program is a source with random origins and overlays, or a binary.
func program(r *trace.Random) (string, []byte) {
	origins := []int{0x0a00, 0x0a00, 0x0a00, 0x09f0, 0x0800, 0x0200, 0x00a0, 0xbaf0, 0xbb00, 0xc7ff, 0xc800, 0xcff0, 0xd000, 0xf000, 0xfff0}
	origin := func() int { return origins[r.Below(uint64(len(origins)))] }
	switch r.Below(8) {
	case 0:
		return "p", some(r, r.Below(40))
	case 1:
		return "p.c", []byte("int main(void);\n")
	case 2:
		return "p.asm", []byte(pick(r, []string{
			"", "  BOGUS\n", ".include \"/lib.asm\"\n  LDA #LIB\n", ".include \"../include/sys.asm\"\n  LDA #SYS\n",
			".include \"../outside/secret\"\n", ".include \"none.asm\"\n", ".include \"link.asm\"\n", "* = $0A00\n.overlay 0\n  RTS\n",
		}))
	}
	var b strings.Builder
	for range 1 + r.Below(3) {
		fmt.Fprintf(&b, "* = $%04X\n", origin())
		for range r.Below(12) {
			fmt.Fprintf(&b, "  .byte %d\n", r.Below(256))
		}
	}
	for range r.Below(3) {
		fmt.Fprintf(&b, ".overlay %d\n  .byte %d, %d\n", r.Below(9), r.Below(256), r.Below(256))
	}
	return "p.asm", []byte(b.String())
}

func loads(r *trace.Random, line func(string)) {
	p := newPlace()
	defer p.remove()
	p.write("root/lib.asm", []byte("LIB = 7\n"))
	p.write("include/sys.asm", []byte("SYS = 1\n"))
	p.write("outside/secret", []byte("OUT = 1\n"))
	p.link("../outside/secret", "root/link.asm")
	f := p.mount()
	defer func() { _ = f.Close() }()
	f.NativeLoad = true
	tool := []byte("\x00\x0a\x60")
	c := cpu.New()
	for i := range c.Memory {
		c.Memory[i] = byte(r.Next() >> 32)
	}
	for range loadCases {
		check(os.RemoveAll(filepath.Join(p.dir, "root/bin")))
		check(os.Mkdir(filepath.Join(p.dir, "root/bin"), 0o755))
		name, body := program(r)
		dir := pick(r, []string{"", "bin/"})
		p.write("root/"+dir+name, body)
		f.Compile = nil
		switch r.Below(3) {
		case 0:
			f.Compile = func(string) ([]byte, error) { return body, nil }
		case 1:
			f.Compile = func(path string) ([]byte, error) { return nil, fmt.Errorf("no: %s", path) }
		}
		f.NativeBuild = r.Below(2) == 0
		for _, t := range []string{"run", "cc", "asm", "cpp", "mcc"} {
			if r.Below(8) != 0 {
				p.write("root/bin/"+t, tool)
			}
		}
		asked := pick(r, []string{"p", "p.asm", "p.c", "./p", "/p.asm", "/bin/p.asm", "bin/p", "bin/p.c", "p.c", "/bin", "run", "", "p/q"})
		if r.Below(2) == 0 {
			asked = "/" + dir + name
		}
		run, what := f.Exec, "exec"
		if r.Below(3) == 0 {
			run, what = f.Load, "load"
		}
		_, e, msg := run(c, asked)
		line(p.hide(fmt.Sprintf("%s%s %s %s: %d %s", dir, name, what, asked, e, msg)))
		if e == osfs.EIMAGE {
			h, info, e := f.OpenFile(msg, osfs.ModeRead)
			buf := make([]byte, osfs.BlockSize)
			n, _ := f.Read(h, buf)
			line(fmt.Sprintf("image %s %d %s", errno(e), info.Size, sum(buf[:n])))
			f.CloseAll()
		}
		check(os.Remove(filepath.Join(p.dir, "root", dir, name)))
	}
}

// Programs of the session's root, beside those of examples/bin.
var programs = map[string]string{
	// Copies random bytes to /dev/stderr, and says how it went.
	"rnd.asm": devices("/dev/random", "/dev/stderr"),
	"out.asm": devices("/dev/zero", "/dev/stdout"),
	"tty.asm": devices("/dev/tty", "/dev/stdout"),
	"in.asm":  devices("/dev/stdin", "/dev/stdout"),
	"rtc.asm": devices("/dev/rtc", "/dev/tty"),
	// Frames until a key.
	"frames.asm": "* = $0A00\nlp:\n  INC $3000\n  BRK\n  LDA $27\n  BPL lp\n  LDA #0\n  STA $27\n  RTS\n",
	"naps.asm":   "* = $0A00\n  LDA #100\n  STA $0892\n  LDA #7\n  STA $0893\n  LDA #1\n  STA $0890\n  LDX #9\nlp:\n  STA $0896\n  DEX\n  BNE lp\n  RTS\n",
	"spin.asm":   "* = $0A00\n  LDA #$41\n  STA $0900\nlp:\n  JMP lp\n",
	"crash.asm":  "* = $0A00\n  LDX #5\n  .byte $02\n",
	"key.asm":    "* = $0A00\n  JSR $FD0C\n  JMP $FDED\n",
	"full.asm":   "* = $0A00\n  LDA #1\n  JSR $D91B\n  JSR $FD0C\n  JSR $FDED\n  LDA #0\n  JMP $D91B\n",
	"req.asm":    "* = $0A00\n  LDX #0\nlp:\n  LDA list,X\n  BEQ done\n  STA $93\n  STX $3000\n  JSR $F7F0\n  LDX $3000\n  LDA $A6\n  STA $3100,X\n  INX\n  BNE lp\ndone:\n  RTS\nlist:\n  .byte 13, 17, 20, 25, 26, 29, 30, 31, 99, 0\n",
	"big.asm":    "* = $0A00\n  RTS\n.overlay 0\n  .byte 1,2,3\n.overlay 7\n  .byte 4\n",
	"bad.asm":    "* = $F000\n  RTS\n",
}

// devices is a program that reads 16 bytes from one device and writes what it
// got to another.
func devices(from, to string) string {
	open := func(name, mode string) string {
		return "  LDA #<" + name + "\n  STA $08C4\n  LDA #>" + name + "\n  STA $08C5\n  LDA #" + mode + "\n  STA $08C3\n  LDA #1\n  STA $08C0\n  LDA $08C1\n  STA $3020\n"
	}
	return "* = $0A00\n  LDA #$00\n  STA $08C6\n  STA $08C9\n  LDA #$30\n  STA $08C7\n" + open("from", "0") +
		"  LDA #16\n  STA $08C8\n  LDA #2\n  STA $08C0\n  LDA $08C1\n  STA $3021\n" + open("to", "1") +
		"  LDA #3\n  STA $08C0\n  LDA $08C1\n  STA $3022\n  RTS\nfrom:\n  .text \"" + from + "\"\n  .byte 0\nto:\n  .text \"" + to + "\"\n  .byte 0\n"
}

// Lines for the shell. Each % is a word drawn from words.
var lines = []string{
	"ls", "ls %", "ls -l", "ls -la %", "ls -a % %", "cat %", "cat % %", "cat % > %", "cat < %", "cat < % > %", "cat % | cat",
	"cat % | cat > %", "ls | cat | cat > %", "ls -l % | more", "mkdir %", "rm %", "rm % %", "mv % %", "cd %", "cd", "cd ..",
	"clear", "echo %", "echo % > %", "echo *", "echo %* ?", "date", "nope %", "nope | cat", "rm *.none", "ls > % | cat",
	"rnd", "out", "out > %", "tty", "tty > %", "in < %", "cat % | in", "in", "rtc", "frames", "naps", "spin", "crash", "key",
	"full", "req", "big", "bad", "frames > %", "crash | cat", "/bin/echo.asm %", "./%", "/%", "mon", "mon %", "mon /bin/key.asm",
	"vi %", "more %", "ls /dev", "cat /dev/rtc", "cat /dev/null", "cat < /dev/null", "ls > /dev/null", "ls > /dev/stderr",
	"cat > %", "sleep 1", "", "   ", "ls |", "| ls", "ls >",
}

var words = []string{"a", "b", "c.txt", "d", "d/x", "d/new", "long.txt", "hi.asm", "img", "none", "../a", "/a", "/bin", ".", "out", ".hid", "e f"}

// Keys that end whatever waits for them.
var keys = []string{"q", "x", " ", "\r", "\x03", "\x04", "hello\r\x04", ":q!\r", "ihi\x1b:wq\r", "R\r", "X\r", "Q\r", "\x1b[A", "\x1b[6~", "ls\r", "\x7f", "300.310\r"}

type hooks struct {
	log   *[]string
	limit int
	asked int
}

func (h *hooks) note(format string, args ...any) {
	*h.log = append(*h.log, fmt.Sprintf(format, args...))
}
func (h *hooks) Start(c uint64) { h.note("start@%d", c); h.asked = 0 }
func (h *hooks) Sync(c uint64)  { h.note("sync@%d", c) }
func (h *hooks) Done()          { h.note("done") }
func (h *hooks) Break() bool    { h.asked++; return h.asked == h.limit }

type screen struct{ log *[]string }

func (s screen) Enter()         { *s.log = append(*s.log, "enter") }
func (s screen) Paint(*cpu.CPU) { *s.log = append(*s.log, "paint") }
func (s screen) Leave()         { *s.log = append(*s.log, "leave") }

// session is a host with a log of all that it tells.
type session struct {
	m   *computer.Computer
	h   *monitor.Host
	out bytes.Buffer
	log []string
}

func newSession(r *trace.Random, opts ...monitor.Option) *session {
	m, err := computer.New()
	check(err)
	m.SetNow(func() time.Time { return time.Date(2026, 12, 24, 18, 5, 9, 0, time.UTC) })
	s := &session{m: m}
	poll := trace.Random{State: r.Next()}
	note := func(format string, args ...any) { s.log = append(s.log, fmt.Sprintf(format, args...)) }
	opts = append([]monitor.Option{
		monitor.WithPort(m), monitor.WithBanks(m.Bank),
		monitor.WithTimerReset(func() { m.ResetTimer(); m.ResetSound() }),
		monitor.WithRunHooks(&hooks{log: &s.log, limit: 9}),
		monitor.WithTitle(func(name string) { note("title %s", name) }),
		monitor.WithSoundAdvance(func(c uint64) { note("sound@%d", c) }),
		monitor.WithFrame(func(c uint64) { note("frame@%d", c) }),
		monitor.WithTryKey(func() (byte, bool, bool) {
			v := poll.Next()
			return byte(v >> 32), v%8 == 0, v%64 == 1
		}),
	}, opts...)
	s.h = monitor.Attach(m.CPU, &s.out, opts...)
	s.h.Screen = screen{&s.log}
	return s
}

func b2i(b bool) int {
	if b {
		return 1
	}
	return 0
}

// tell gives what a line did, and the state it left.
func (s *session) tell(what string) string {
	c := s.m.CPU
	d := trace.Digest(trace.Basis, c.Memory[:])
	for i := range s.m.Banks {
		d = trace.Digest(d, s.m.Banks[i][:])
	}
	out := s.out.String()
	shown := trace.Digest(trace.Basis, []byte(strings.Join(s.log, " ")))
	text := fmt.Sprintf("%s: %016X %d %s A=%02X X=%02X Y=%02X S=%02X PC=%04X %d%d%d%d%d%d @%d full=%t user A=%02X X=%02X Y=%02X PC=%04X @%d memory %016X log %d %016X",
		printable(what), trace.Digest(trace.Basis, []byte(out)), len(out), strings.Join(strings.Fields(printable(out[max(0, len(out)-60):])), " "), c.A, c.X, c.Y, c.S, c.PC,
		b2i(c.N), b2i(c.V), b2i(c.D), b2i(c.I), b2i(c.Z), b2i(c.C), c.Cycles, s.h.FullScreen(),
		s.h.A(), s.h.X(), s.h.Y(), s.h.PC(), s.h.Cycles(), d, len(s.log), shown)
	s.out.Reset()
	s.log = nil
	return text
}

// printable puts spaces for what would not show.
func printable(s string) string {
	b := []byte(s)
	for i, c := range b {
		if c < ' ' || c > '~' {
			b[i] = ' '
		}
	}
	return string(b)
}

func shell(examples string, r *trace.Random, line func(string)) {
	p := newPlace()
	defer p.remove()
	copyFile := func(from, to string) {
		body, err := os.ReadFile(from)
		check(err)
		p.write(to, body)
	}
	for _, name := range []string{"sh.asm", "echo.asm", "date.asm", "vi.asm", "sleep.asm"} {
		copyFile(filepath.Join(examples, "bin", name), "root/bin/"+name)
	}
	for _, name := range []string{"kernal.asm", "os.asm"} {
		copyFile(filepath.Join(examples, "..", "include", name), "include/"+name)
	}
	for name, body := range programs {
		p.write("root/bin/"+name, []byte(body))
	}
	p.write("root/a", []byte("one\ntwo\n"))
	p.write("root/b", nil)
	p.write("root/c.txt", some(r, 700))
	p.write("root/d/x", []byte("x"))
	p.write("root/.hid", []byte("hidden"))
	p.write("root/long.txt", []byte(strings.Repeat("a line of a long file\n", 60)))
	p.write("root/hi.asm", []byte("* = $0A00\n  LDA #$48\n  JSR $FDED\n  LDA #$0D\n  JMP $FDED\n"))
	p.write("root/img", []byte("\x00\x0a\xa9\x2a\x60"))
	f := p.mount()
	defer func() { _ = f.Close() }()
	f.NativeBuild = r.Below(4) == 0
	s := newSession(r, monitor.WithFS(f), monitor.WithStart(monitor.Shell), monitor.WithTyped(pick(r, []string{"", "ls\r"})))
	s.h.Keys("")
	line(p.hide(s.tell("boot")))
	for i := range shellLines {
		what := pick(r, lines)
		for strings.Contains(what, "%") {
			what = strings.Replace(what, "%", pick(r, words), 1)
		}
		s.h.Type(what)
		line(p.hide(s.tell(what)))
		for range r.Below(4) {
			k := pick(r, keys)
			s.h.Keys(k)
			line(p.hide(s.tell(k)))
		}
		if i%10 == 9 {
			line(fmt.Sprintf("tree %016X", p.tree()))
		}
	}
	f.CloseAll()
	line(fmt.Sprintf("tree %016X", p.tree()))
}

var commands = []string{
	"R", "%", "%.&", "%: %%", "%: LDA #%%", "%: JMP %", "%: STA %", "RTS", "NOP", "D %", "D %.&", "G A00", "A00G", "G %",
	"A00: A2 05 CA D0 FD 60", "A00: EA 4C 01 0A", "A00: 00", "A00: 02", "A00: A9 01 48 60", "A00: 20 E4 FF 60", "",
	"1/%", "2/%: 01 02", "3/%.&", "0/%", "CLS", "zz", "T", "%:%", "A = $%", "PRINT", "?", "A00: 20 ED FD 60",
}

func resident(r *trace.Random, line func(string)) {
	s := newSession(r)
	s.h.Keys("")
	line(s.tell("start"))
	for range monitorLines {
		what := pick(r, commands)
		n := r.Below(0x10000)
		for strings.Contains(what, "%") {
			if n = r.Below(0x1000); r.Below(4) == 0 {
				n = r.Below(0x10000)
			}
			what = strings.Replace(what, "%", fmt.Sprintf("%X", n), 1)
		}
		// The end of a range.
		what = strings.Replace(what, "&", fmt.Sprintf("%X", (n+r.Below(0x60))&0xffff), 1)
		s.h.Type(what)
		line(s.tell(what))
	}
}

// piped runs whole sessions on input that ends.
func piped(_ *trace.Random, line func(string)) {
	p := newPlace()
	defer p.remove()
	out := func(in string, limit uint64, opts ...monitor.Option) {
		m, err := computer.New()
		check(err)
		var out bytes.Buffer
		opts = append([]monitor.Option{monitor.WithPort(m), monitor.WithBanks(m.Bank), monitor.WithCycleLimit(limit)}, opts...)
		monitor.Start(m.CPU, strings.NewReader(in), &out, opts...)
		line(fmt.Sprintf("%s %d: %s %s @%d", printable(in), limit, sum(out.Bytes()), printable(out.String()), m.CPU.Cycles))
	}
	out("", 0)
	out("300.30F\nR\nX\n", 0)
	out("A00: 4C 00 0A\nG A00\nR\n", 0)
	out("A00: 4C 00 0A\n\nG A00\nR\n0.F\n", 5_000_000)
	out("\x1b[A12\x7f\n", 0)
	out("D 0.FFFF\n", 20_000_000)
	out("q", 0, monitor.WithStart(monitor.Shell))
}

var sources = map[string]string{
	"ok.c":      "int main(void) { return 0; }\n",
	"stdio.c":   "#include <stdio.h>\n#include \"sub/v.h\"\nint main(void) { printf(\"%d\\n\", V); return 0; }\n",
	"syntax.c":  "int main( {\n",
	"undef.c":   "int f(void);\nint main(void) { return f(); }\n",
	"big.c":     "static char big[0xC000];\nint main(void) { return big[0]; }\n",
	"none.c":    "#include \"none.h\"\nint main(void) { return 0; }\n",
	"dots.c":    "#include \"../outside/out.h\"\nint main(void) { return 0; }\n",
	"link.c":    "#include \"link.h\"\nint main(void) { return 0; }\n",
	"warning.c": "int main(void) { int x; return 0; }\n",
	"error.c":   "#error \"stop here\"\n",
}

func compiles(toolchain, examples string, line func(string)) {
	p := newPlace()
	defer p.remove()
	p.write("root/sub/v.h", []byte("#define V 7\n"))
	p.write("outside/out.h", []byte("secret here;\n"))
	p.link("../outside/out.h", "root/link.h")
	var names []string
	for name, body := range sources {
		p.write("root/"+name, []byte(body))
		names = append(names, name)
	}
	sort.Strings(names)
	compile := func(name string, tc cc.Toolchain, src string) {
		image, err := tc.Compile(src)
		if err != nil {
			line(p.hide(fmt.Sprintf("%s: %v", name, err)))
			return
		}
		line(fmt.Sprintf("%s: %s", name, sum(image)))
	}
	for _, name := range append(names, "missing.c") {
		src := filepath.Join(p.dir, "root", name)
		compile(name, cc.Toolchain{Dir: toolchain}, src)
		compile(name+" confined", cc.Toolchain{Dir: toolchain, Root: filepath.Join(p.dir, "root")}, src)
	}
	compile("outside", cc.Toolchain{Dir: toolchain, Root: filepath.Join(p.dir, "outside")}, filepath.Join(p.dir, "root/ok.c"))
	compile("nowhere", cc.Toolchain{Dir: filepath.Join(p.dir, "none")}, "x.c")
	for _, name := range []string{"hello.c", "bin/snake.c", "bin/date.c", "bin/cecho.c"} {
		compile(name, cc.Toolchain{Dir: toolchain, Root: examples}, filepath.Join(examples, name))
	}
}

func main() {
	block := flag.String("block", "", "print the cases of one block")
	toolchain := flag.String("cc", "", "the cc65 toolchain, for the C blocks")
	cache := flag.String("cache", "", "compile the source with this cache and print the image")
	flag.Parse()
	if flag.NArg() != 1 {
		fmt.Fprintln(os.Stderr, "usage: sessiontrace [-block name] [-cc toolchain] examples")
		os.Exit(2)
	}
	if *cache != "" {
		image, err := cc.Toolchain{Dir: *toolchain}.CompileCached(flag.Arg(0), *cache)
		check(err)
		_, err = os.Stdout.Write(image)
		check(err)
		return
	}
	examples, err := filepath.Abs(flag.Arg(0))
	check(err)
	trace.Run(*block, func(t *trace.Trace) {
		for i := range fileBlocks {
			t.Block(fmt.Sprintf("files %d", i), files)
		}
		for i := range loadBlocks {
			t.Block(fmt.Sprintf("loads %d", i), loads)
		}
		for i := range shellBlocks {
			t.Block(fmt.Sprintf("shell %d", i), func(r *trace.Random, line func(string)) { shell(examples, r, line) })
		}
		for i := range monitorBlocks {
			t.Block(fmt.Sprintf("monitor %d", i), resident)
		}
		t.Block("piped", piped)
		if *toolchain != "" {
			dir, err := filepath.Abs(*toolchain)
			check(err)
			t.Block("compiles", func(_ *trace.Random, line func(string)) { compiles(dir, examples, line) })
		}
	})
}
