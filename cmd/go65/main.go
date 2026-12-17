package main

import (
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"path/filepath"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cc"
	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display/window"
	"github.com/codemonkeyking/sixfiveohtwo/internal/keyboard"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/tty"
)

var (
	stdin     io.Reader = os.Stdin
	stdout    io.Writer = os.Stdout
	stderr    io.Writer = os.Stderr
	fatalExit           = os.Exit
	statStdin           = func() (os.FileInfo, error) { return os.Stdin.Stat() }
	getArgs             = func() []string {
		if len(os.Args) < 2 {
			return nil
		}
		return os.Args[1:]
	}
)

var newComputer = computer.New

var getenv = os.Getenv

// defaultCC65 is the toolchain `make cc65` builds, relative to the repo.
const defaultCC65 = "tools/cc65"

// defaultInclude is the system include directory for .asm programs in a
// mounted root, relative to the working directory like defaultCC65.
const defaultInclude = "include"

var rawStdin = tty.Raw

type textWindow interface {
	display.Sink
	keyboard.Source
	Run()
	Close()
	Done() <-chan struct{}
	Ready() <-chan struct{}
}

// titler is a window that can name the loaded program in its title.
type titler interface {
	SetTitle(name string)
}

// programName is a file's base name without its extension.
func programName(path string) string {
	return strings.TrimSuffix(filepath.Base(path), filepath.Ext(path))
}

var openTextWindow = func() (textWindow, error) {
	return window.Open()
}

type haltReader struct {
	r    io.Reader
	halt <-chan struct{}
}

func (h haltReader) Read(p []byte) (int, error) {
	type result struct {
		n   int
		err error
	}
	ch := make(chan result, 1)
	go func() {
		n, err := h.r.Read(p)
		ch <- result{n, err}
	}()
	select {
	case <-h.halt:
		return 0, io.EOF
	case res := <-ch:
		return res.n, res.err
	}
}

// mounted is the -root file system while a shell session runs (ADR 0065).
var mounted *osfs.FS

// osOptions boots the session at the OS shell when a root is mounted.
func osOptions(m *computer.Computer) []monitor.Option {
	if mounted == nil {
		return nil
	}
	return []monitor.Option{monitor.WithFS(mounted), monitor.WithStart(monitor.Shell), monitor.WithPort(m)}
}

var startSession = func(m *computer.Computer, in io.Reader, out io.Writer, hooks monitor.RunHooks) {
	monitor.Start(m.CPU, in, out, append(osOptions(m), monitor.WithRunHooks(hooks), monitor.WithBanks(m.Bank))...)
}

var startWindowSession = func(m *computer.Computer, keys keyboard.Source, screen monitor.Screen, hooks monitor.RunHooks) {
	opts := append(osOptions(m), monitor.WithRunHooks(hooks), monitor.WithBanks(m.Bank))
	if t, ok := keys.(keyboard.Tryer); ok {
		opts = append(opts, monitor.WithTryKey(t.TryRead))
	}
	if t, ok := keys.(titler); ok {
		opts = append(opts, monitor.WithTitle(t.SetTitle))
	}
	monitor.StartWindow(m.CPU, keys.Read, screen, opts...)
}

// newScreen attaches a display device that paints the machine's text bank
// and shown hires page, dirtied by video stores and memory-manager writes.
func newScreen(m *computer.Computer, out io.Writer) *display.Device {
	screen := display.NewDevice(m.CPU, out)
	screen.Text = m.Text()
	screen.Shown = m.Shown
	screen.Other = m.Other
	screen.IsVideo = m.VideoStore
	m.OnVideo = screen.MarkDirty
	return screen
}

// windowScreen paints the text page through the display device's sink.
type windowScreen struct {
	device *display.Device
}

func (w windowScreen) Enter()         {}
func (w windowScreen) Leave()         {}
func (w windowScreen) Paint(*cpu.CPU) { w.device.Flush() }

// launch is what the command line asks for.
type launch struct {
	files []string
	hz    int
	root  string
	cc65  string
}

func parseArgs(args []string, out io.Writer) (launch, bool, error) {
	fs := flag.NewFlagSet("go65", flag.ContinueOnError)
	fs.SetOutput(out)
	hzFlag := fs.Int("hz", 0, "CPU clock Hertz (default 1023000)")
	rootFlag := fs.String("root", "", "boot the OS shell with this host directory mounted as /")
	cc65Flag := fs.String("cc65", "", "cc65 toolchain for .c programs (default $GO65_CC65, then "+defaultCC65+")")
	fs.Usage = func() {
		_, _ = fmt.Fprint(out, "Usage: go65 [-hz n] [-cc65 dir] [-root dir | file.asm ...]\n")
		_, _ = fmt.Fprint(out, "Assemble and run .asm files, then exit. With -root, boot the OS shell. Otherwise enter the monitor.\n")
		fs.PrintDefaults()
	}
	if err := fs.Parse(args); err != nil {
		if errors.Is(err, flag.ErrHelp) {
			return launch{}, true, nil
		}
		return launch{}, false, err
	}
	l := launch{files: fs.Args(), hz: *hzFlag, root: *rootFlag, cc65: cc65Dir(*cc65Flag)}
	if l.root != "" && len(l.files) > 0 {
		return launch{}, false, fmt.Errorf("-root cannot be combined with .asm files")
	}
	return l, false, nil
}

// cc65Dir picks the cc65 toolchain: the -cc65 flag, then $GO65_CC65, then
// tools/cc65 (ADR 0071).
func cc65Dir(flagValue string) string {
	if flagValue != "" {
		return flagValue
	}
	if env := getenv("GO65_CC65"); env != "" {
		return env
	}
	return defaultCC65
}

// includeDir is the system include directory: $GO65_INCLUDE, else include.
func includeDir() string {
	if env := getenv("GO65_INCLUDE"); env != "" {
		return env
	}
	return defaultInclude
}

// cacheDir is where compiled C images are kept (ADR 0078): $GO65_CACHE,
// else go65 under the user cache directory; empty turns the cache off.
func cacheDir() string {
	if env := getenv("GO65_CACHE"); env != "" {
		return env
	}
	dir, err := os.UserCacheDir()
	if err != nil {
		return ""
	}
	return filepath.Join(dir, "go65")
}

func cachedCompile(t cc.Toolchain, dir string) func(string) ([]byte, error) {
	return func(src string) ([]byte, error) { return t.CompileCached(src, dir) }
}

// startRoot mounts root and boots the OS shell instead of the monitor.
func startRoot(in io.Reader, out io.Writer, tty bool, root, cc65 string, hz int) error {
	fsys, err := osfs.Open(root)
	if err != nil {
		return fmt.Errorf("-root: %w", err)
	}
	abs, err := filepath.Abs(root)
	if err != nil {
		return fmt.Errorf("-root: %w", err)
	}
	fsys.Compile = cachedCompile(cc.Toolchain{Dir: cc65, Root: abs}, cacheDir())
	if abs, err := filepath.Abs(includeDir()); err == nil {
		fsys.IncludeDir = abs
	}
	mounted = fsys
	defer func() {
		mounted = nil
		_ = fsys.Close()
	}()
	return startWithFiles(in, out, tty, nil, hz)
}

func start(in io.Reader, out io.Writer, tty bool) error {
	return startWithFiles(in, out, tty, nil, 0)
}

func startWithFiles(in io.Reader, out io.Writer, tty bool, files []string, hz int) error {
	machine, err := newComputer()
	if err != nil {
		return err
	}
	clk := clock.New()
	if hz != 0 {
		if err := clk.SetHz(hz); err != nil {
			return err
		}
	}
	var screen *display.Device
	var win textWindow
	if len(files) > 0 {
		if w, err := openTextWindow(); err == nil {
			win = w
			screen = newScreen(machine, out)
			screen.Sink = win
		}
	}
	if screen == nil && tty {
		screen = newScreen(machine, out)
	}
	if len(files) > 0 {
		if tty {
			restore := rawStdin(in)
			defer restore()
		}
		if win != nil {
			in = haltReader{r: in, halt: win.Done()}
		}
		var origin uint16
		for i, path := range files {
			saved := machine.CPU.Memory
			fileOrigin, err := load.File(machine.CPU, path)
			if err != nil {
				return err
			}
			if addr, bad := computer.FirstFirmwareChange(&saved, &machine.CPU.Memory); bad {
				machine.CPU.Memory = saved
				return fmt.Errorf("%s writes firmware at $%04X", path, addr)
			}
			if i == 0 {
				origin = fileOrigin
			}
		}
		hosted := func() error {
			return runHosted(machine.CPU, in, clk, screen, origin, win)
		}
		if win != nil {
			errc := make(chan error, 1)
			go func() {
				<-win.Ready()
				if t, ok := win.(titler); ok {
					t.SetTitle(programName(files[0]))
				}
				errc <- hosted()
				win.Close()
			}()
			win.Run()
			return <-errc
		}
		return hosted()
	}
	machine.CPU.PC = 0xf000
	if w, err := openTextWindow(); err == nil {
		screen := newScreen(machine, out)
		screen.Sink = w
		hooks := &runHooks{clk: clk, screen: screen}
		if iw, ok := w.(interrupter); ok {
			iw.SetInterrupt(hooks.Interrupt)
		}
		done := make(chan struct{})
		go func() {
			<-w.Ready()
			startWindowSession(machine, w, windowScreen{device: screen}, hooks)
			w.Close()
			close(done)
		}()
		w.Run()
		<-done
		return nil
	}
	if tty && mounted == nil {
		_, _ = fmt.Fprintln(out, "6502 monitor")
	}
	startSession(machine, in, out, &runHooks{clk: clk, sig: make(chan os.Signal, 1)})
	return nil
}

func runHosted(c *cpu.CPU, in io.Reader, clk *clock.Clock, screen *display.Device, origin uint16, keysSrc keyboard.Source) error {
	keys := keyboard.NewDevice(c, in)
	if keysSrc != nil {
		keys.SetSource(keysSrc)
	}
	hosted := computer.HostedOptions{}
	clk.Start(c.Cycles)
	result := computer.CallFromMemory(c, origin, hosted)
	for {
		clk.Sync(c.Cycles)
		if screen != nil {
			screen.Flush()
		}
		switch result.Stop {
		case "rts", "unknown":
			return nil
		case "pause":
			if c.PC != computer.KeyWait {
				return fmt.Errorf("program stopped: pause")
			}
			if !keys.Fill() {
				return nil
			}
			result = computer.RunHosted(c, 0, hosted)
		case "brk":
			if _, halt := keys.TryFill(); halt {
				return nil
			}
			result = computer.RunHosted(c, 0, hosted)
		default:
			return fmt.Errorf("program stopped: %s", result.Stop)
		}
	}
}

func run(args []string) error {
	l, help, err := parseArgs(args, stdout)
	if err != nil {
		return err
	}
	if help {
		return nil
	}
	fi, err := statStdin()
	tty := err == nil && fi != nil && fi.Mode()&os.ModeCharDevice != 0
	if l.root != "" {
		return startRoot(stdin, stdout, tty, l.root, l.cc65, l.hz)
	}
	return startWithFiles(stdin, stdout, tty, l.files, l.hz)
}

func runApp() error {
	return run(getArgs())
}

func main() {
	if err := runApp(); err != nil {
		_, _ = fmt.Fprintln(stderr, err)
		fatalExit(1)
	}
}
