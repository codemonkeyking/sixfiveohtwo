package main

import (
	"bytes"
	"errors"
	"flag"
	"fmt"
	"image"
	"image/png"
	"io"
	"os"
	"path/filepath"
	"strings"
	"time"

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
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
)

var (
	stdin     io.Reader = os.Stdin
	stdout    io.Writer = os.Stdout
	stderr    io.Writer = os.Stderr
	fatalExit           = os.Exit
	statStdin           = func() (os.FileInfo, error) { return os.Stdin.Stat() }
	stdoutTTY           = func() bool {
		fi, err := os.Stdout.Stat()
		return err == nil && fi.Mode()&os.ModeCharDevice != 0
	}
	getArgs = func() []string {
		if len(os.Args) < 2 {
			return nil
		}
		return os.Args[1:]
	}
)

var newComputer = computer.New

var newClock = clock.New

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
	monitor.Start(m.CPU, in, out, sessionOptions(m, hooks)...)
}

var startWindowSession = func(m *computer.Computer, keys keyboard.Source, screen monitor.Screen, hooks monitor.RunHooks) {
	opts := sessionOptions(m, hooks)
	if t, ok := keys.(keyboard.Tryer); ok {
		opts = append(opts, monitor.WithTryKey(t.TryRead))
	}
	if t, ok := keys.(titler); ok {
		opts = append(opts, monitor.WithTitle(t.SetTitle))
	}
	monitor.StartWindow(m.CPU, keys.Read, screen, opts...)
}

// deviceReset silences the devices a program or a GO left running.
func deviceReset(m *computer.Computer) func() {
	return func() {
		m.ResetTimer()
		m.ResetSound()
	}
}

// sessionOptions are what a session has with or without a window. Sound is
// rendered at the slices of a run only when there is something to hear.
func sessionOptions(m *computer.Computer, hooks monitor.RunHooks) []monitor.Option {
	opts := append(osOptions(m), monitor.WithRunHooks(hooks), monitor.WithBanks(m.Bank), monitor.WithTimerReset(deviceReset(m)))
	if r, ok := hooks.(*runHooks); ok {
		opts = append(opts, monitor.WithCycleLimit(r.cycles), monitor.WithTyped(r.typed))
		if r.audio != nil {
			opts = append(opts, monitor.WithSoundAdvance(r.audio.advance))
			if r.audio.movie != nil {
				opts = append(opts, monitor.WithFrame(r.audio.present))
			}
		}
	}
	return opts
}

// powerOn sounds the ROM's beep, leaving the processor as it was.
func powerOn(m *computer.Computer, snd *audio) {
	m.Beep()
	snd.rebase(m.CPU.Cycles)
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
	files      []string
	hz         int
	root       string
	cc65       string
	headless   bool
	screenshot string
	wav        string
	video      string
	cycles     uint64
	// noBeep boots the monitor or the shell without the power-on beep.
	noBeep bool
	// noSplash boots the shell in a window without the startup screen.
	noSplash bool
	// build is "host", "native", or "" for the default (ADR 0100).
	build string
}

func parseArgs(args []string, out io.Writer) (launch, bool, error) {
	fs := flag.NewFlagSet("go65", flag.ContinueOnError)
	fs.SetOutput(out)
	hzFlag := fs.Int("hz", 0, "CPU clock Hertz (default 1023000)")
	rootFlag := fs.String("root", "", "boot the OS shell with this host directory mounted as /")
	cc65Flag := fs.String("cc65", "", "cc65 toolchain for .c programs (default $GO65_CC65, then "+defaultCC65+")")
	headlessFlag := fs.Bool("headless", false, "run without a window (or set GO65_NO_WINDOW)")
	screenshotFlag := fs.String("screenshot", "", "write the screen to this PNG file when the run ends")
	wavFlag := fs.String("wav", "", "write the run's sound to this WAV file")
	videoFlag := fs.String("video", "", "record the run's screen and sound to this MP4 file (needs ffmpeg)")
	noBeepFlag := fs.Bool("nobeep", false, "boot the monitor or the OS shell without the power-on beep")
	noSplashFlag := fs.Bool("nosplash", false, "boot the OS shell in a window without the startup screen")
	buildFlag := fs.String("build", "", "build .asm and .c programs with the host (host) or inside the machine (native); default host with -headless, else native")
	cyclesFlag := fs.Int64("cycles", 0, "end a .asm run or a -root session after about this many CPU cycles")
	fs.Usage = func() {
		_, _ = fmt.Fprint(out, "Usage: go65 [-hz n] [-cc65 dir] [-headless] [-screenshot file.png] [-wav file.wav] [-video file.mp4] [-nobeep] [-nosplash] [-build host|native] [-cycles n] [-root dir | file.asm ...]\n")
		_, _ = fmt.Fprint(out, "Assemble and run .asm files, then exit. With -root, boot the OS shell. Otherwise enter the monitor.\n")
		fs.PrintDefaults()
	}
	if err := fs.Parse(args); err != nil {
		if errors.Is(err, flag.ErrHelp) {
			return launch{}, true, nil
		}
		return launch{}, false, err
	}
	if b := *buildFlag; b != "" && b != "host" && b != "native" {
		return launch{}, false, fmt.Errorf("-build must be host or native, got %q", b)
	}
	l := launch{
		build: *buildFlag, files: fs.Args(), hz: *hzFlag, root: *rootFlag, cc65: cc65Dir(*cc65Flag),
		headless: *headlessFlag, screenshot: *screenshotFlag, wav: *wavFlag, video: *videoFlag, noBeep: *noBeepFlag,
		noSplash: *noSplashFlag,
	}
	cyclesSet := false
	fs.Visit(func(f *flag.Flag) { cyclesSet = cyclesSet || f.Name == "cycles" })
	if cyclesSet {
		if *cyclesFlag <= 0 {
			return launch{}, false, fmt.Errorf("-cycles must be greater than 0, got %d", *cyclesFlag)
		}
		if len(l.files) == 0 && l.root == "" {
			return launch{}, false, fmt.Errorf("-cycles needs .asm files or -root")
		}
		l.cycles = uint64(*cyclesFlag)
	}
	if l.root != "" && len(l.files) > 0 {
		return launch{}, false, fmt.Errorf("-root cannot be combined with .asm files")
	}
	return l, false, nil
}

// cc65Dir picks the cc65 toolchain: the -cc65 flag, then $GO65_CC65, then
// tools/cc65 (ADR 0071). The result is absolute, because the compiler runs
// from the source's directory and a relative path would not find it there.
func cc65Dir(flagValue string) string {
	dir := defaultCC65
	if flagValue != "" {
		dir = flagValue
	} else if env := getenv("GO65_CC65"); env != "" {
		dir = env
	}
	if abs, err := filepath.Abs(dir); err == nil {
		return abs
	}
	return dir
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
	return startMounted(in, out, tty, launch{root: root, cc65: cc65, hz: hz})
}

// startMounted runs l with l.root mounted as the shell's /.
func startMounted(in io.Reader, out io.Writer, tty bool, l launch) error {
	fsys, err := osfs.Open(l.root)
	if err != nil {
		return fmt.Errorf("-root: %w", err)
	}
	abs, err := filepath.Abs(l.root)
	if err != nil {
		return fmt.Errorf("-root: %w", err)
	}
	fsys.NativeBuild = l.nativeBuild()
	fsys.Compile = cachedCompile(cc.Toolchain{Dir: l.cc65, Root: abs}, cacheDir())
	if abs, err := filepath.Abs(includeDir()); err == nil {
		fsys.IncludeDir = abs
	}
	mounted = fsys
	defer func() {
		mounted = nil
		_ = fsys.Close()
	}()
	return startLaunch(in, out, tty, l)
}

func start(in io.Reader, out io.Writer, tty bool) error {
	return startWithFiles(in, out, tty, nil, 0)
}

// noWindow reports whether no window may be opened (ADR 0084).
// nativeBuild reports whether the shell builds sources inside the machine:
// -build native, or by default whenever a window is open.
func (l launch) nativeBuild() bool {
	if l.build != "" {
		return l.build == "native"
	}
	return !l.noWindow()
}

func (l launch) noWindow() bool {
	return l.headless || getenv("GO65_NO_WINDOW") != ""
}

// firstLine is what a window types into the shell when it boots: the startup
// screen, if the root has one (ADR 0129).
func (l launch) firstLine() string {
	if l.noSplash || mounted == nil || !mounted.HasStartupScreen() {
		return ""
	}
	return "splash\r"
}

// openWindow opens the text window unless the launch is headless.
func (l launch) openWindow() (textWindow, error) {
	if l.noWindow() {
		return nil, errors.New("headless")
	}
	return openTextWindow()
}

// picture draws the machine's screen.
func picture(m *computer.Computer) *image.RGBA {
	return display.Snapshot(m.CPU.Memory[0x28], m.Text(), m.Shown(), m.Other())
}

// writeScreenshot saves the machine's screen as a PNG (ADR 0084).
func writeScreenshot(path string, m *computer.Computer) error {
	var buf bytes.Buffer
	if err := png.Encode(&buf, picture(m)); err != nil {
		return fmt.Errorf("-screenshot %s: %w", path, err)
	}
	if err := os.WriteFile(path, buf.Bytes(), 0o644); err != nil {
		return fmt.Errorf("-screenshot: %w", err)
	}
	return nil
}

// finish writes the screenshot after a run; the run's error comes first.
func (l launch) finish(m *computer.Computer, runErr error) error {
	if l.screenshot == "" {
		return runErr
	}
	if err := writeScreenshot(l.screenshot, m); err != nil && runErr == nil {
		return err
	}
	return runErr
}

func startWithFiles(in io.Reader, out io.Writer, tty bool, files []string, hz int) error {
	return startLaunch(in, out, tty, launch{files: files, hz: hz})
}

func startLaunch(in io.Reader, out io.Writer, tty bool, l launch) error {
	files, hz := l.files, l.hz
	machine, err := newComputer()
	if err != nil {
		return err
	}
	clk := newClock()
	if hz != 0 {
		if err := clk.SetHz(hz); err != nil {
			return err
		}
	}
	// Nobody watches a headless recording of piped input, so it goes as fast
	// as it can. Its timing comes from the cycles.
	if l.video != "" && l.noWindow() && !tty {
		clk.Sleep = func(time.Duration) {}
	}
	rec, err := l.record()
	if err != nil {
		return err
	}
	// finish ends the recordings and writes the screenshot; the run's error
	// comes first.
	var snd *audio
	finish := func(runErr error) error {
		if snd == nil {
			rec.abort()
		}
		if err := snd.close(machine.CPU.Cycles); err != nil && runErr == nil {
			runErr = err
		}
		return l.finish(machine, runErr)
	}
	var screen *display.Device
	var win textWindow
	if len(files) > 0 {
		if w, err := l.openWindow(); err == nil {
			win = w
			screen = newScreen(machine, out)
			screen.Sink = win
		}
	}
	// A headless run paints the terminal live only when both ends are one.
	if screen == nil && tty && (!l.noWindow() || stdoutTTY()) {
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
				return finish(err)
			}
			if addr, bad := computer.FirstFirmwareChange(&saved, &machine.CPU.Memory); bad {
				machine.CPU.Memory = saved
				return finish(fmt.Errorf("%s writes firmware at $%04X", path, addr))
			}
			if i == 0 {
				origin = fileOrigin
			}
		}
		snd = listen(machine, clk.Hz, rec, win != nil)
		hosted := func() error {
			return runHosted(machine.CPU, in, clk, screen, origin, win, l.cycles, snd)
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
			return finish(<-errc)
		}
		err := hosted()
		if l.noWindow() && screen == nil && machine.CPU.Memory[0x28] != video.ModeBitmap {
			_, _ = fmt.Fprintln(out, display.FormatPlainPage(machine.Text()))
		}
		return finish(err)
	}
	machine.CPU.PC = 0xf000
	if w, err := l.openWindow(); err == nil {
		screen := newScreen(machine, out)
		screen.Sink = w
		snd = listen(machine, clk.Hz, rec, true)
		hooks := &runHooks{clk: clk, screen: screen, audio: snd, cycles: l.cycles, typed: l.firstLine()}
		if iw, ok := w.(interrupter); ok {
			iw.SetInterrupt(hooks.Interrupt)
		}
		done := make(chan struct{})
		go func() {
			<-w.Ready()
			if !l.noBeep {
				powerOn(machine, snd)
			}
			startWindowSession(machine, w, windowScreen{device: screen}, hooks)
			w.Close()
			close(done)
		}()
		w.Run()
		<-done
		return finish(nil)
	}
	// Without a window nothing blanks the page, and its colors start black
	// on black; clear it so a screenshot can be read.
	if l.noWindow() || l.screenshot != "" {
		monitor.ClearPage(machine.CPU)
	}
	if tty && mounted == nil {
		_, _ = fmt.Fprintln(out, "6502 monitor")
	}
	snd = listen(machine, clk.Hz, rec, false)
	if !l.noBeep {
		powerOn(machine, snd)
	}
	startSession(machine, in, out, &runHooks{clk: clk, sig: make(chan os.Signal, 1), audio: snd, cycles: l.cycles})
	return finish(nil)
}

// sliceSteps is how often a -cycles run checks its budget.
const sliceSteps = 10000

func runHosted(c *cpu.CPU, in io.Reader, clk *clock.Clock, screen *display.Device, origin uint16, keysSrc keyboard.Source, cycles uint64, snd *audio) error {
	keys := keyboard.NewDevice(c, in)
	if keysSrc != nil {
		keys.SetSource(keysSrc)
	}
	// A timer halt comes back here to be paced and shown.
	hosted := computer.HostedOptions{Halts: true}
	// Slices also keep a tone that no store interrupts coming.
	if cycles != 0 || snd != nil {
		hosted.Slice = sliceSteps
	}
	clk.Start(c.Cycles)
	first := c.Cycles
	result := computer.CallFromMemory(c, origin, hosted)
	for {
		// A slice made only for sound must not start pacing a program
		// that runs unpaced.
		if result.Stop != "slice" || cycles != 0 {
			clk.Sync(c.Cycles)
			if screen != nil {
				screen.Flush()
			}
			snd.present(c.Cycles)
		} else {
			snd.advance(c.Cycles)
		}
		if cycles != 0 && c.Cycles-first >= cycles {
			return nil
		}
		switch result.Stop {
		case "rts", "unknown":
			return nil
		case "slice", "halt":
			result = computer.RunHosted(c, 0, hosted)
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
		return startMounted(stdin, stdout, tty, l)
	}
	return startLaunch(stdin, stdout, tty, l)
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
