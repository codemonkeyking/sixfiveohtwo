package main

import (
	"bytes"
	"io"
	"os"
	"path/filepath"
	"strings"
	"sync"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cc"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
)

var defaultGetArgs = getArgs

func TestMain(m *testing.M) {
	openTextWindow = func() (textWindow, error) {
		return nil, io.EOF
	}
	os.Exit(m.Run())
}

type fakeWindow struct {
	pages [][][]display.Cell
	keys  chan byte
	ready chan struct{}
	done  chan struct{}
}

func (f *fakeWindow) Paint(page [][]display.Cell) {
	f.pages = append(f.pages, page)
}

func (f *fakeWindow) Read() (byte, bool) {
	if f.keys == nil {
		return 0, false
	}
	b, ok := <-f.keys
	return b, ok
}

func (f *fakeWindow) TryRead() (byte, bool, bool) {
	if f.keys == nil {
		return 0, false, false
	}
	select {
	case b, ok := <-f.keys:
		if !ok {
			return 0, false, true
		}
		return b, true, false
	default:
		return 0, false, false
	}
}

func (f *fakeWindow) Run() {
	close(f.ready)
	<-f.done
}

func (f *fakeWindow) Close() {
	select {
	case <-f.done:
	default:
		close(f.done)
	}
}

func (f *fakeWindow) Done() <-chan struct{} {
	return f.done
}

func (f *fakeWindow) Ready() <-chan struct{} {
	return f.ready
}

func TestMainDoesNotParseCommands(t *testing.T) {
	data, err := os.ReadFile("main.go")
	if err != nil {
		t.Fatal(err)
	}
	src := string(data)
	if strings.Contains(src, "examine") || strings.Contains(src, "deposit") {
		t.Fatal("main must not parse monitor commands")
	}
	if !strings.Contains(src, "computer.New") || !strings.Contains(src, "monitor.Start") {
		t.Fatal("main should create computer and start session")
	}
	if !strings.Contains(src, "tty.Raw") {
		t.Fatal("TTY file runs should use raw stdin")
	}
	if strings.Contains(src, "showPage") || strings.Contains(src, "framePause") {
		t.Fatal("launch must not poll the text page or sleep a fixed BRK delay")
	}
}

func TestStartTTYAndEOF(t *testing.T) {
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := start(in, &out, true); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out.String(), "6502 monitor") {
		t.Fatalf("%q", out.String())
	}
}

// lockedBuffer lets the test read output while the session goroutine writes it.
type lockedBuffer struct {
	mu  sync.Mutex
	buf bytes.Buffer
}

func (b *lockedBuffer) Write(p []byte) (int, error) {
	b.mu.Lock()
	defer b.mu.Unlock()
	return b.buf.Write(p)
}

func (b *lockedBuffer) String() string {
	b.mu.Lock()
	defer b.mu.Unlock()
	return b.buf.String()
}

func TestStartWaitsAtPromptUntilEOF(t *testing.T) {
	in, writer := io.Pipe()
	t.Cleanup(func() { _ = writer.Close() })
	out := &lockedBuffer{}
	done := make(chan struct{})
	go func() {
		if err := start(in, out, true); err != nil {
			t.Error(err)
		}
		close(done)
	}()
	// Booting the monitor runs emulated ROM code, so the prompt can take
	// hundreds of milliseconds on a slow CI runner. Poll instead of sleeping.
	deadline := time.After(5 * time.Second)
	for !strings.Contains(out.String(), "*") {
		select {
		case <-done:
			t.Fatal("session returned before stdin EOF")
		case <-deadline:
			t.Fatalf("prompt: %q", out.String())
		case <-time.After(10 * time.Millisecond):
		}
	}
	select {
	case <-done:
		t.Fatal("session returned before stdin EOF")
	case <-time.After(50 * time.Millisecond):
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

func TestGetArgs(t *testing.T) {
	old := os.Args
	t.Cleanup(func() {
		os.Args = old
		getArgs = defaultGetArgs
	})
	os.Args = []string{"go65"}
	if defaultGetArgs() != nil {
		t.Fatal("expected no args")
	}
	os.Args = []string{"go65", "prog.asm"}
	got := defaultGetArgs()
	if len(got) != 1 || got[0] != "prog.asm" {
		t.Fatalf("%v", got)
	}
}

func TestFilesTTYBanner(t *testing.T) {
	path := filepath.Join(t.TempDir(), "prog.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(m *computer.Computer, in io.Reader, out io.Writer, _ monitor.RunHooks) {
		_ = m
		started = true
	}
	t.Cleanup(func() { startSession = origStart })
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := startWithFiles(in, &out, true, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	if strings.Contains(out.String(), "6502 monitor") {
		t.Fatalf("%q", out.String())
	}
}

func TestRdkeyKeyThenRts(t *testing.T) {
	path := filepath.Join(t.TempDir(), "key.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nJSR $FD0C\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	started := false
	origStart := startSession
	startSession = func(m *computer.Computer, in io.Reader, out io.Writer, _ monitor.RunHooks) {
		_ = m
		started = true
	}
	t.Cleanup(func() {
		startSession = origStart
		newComputer = origNew
	})
	stdin = strings.NewReader("\x31")
	stdout = io.Discard
	statStdin = func() (os.FileInfo, error) { return nil, io.EOF }
	if err := run([]string{path}); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	if last == nil || last.CPU.A != 0x31 {
		t.Fatalf("A %v", last)
	}
}

func TestTTYFileRunUsesRaw(t *testing.T) {
	path := filepath.Join(t.TempDir(), "prog.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	called := false
	origRaw := rawStdin
	rawStdin = func(in io.Reader) func() {
		called = true
		return func() {}
	}
	t.Cleanup(func() { rawStdin = origRaw })
	in, writer := io.Pipe()
	_ = writer.Close()
	if err := startWithFiles(in, io.Discard, true, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if !called {
		t.Fatal("expected raw stdin")
	}
}

func TestHzFlag(t *testing.T) {
	var out bytes.Buffer
	l, help, err := parseArgs([]string{"-hz", "1000", "prog.asm"}, &out)
	if err != nil || help {
		t.Fatalf("err %v help %v", err, help)
	}
	if l.hz != 1000 || len(l.files) != 1 || l.files[0] != "prog.asm" {
		t.Fatalf("hz=%d files=%v", l.hz, l.files)
	}
	l, _, err = parseArgs([]string{"x.asm"}, &out)
	if err != nil || l.hz != 0 {
		t.Fatalf("default hz %d err %v", l.hz, err)
	}
}

func TestHelpFlags(t *testing.T) {
	origNew := newComputer
	created := 0
	newComputer = func() (*computer.Computer, error) {
		created++
		return origNew()
	}
	t.Cleanup(func() { newComputer = origNew })
	for _, flag := range []string{"-h", "-help"} {
		created = 0
		var out bytes.Buffer
		stdout = &out
		if err := run([]string{flag}); err != nil {
			t.Fatal(err)
		}
		if created != 0 {
			t.Fatalf("%s created a computer", flag)
		}
		if !strings.Contains(out.String(), ".asm") {
			t.Fatalf("%s usage %q", flag, out.String())
		}
	}
}

func TestBrkFrameShowsTextPage(t *testing.T) {
	path := filepath.Join(t.TempDir(), "brk.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nLDA #$41\nJSR $FFD2\nBRK\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(m *computer.Computer, in io.Reader, out io.Writer, _ monitor.RunHooks) {
		_ = m
		started = true
	}
	t.Cleanup(func() { startSession = origStart })
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := startWithFiles(in, &out, true, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	got := out.String()
	if strings.Contains(got, "\x1b[2J") {
		t.Fatal("erase-display")
	}
	if !strings.Contains(got, "\x1b[H") || !strings.Contains(got, "A") {
		t.Fatalf("expected home plus glyph %q", got)
	}
}

func TestGraphicalFileRunPaintsWindow(t *testing.T) {
	path := filepath.Join(t.TempDir(), "brk.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nLDA #$41\nJSR $FFD2\nBRK\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{})}
	openTextWindow = func() (textWindow, error) {
		return fw, nil
	}
	t.Cleanup(func() {
		openTextWindow = func() (textWindow, error) {
			return nil, io.EOF
		}
	})
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := startWithFiles(in, &out, true, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(out.String(), "\x1b[H") {
		t.Fatalf("ANSI %q", out.String())
	}
	if len(fw.pages) < 1 || fw.pages[0][0][0].Ch != 'A' {
		t.Fatalf("window %#v", fw.pages)
	}
}

func TestBrkPeeksWindowKey(t *testing.T) {
	path := filepath.Join(t.TempDir(), "brkkey.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nBRK\nLDA $27\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, 1)}
	fw.keys <- 0x31
	openTextWindow = func() (textWindow, error) {
		return fw, nil
	}
	t.Cleanup(func() {
		openTextWindow = func() (textWindow, error) {
			return nil, io.EOF
		}
	})
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	t.Cleanup(func() { newComputer = origNew })
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := startWithFiles(in, &out, false, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if last == nil || last.CPU.A != 0xb1 {
		t.Fatalf("A %v", last)
	}
}

func TestBrkPeekEmptyLeavesLatch(t *testing.T) {
	path := filepath.Join(t.TempDir(), "brkempty.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nBRK\nLDA $27\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, 1)}
	openTextWindow = func() (textWindow, error) {
		return fw, nil
	}
	t.Cleanup(func() {
		openTextWindow = func() (textWindow, error) {
			return nil, io.EOF
		}
	})
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	t.Cleanup(func() { newComputer = origNew })
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := startWithFiles(in, &out, false, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if last == nil || last.CPU.A != 0 {
		t.Fatalf("A %v $27=%02X", last, last.CPU.Memory[0x27])
	}
}

func TestNonTTYWindowRdkey(t *testing.T) {
	path := filepath.Join(t.TempDir(), "key.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nLDA #$41\nJSR $FFD2\nJSR $FD0C\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, 1)}
	fw.keys <- 0x31
	openTextWindow = func() (textWindow, error) {
		return fw, nil
	}
	t.Cleanup(func() {
		openTextWindow = func() (textWindow, error) {
			return nil, io.EOF
		}
	})
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	t.Cleanup(func() { newComputer = origNew })
	in, writer := io.Pipe()
	_ = writer.Close()
	var out bytes.Buffer
	if err := startWithFiles(in, &out, false, []string{path}, 0); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(out.String(), "\x1b[H") {
		t.Fatalf("ANSI %q", out.String())
	}
	if len(fw.pages) < 1 || fw.pages[0][0][0].Ch != 'A' {
		t.Fatalf("cells %#v", fw.pages)
	}
	if last == nil || last.CPU.A != 0x31 {
		t.Fatalf("A %v", last)
	}
}

func TestHaltReader(t *testing.T) {
	h := haltReader{r: strings.NewReader("A"), halt: make(chan struct{})}
	buf := make([]byte, 1)
	n, err := h.Read(buf)
	if err != nil || n != 1 || buf[0] != 'A' {
		t.Fatalf("n=%d err=%v b=%q", n, err, buf)
	}
	halt := make(chan struct{})
	pr, pw := io.Pipe()
	blocked := haltReader{r: pr, halt: halt}
	go func() { close(halt) }()
	n, err = blocked.Read(make([]byte, 1))
	if n != 0 || err != io.EOF {
		t.Fatalf("halt n=%d err=%v", n, err)
	}
	_ = pw.Close()
}

func TestLoadAsmDoesNotStartMonitor(t *testing.T) {
	path := filepath.Join(t.TempDir(), "prog.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nLDA #$42\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	started := false
	origStart := startSession
	startSession = func(m *computer.Computer, in io.Reader, out io.Writer, _ monitor.RunHooks) {
		_ = m
		started = true
	}
	t.Cleanup(func() {
		startSession = origStart
		newComputer = origNew
	})
	in, writer := io.Pipe()
	_ = writer.Close()
	stdin = in
	stdout = io.Discard
	statStdin = func() (os.FileInfo, error) { return nil, io.EOF }
	if err := run([]string{path}); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	if last == nil || last.CPU.A != 0x42 {
		t.Fatalf("A %v", last)
	}
}

func TestUnknownFlag(t *testing.T) {
	var out bytes.Buffer
	stdout = &out
	if err := run([]string{"-nope"}); err == nil {
		t.Fatal("expected flag error")
	}
}

func TestLoadBrkThenRts(t *testing.T) {
	path := filepath.Join(t.TempDir(), "brk.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nLDA #$07\nBRK\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	var last *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := origNew()
		last = m
		return m, err
	}
	started := false
	origStart := startSession
	startSession = func(m *computer.Computer, in io.Reader, out io.Writer, _ monitor.RunHooks) {
		_ = m
		started = true
	}
	t.Cleanup(func() {
		startSession = origStart
		newComputer = origNew
	})
	in, writer := io.Pipe()
	_ = writer.Close()
	stdin = in
	stdout = io.Discard
	statStdin = func() (os.FileInfo, error) { return nil, io.EOF }
	if err := run([]string{path}); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
	if last == nil || last.CPU.A != 0x07 {
		t.Fatalf("A %v", last)
	}
}

func TestUnknownOpcodeStop(t *testing.T) {
	path := filepath.Join(t.TempDir(), "badop.asm")
	if err := os.WriteFile(path, []byte("* = $A000\n.byte $02\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(m *computer.Computer, in io.Reader, out io.Writer, _ monitor.RunHooks) {
		_ = m
		started = true
	}
	t.Cleanup(func() { startSession = origStart })
	if err := run([]string{path}); err != nil {
		t.Fatal(err)
	}
	if started {
		t.Fatal("started monitor")
	}
}

func TestBadAsmDoesNotStart(t *testing.T) {
	path := filepath.Join(t.TempDir(), "bad.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nZZZ\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(m *computer.Computer, in io.Reader, out io.Writer, hooks monitor.RunHooks) {
		started = true
		origStart(m, in, out, hooks)
	}
	t.Cleanup(func() { startSession = origStart })
	if err := run([]string{path}); err == nil {
		t.Fatal("expected assemble error")
	}
	if started {
		t.Fatal("started monitor")
	}
}

func TestRunAppAndMain(t *testing.T) {
	getArgs = func() []string { return nil }
	t.Cleanup(func() { getArgs = defaultGetArgs })
	in, writer := io.Pipe()
	_ = writer.Close()
	stdin = in
	stdout = io.Discard
	stderr = io.Discard
	statStdin = func() (os.FileInfo, error) { return nil, io.EOF }
	if err := runApp(); err != nil {
		t.Fatal(err)
	}
	exited := 0
	fatalExit = func(code int) { exited = code }
	startFails := false
	statStdin = func() (os.FileInfo, error) {
		if startFails {
			return nil, nil
		}
		return os.Stdin.Stat()
	}
	_ = startFails
	main()
	if exited != 0 {
		t.Fatalf("exit %d", exited)
	}
	newComputer = func() (*computer.Computer, error) { return nil, io.EOF }
	var errBuf bytes.Buffer
	stderr = &errBuf
	main()
	if exited != 1 {
		t.Fatalf("exit %d", exited)
	}
}

func pageRow(page [][]display.Cell, row int) string {
	var b strings.Builder
	for _, cell := range page[row] {
		b.WriteByte(cell.Ch)
	}
	return strings.TrimRight(b.String(), " ")
}

// viRoot makes a root holding bin/vi.asm, with its includes pointing at
// the repo, and the file name holding body.
func viRoot(t *testing.T, name, body string) string {
	t.Helper()
	root := t.TempDir()
	testroot.Install(t, root)
	src, err := os.ReadFile("../../examples/bin/vi.asm")
	if err != nil {
		t.Fatal(err)
	}
	inc, err := filepath.Abs("../../include")
	if err != nil {
		t.Fatal(err)
	}
	rel, err := filepath.Rel(filepath.Join(root, "bin"), inc)
	if err != nil {
		t.Fatal(err)
	}
	// A root-absolute include would be read from the root (ADR 0086).
	text := strings.ReplaceAll(string(src), "\"../../include/", "\""+filepath.ToSlash(rel)+"/")
	if err := os.MkdirAll(filepath.Join(root, "bin"), 0o755); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, "bin", "vi.asm"), []byte(text), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(filepath.Join(root, name), []byte(body), 0o644); err != nil {
		t.Fatal(err)
	}
	return root
}

func TestRootShellRunsInWindow(t *testing.T) {
	root := viRoot(t, "w.asm", "NOP\n")
	keys := []byte("vi w.asm\r\x0eORTS\x1b:wq\rexit\r")
	fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, len(keys))}
	useWindow(t, fw)
	for _, b := range keys {
		fw.keys <- b
	}
	var out bytes.Buffer
	if err := startRoot(strings.NewReader(""), &out, true, root, "", 0); err != nil {
		t.Fatal(err)
	}
	if out.Len() != 0 || mounted != nil {
		t.Fatalf("terminal output %q mounted %v", out.String(), mounted)
	}
	got, _ := os.ReadFile(filepath.Join(root, "w.asm"))
	if string(got) != "RTS\nNOP\n" {
		t.Fatalf("file %q", got)
	}
	if len(fw.pages) == 0 || pageRow(fw.pages[0], 0) != "/$" {
		t.Fatalf("first page row 0 %q", pageRow(fw.pages[0], 0))
	}
	editorSeen := false
	for _, page := range fw.pages {
		if pageRow(page, 0) == "NOP" {
			editorSeen = true
		}
	}
	if !editorSeen {
		t.Fatal("editor page never painted")
	}
}

func TestRootShellProgramFramesInWindow(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	src := "* = $A000\nloop:\n  INC $3000\n  BRK\n  LDA $27\n  BPL loop\n  RTS\n"
	if err := os.WriteFile(filepath.Join(root, "frames.asm"), []byte(src), 0o644); err != nil {
		t.Fatal(err)
	}
	keys := []byte("./frames.asm\rxexit\r")
	fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, len(keys))}
	useWindow(t, fw)
	var machine *computer.Computer
	newComputer = func() (*computer.Computer, error) {
		m, err := computer.New()
		machine = m
		return m, err
	}
	for _, b := range keys {
		fw.keys <- b
	}
	if err := startRoot(strings.NewReader(""), io.Discard, true, root, "", 0); err != nil {
		t.Fatal(err)
	}
	if machine.CPU.Memory[0x3000] == 0 {
		t.Fatal("program never drew a frame")
	}
	last := fw.pages[len(fw.pages)-1]
	if !strings.HasPrefix(pageRow(last, 1), "/$") {
		t.Fatalf("no prompt after the program: %q %q", pageRow(last, 0), pageRow(last, 1))
	}
}

func TestRootShellInTerminal(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	if err := os.WriteFile(filepath.Join(root, "a.txt"), []byte("hi\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	origNew := newComputer
	newComputer = computer.New
	t.Cleanup(func() { newComputer = origNew })
	var out bytes.Buffer
	if err := startRoot(strings.NewReader("cat a.txt\nexit\n"), &out, false, root, "", 0); err != nil {
		t.Fatal(err)
	}
	if strings.Contains(out.String(), "6502 monitor") || !strings.Contains(out.String(), "/$ cat a.txt\nhi\n/$ ") {
		t.Fatalf("%q", out.String())
	}
}

func TestRootFlag(t *testing.T) {
	var out bytes.Buffer
	l, _, err := parseArgs([]string{"-root", "disk"}, &out)
	if err != nil || l.root != "disk" || len(l.files) != 0 {
		t.Fatalf("%+v %v", l, err)
	}
	if _, _, err := parseArgs([]string{"-root", "disk", "a.asm"}, &out); err == nil || !strings.Contains(err.Error(), "-root") {
		t.Fatalf("err %v", err)
	}
	missing := filepath.Join(t.TempDir(), "nope")
	err = startRoot(strings.NewReader(""), &out, false, missing, "", 0)
	if err == nil || !strings.Contains(err.Error(), missing) {
		t.Fatalf("err %v", err)
	}
}

func TestRunWithRoot(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	origArgs, origIn, origOut, origNew := getArgs, stdin, stdout, newComputer
	t.Cleanup(func() { getArgs, stdin, stdout, newComputer = origArgs, origIn, origOut, origNew })
	getArgs = func() []string { return []string{"-root", root} }
	stdin = strings.NewReader("mkdir src\nexit\n")
	var out bytes.Buffer
	stdout = &out
	newComputer = computer.New
	if err := runApp(); err != nil {
		t.Fatal(err)
	}
	if info, err := os.Stat(filepath.Join(root, "src")); err != nil || !info.IsDir() {
		t.Fatalf("mkdir %v; out %q", err, out.String())
	}
}

func TestFirmwareOriginRefused(t *testing.T) {
	path := filepath.Join(t.TempDir(), "rom.asm")
	if err := os.WriteFile(path, []byte("* = $F000\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	started := false
	origStart := startSession
	startSession = func(m *computer.Computer, in io.Reader, out io.Writer, hooks monitor.RunHooks) {
		started = true
		origStart(m, in, out, hooks)
	}
	origNew := newComputer
	newComputer = computer.New
	t.Cleanup(func() {
		startSession = origStart
		newComputer = origNew
	})
	err := run([]string{path})
	if err == nil || !strings.Contains(err.Error(), "writes firmware at $F000") {
		t.Fatalf("err %v", err)
	}
	if started {
		t.Fatal("started monitor")
	}
}

// titledWindow records SetTitle calls.
type titledWindow struct {
	*fakeWindow
	mu     sync.Mutex
	titles []string
}

func (w *titledWindow) SetTitle(name string) {
	w.mu.Lock()
	defer w.mu.Unlock()
	w.titles = append(w.titles, name)
}

func (w *titledWindow) got() string {
	w.mu.Lock()
	defer w.mu.Unlock()
	return strings.Join(w.titles, ",")
}

func useWindow(t *testing.T, w textWindow) {
	t.Helper()
	openTextWindow = func() (textWindow, error) {
		return w, nil
	}
	origNew := newComputer
	newComputer = computer.New
	t.Cleanup(func() {
		newComputer = origNew
		openTextWindow = func() (textWindow, error) {
			return nil, io.EOF
		}
	})
}

func TestProgramName(t *testing.T) {
	if got := programName("examples/hello.asm"); got != "hello" {
		t.Fatalf("%q", got)
	}
	if got := programName("/tmp/a.b.asm"); got != "a.b" {
		t.Fatalf("%q", got)
	}
}

func TestShellProgramTitlesWindow(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	path := filepath.Join(root, "hello.asm")
	if err := os.WriteFile(path, []byte("* = $A000\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	keys := []byte("./hello.asm\rexit\r")
	tw := &titledWindow{fakeWindow: &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, len(keys))}}
	useWindow(t, tw)
	for _, b := range keys {
		tw.keys <- b
	}
	if err := startRoot(strings.NewReader(""), io.Discard, true, root, "", 0); err != nil {
		t.Fatal(err)
	}
	if got := tw.got(); got != "hello" {
		t.Fatalf("titles %q", got)
	}
}

func TestLaunchFileTitlesWindow(t *testing.T) {
	dir := t.TempDir()
	first := filepath.Join(dir, "orbits.asm")
	second := filepath.Join(dir, "extra.asm")
	if err := os.WriteFile(first, []byte("* = $A000\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	if err := os.WriteFile(second, []byte("* = $B000\nRTS\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	tw := &titledWindow{fakeWindow: &fakeWindow{ready: make(chan struct{}), done: make(chan struct{})}}
	useWindow(t, tw)
	in, writer := io.Pipe()
	_ = writer.Close()
	if err := startWithFiles(in, io.Discard, true, []string{first, second}, 0); err != nil {
		t.Fatal(err)
	}
	if got := tw.got(); got != "orbits" {
		t.Fatalf("titles %q", got)
	}
}

func TestRootExamplesLifeAndOrbitsInWindow(t *testing.T) {
	root, err := filepath.Abs(filepath.Join("..", "..", "examples"))
	if err != nil {
		t.Fatal(err)
	}
	keys := []byte("./life.asm\rx./orbits.asm\rxexit\r")
	fw := &fakeWindow{ready: make(chan struct{}), done: make(chan struct{}), keys: make(chan byte, len(keys))}
	useWindow(t, fw)
	var machine *computer.Computer
	origNew := newComputer
	newComputer = func() (*computer.Computer, error) {
		m, err := computer.New()
		machine = m
		return m, err
	}
	t.Cleanup(func() { newComputer = origNew })
	for _, b := range keys {
		fw.keys <- b
	}
	if err := startRoot(strings.NewReader(""), io.Discard, true, root, "", 0); err != nil {
		t.Fatal(err)
	}
	lifeSeen := false
	for _, page := range fw.pages {
		for r := 1; r < 24; r++ {
			if strings.Contains(pageRow(page, r), "O") && strings.Contains(pageRow(page, r), "|") {
				lifeSeen = true
			}
		}
	}
	if !lifeSeen {
		t.Fatal("life never painted a board")
	}
	sun := 0
	for _, b := range machine.Banks[computer.Hires1-1] {
		if b == 14 {
			sun++
		}
	}
	if sun == 0 {
		t.Fatal("orbits never drew the sun on hires page 1")
	}
}

func TestCC65Flag(t *testing.T) {
	origEnv := getenv
	t.Cleanup(func() { getenv = origEnv })
	env := ""
	getenv = func(key string) string {
		if key == "GO65_CC65" {
			return env
		}
		return ""
	}
	var out bytes.Buffer
	l, _, err := parseArgs([]string{"-cc65", "/opt/cc65", "-root", "disk"}, &out)
	if err != nil || l.cc65 != "/opt/cc65" {
		t.Fatalf("%+v %v", l, err)
	}
	env = "/env/cc65"
	if l, _, _ = parseArgs(nil, &out); l.cc65 != "/env/cc65" {
		t.Fatalf("env: %q", l.cc65)
	}
	env = ""
	if l, _, _ = parseArgs(nil, &out); l.cc65 != mustAbs(t, defaultCC65) {
		t.Fatalf("default: %q", l.cc65)
	}
	out.Reset()
	if _, help, _ := parseArgs([]string{"-h"}, &out); !help || !strings.Contains(out.String(), "-cc65") {
		t.Fatalf("usage %q", out.String())
	}
}

func TestRootCompilesCWithToolchain(t *testing.T) {
	root := t.TempDir()
	testroot.Install(t, root)
	if err := os.WriteFile(filepath.Join(root, "hi.c"), []byte("int main(void) { return 0; }\n"), 0o644); err != nil {
		t.Fatal(err)
	}
	origNew := newComputer
	newComputer = computer.New
	t.Cleanup(func() { newComputer = origNew })
	var out bytes.Buffer
	if err := startRoot(strings.NewReader("./hi.c\nexit\n"), &out, false, root, "/nowhere", 0); err != nil {
		t.Fatal(err)
	}
	if !strings.Contains(out.String(), "./hi.c: cc65 not found: /nowhere") {
		t.Fatalf("%q", out.String())
	}
}

func TestCacheDir(t *testing.T) {
	origEnv := getenv
	t.Cleanup(func() { getenv = origEnv })
	env := "/env/cache"
	getenv = func(key string) string {
		if key == "GO65_CACHE" {
			return env
		}
		return ""
	}
	if got := cacheDir(); got != env {
		t.Fatalf("env: %q", got)
	}
	env = ""
	if got := cacheDir(); got != "" && filepath.Base(got) != "go65" {
		t.Fatalf("default: %q", got)
	}
}

func TestCachedCompileUsesTheCache(t *testing.T) {
	compile := cachedCompile(cc.Toolchain{Dir: "/nowhere"}, t.TempDir())
	if _, err := compile("x.c"); err == nil || err.Error() != "cc65 not found: /nowhere" {
		t.Fatalf("err = %v", err)
	}
}

// The repo's include directory is where tests find kernal.asm and os.asm.
func init() {
	base := getenv
	getenv = func(key string) string {
		if key == "GO65_INCLUDE" {
			abs, _ := filepath.Abs("../../include")
			return abs
		}
		return base(key)
	}
}

func mustAbs(t *testing.T, path string) string {
	t.Helper()
	abs, err := filepath.Abs(path)
	if err != nil {
		t.Fatal(err)
	}
	return abs
}
