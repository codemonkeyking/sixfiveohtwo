package features_test

import (
	"bytes"
	"context"
	"errors"
	"fmt"
	"io/fs"
	"os"
	"path/filepath"
	"regexp"
	"strconv"
	"strings"
	"testing"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cc"
	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/codemonkeyking/sixfiveohtwo/internal/osfs"
	"github.com/codemonkeyking/sixfiveohtwo/internal/soundtest"
	"github.com/codemonkeyking/sixfiveohtwo/internal/testroot"
	"github.com/cucumber/godog"
)

type world struct {
	machine *computer.Computer
	host    *monitor.Host
	out     *strings.Builder
	fileDir string
	prevDir string
	fs      *osfs.FS
	mark    int
	track   *track
	since   uint64 // cycle total when the last shell command was entered
	cc65    string
	hooks   monitor.RunHooks
	sound   *soundtest.Ear
}

// leaveWorkspace returns to the starting directory and removes the workspace.
func (w *world) leaveWorkspace() {
	if w.fs != nil {
		_ = w.fs.Close()
		w.fs = nil
	}
	if w.prevDir != "" {
		_ = os.Chdir(w.prevDir)
		w.prevDir = ""
	}
	if w.fileDir != "" {
		_ = os.RemoveAll(w.fileDir)
		w.fileDir = ""
	}
}

func (w *world) proc() *cpu.CPU {
	return w.machine.CPU
}

func (w *world) reset() error {
	w.leaveWorkspace()
	machine, err := computer.New()
	if err != nil {
		return err
	}
	w.machine = machine
	w.out = &strings.Builder{}
	w.host = nil
	w.cc65 = ""
	return nil
}

func (w *world) ensureHost() {
	if w.host == nil {
		w.host = monitor.Attach(w.proc(), w.out, monitor.WithBanks(w.machine.Bank))
	}
}

func (w *world) poke(value, address string) error {
	v, err := strconv.ParseUint(value, 16, 8)
	if err != nil {
		return err
	}
	a, err := strconv.ParseUint(address, 16, 16)
	if err != nil {
		return err
	}
	w.proc().Memory[uint16(a)] = byte(v)
	return nil
}

func (w *world) executeHex(hex string) error {
	bytes, err := cpu.ParseHexBytes(hex)
	if err != nil {
		return err
	}
	return cpu.ExecuteBytes(w.proc(), bytes)
}

func (w *world) enter(line string) error {
	w.ensureHost()
	w.host.Type(line)
	return nil
}

func (w *world) emptyLine() error {
	w.ensureHost()
	w.host.Type("")
	return nil
}

func parseHexByte(hex string) (byte, error) {
	v, err := strconv.ParseUint(hex, 16, 8)
	return byte(v), err
}

func parseHexWord(hex string) (uint16, error) {
	v, err := strconv.ParseUint(hex, 16, 16)
	return uint16(v), err
}

func (w *world) a() byte {
	if w.host != nil {
		return w.host.A()
	}
	return w.proc().A
}

func (w *world) x() byte {
	if w.host != nil {
		return w.host.X()
	}
	return w.proc().X
}

func (w *world) y() byte {
	if w.host != nil {
		return w.host.Y()
	}
	return w.proc().Y
}

func (w *world) pc() uint16 {
	if w.host != nil {
		return w.host.PC()
	}
	return w.proc().PC
}

func (w *world) cyclesNow() uint64 {
	if w.host != nil {
		return w.host.Cycles()
	}
	return w.proc().Cycles
}

func (w *world) accIs(hex string) error {
	want, err := parseHexByte(hex)
	if err != nil {
		return err
	}
	if w.a() != want {
		return fmt.Errorf("A=$%02X want $%02X", w.a(), want)
	}
	return nil
}

func (w *world) xIs(hex string) error {
	want, err := parseHexByte(hex)
	if err != nil {
		return err
	}
	if w.x() != want {
		return fmt.Errorf("X=$%02X want $%02X", w.x(), want)
	}
	return nil
}

func (w *world) yIs(hex string) error {
	want, err := parseHexByte(hex)
	if err != nil {
		return err
	}
	if w.y() != want {
		return fmt.Errorf("Y=$%02X want $%02X", w.y(), want)
	}
	return nil
}

// bankMem names bank n of the machine: 1 is the text bank, 2 and 3 the hires
// pages (ADR 0067).
func (w *world) bankMem(n int) (*[65536]byte, error) {
	b := w.machine.Bank(n)
	if b == nil {
		return nil, fmt.Errorf("no bank %d", n)
	}
	return b, nil
}

func (w *world) bankIs(n int, address, value string) error {
	b, err := w.bankMem(n)
	if err != nil {
		return err
	}
	a, err := parseHexWord(address)
	if err != nil {
		return err
	}
	want, err := parseHexByte(value)
	if err != nil {
		return err
	}
	if got := b[a]; got != want {
		return fmt.Errorf("bank %d offset $%04X=$%02X want $%02X", n, a, got, want)
	}
	return nil
}

// bankInk checks that bank n has a pixel of the color in hires rows lo to hi.
func (w *world) bankInk(n, color, lo, hi int) error {
	b, err := w.bankMem(n)
	if err != nil {
		return err
	}
	for _, p := range b[lo*320 : (hi+1)*320] {
		if int(p) == color {
			return nil
		}
	}
	return fmt.Errorf("bank %d has no pixel of color %d in rows %d to %d", n, color, lo, hi)
}

func (w *world) textBankIs(address, value string) error {
	return w.bankIs(computer.TextBank, address, value)
}

func (w *world) pokeBank(value string, n int, address string) error {
	b, err := w.bankMem(n)
	if err != nil {
		return err
	}
	a, err := parseHexWord(address)
	if err != nil {
		return err
	}
	v, err := parseHexByte(value)
	if err != nil {
		return err
	}
	b[a] = v
	return nil
}

func (w *world) pokeText(value, address string) error {
	return w.pokeBank(value, computer.TextBank, address)
}

func (w *world) memIs(address, value string) error {
	a, err := parseHexWord(address)
	if err != nil {
		return err
	}
	want, err := parseHexByte(value)
	if err != nil {
		return err
	}
	got := w.proc().Memory[a]
	if got != want {
		return fmt.Errorf("memory $%04X=$%02X want $%02X", a, got, want)
	}
	return nil
}

func (w *world) cycles(total int) error {
	if int(w.cyclesNow()) != total {
		return fmt.Errorf("CYC=%d want %d", w.cyclesNow(), total)
	}
	return nil
}

func (w *world) flagIs(name, state string) error {
	c := w.proc()
	got := map[string]bool{"carry": c.C, "zero": c.Z, "negative": c.N, "overflow": c.V, "decimal": c.D}[name]
	if got != (state == "set") {
		return fmt.Errorf("%s is %v want %s", name, got, state)
	}
	return nil
}

func (w *world) pcIs(hex string) error {
	want, err := parseHexWord(hex)
	if err != nil {
		return err
	}
	if w.pc() != want {
		return fmt.Errorf("PC=$%04X want $%04X", w.pc(), want)
	}
	return nil
}

func (w *world) atStar() error {
	if w.proc().Memory[0x1f] != 0 {
		return fmt.Errorf("$1F=%02X", w.proc().Memory[0x1f])
	}
	return nil
}

func visible(text string) string {
	s := strings.ReplaceAll(text, "\r\n", "\n")
	s = strings.ReplaceAll(s, "\r", "\n")
	return s
}

func expectedText(text string) string {
	return strings.ReplaceAll(text, `\n`, "\n")
}

func (w *world) outputIs(text string) error {
	want := expectedText(text)
	got := visible(w.out.String())
	if strings.Contains(got, want) {
		return nil
	}
	return fmt.Errorf("output %q does not contain %q", got, want)
}

func (w *world) reports(text string) error {
	got := visible(w.out.String())
	if strings.Contains(got, expectedText(text)) {
		return nil
	}
	return fmt.Errorf("output %q does not contain %q", got, text)
}

func (w *world) reportsError() error {
	got := visible(w.out.String())
	if strings.Contains(got, "invalid command") || strings.Contains(got, "no such file") {
		return nil
	}
	return fmt.Errorf("output %q is not an error", got)
}

func (w *world) workspace() error {
	dir, err := os.MkdirTemp("", "sixfiveohtwo-")
	if err != nil {
		return err
	}
	w.fileDir = dir
	// Work inside the workspace so the editor gets bare names: a long
	// TMPDIR (macOS /var/folders/...) would fill its status line.
	prev, err := os.Getwd()
	if err != nil {
		return err
	}
	w.prevDir = prev
	return os.Chdir(dir)
}

func unescapeKeys(text string) string {
	return strings.NewReplacer(`\e`, "\x1b", `\r`, "\r", `\n`, "\n", `\b`, "\x7f", `\t`, "\t", `^F`, "\x06", `^B`, "\x02", `^D`, "\x04").Replace(text)
}

func (w *world) writeNumbered(n int, name string) error {
	var b strings.Builder
	for i := 1; i <= n; i++ {
		fmt.Fprintf(&b, "line %d\n", i)
	}
	return os.WriteFile(filepath.Join(w.fileDir, name), []byte(b.String()), 0o644)
}

// writeDoc writes a doc string to a file in the root, for text with quotes.
func (w *world) writeDoc(name string, doc *godog.DocString) error {
	// A feature file cannot hold a tab in a doc string reliably, so <TAB> stands for one.
	if err := os.MkdirAll(filepath.Dir(filepath.Join(w.fileDir, name)), 0o755); err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(w.fileDir, name), []byte(strings.ReplaceAll(doc.Content, "<TAB>", "\t")+"\n"), 0o644)
}

// fileHasDoc checks that a file in the root contains a doc string as it is.
func (w *world) fileHasDoc(name string, doc *godog.DocString) error {
	got, err := os.ReadFile(filepath.Join(w.fileDir, name))
	if err != nil {
		return err
	}
	if !strings.Contains(string(got), doc.Content) {
		return fmt.Errorf("%s does not contain %q", name, doc.Content)
	}
	return nil
}

func (w *world) writeText(text, name string) error {
	return os.WriteFile(filepath.Join(w.fileDir, name), []byte(unescapeKeys(text)), 0o644)
}

// sample copies examples/bin/<name>.asm into the root's bin, pointing its
// includes at the repo so it assembles from a temp root.
func (w *world) sample(name string) error {
	src, err := os.ReadFile(filepath.Join(w.prevDir, "..", "examples", "bin", name+".asm"))
	if err != nil {
		return err
	}
	inc, err := filepath.Abs(filepath.Join(w.prevDir, "..", "include"))
	if err != nil {
		return err
	}
	rel, err := filepath.Rel(filepath.Join(w.fileDir, "bin"), inc)
	if err != nil {
		return err
	}
	// A root-absolute include would be read from the root (ADR 0086).
	text := strings.ReplaceAll(string(src), "\"../../include/", "\""+filepath.ToSlash(rel)+"/")
	if err := os.MkdirAll(filepath.Join(w.fileDir, "bin"), 0o755); err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(w.fileDir, "bin", name+".asm"), []byte(text), 0o644)
}

// example copies examples/name.asm into the root, pointing its include at the
// repository's include directory.
func (w *world) example(name string) error {
	src, err := os.ReadFile(filepath.Join(w.prevDir, "..", "examples", name+".asm"))
	if err != nil {
		return err
	}
	inc, err := filepath.Abs(filepath.Join(w.prevDir, "..", "include"))
	if err != nil {
		return err
	}
	rel, err := filepath.Rel(w.fileDir, inc)
	if err != nil {
		return err
	}
	text := strings.ReplaceAll(string(src), "\"../include/", "\""+filepath.ToSlash(rel)+"/")
	return os.WriteFile(filepath.Join(w.fileDir, name+".asm"), []byte(text), 0o644)
}

func (w *world) cyclesPassed(n int) error {
	if got := w.machine.CPU.Cycles - w.since; got < uint64(n) {
		return fmt.Errorf("%d cycles passed, want at least %d", got, n)
	}
	return nil
}

// hostTime fixes the host clock the real-time clock reads.
func (w *world) hostTime(text string) error {
	t, err := time.ParseInLocation("2006-01-02 15:04:05", text, time.UTC)
	if err != nil {
		return err
	}
	w.machine.SetNow(func() time.Time { return t })
	return nil
}

// mountRoot boots the OS shell with the workspace mounted as /.
func (w *world) mountRoot() error {
	if w.fileDir == "" {
		if err := w.workspace(); err != nil {
			return err
		}
	}
	if w.fs != nil {
		return nil
	}
	if err := testroot.Write(w.fileDir); err != nil {
		return err
	}
	fsys, err := osfs.Open(w.fileDir)
	if err != nil {
		return err
	}
	if w.cc65 == "" {
		dir, err := filepath.Abs(filepath.Join(w.prevDir, "..", "tools", "cc65"))
		if err != nil {
			return err
		}
		w.cc65 = dir
	}
	fsys.Compile = cc.Toolchain{Dir: w.cc65}.Compile
	if inc, err := filepath.Abs(filepath.Join(w.prevDir, "..", "include")); err == nil {
		fsys.IncludeDir = inc
	}
	w.fs = fsys
	w.host = monitor.Attach(w.proc(), w.out, monitor.WithFS(fsys), monitor.WithStart(monitor.Shell), monitor.WithBanks(w.machine.Bank), monitor.WithPort(w.machine), monitor.WithRunHooks(w.hooks), monitor.WithTimerReset(w.machine.ResetTimer))
	w.host.Keys("")
	return nil
}

func (w *world) edit(name string) error {
	if err := w.sample("vi"); err != nil {
		return err
	}
	if err := w.mountRoot(); err != nil {
		return err
	}
	return w.shellCommand("vi " + name)
}

func (w *world) shellCommand(line string) error {
	if err := w.mountRoot(); err != nil {
		return err
	}
	w.mark = len(w.out.String())
	w.since = w.machine.CPU.Cycles
	w.host.Type(line)
	return nil
}

// shellCommandKeys enters a command and queues keys behind it, so a program
// that reads the keyboard finds them when it starts.
func (w *world) shellCommandKeys(line, keys string) error {
	if err := w.mountRoot(); err != nil {
		return err
	}
	w.mark = len(w.out.String())
	w.host.Type(line + "\r" + unescapeKeys(keys))
	return nil
}

// programEnds lets the running program go on past its frames, with no key,
// until the shell prompts again.
func (w *world) programEnds() error {
	for range 100_000 {
		if strings.HasSuffix(w.out.String()[w.mark:], "$ ") {
			return nil
		}
		w.host.Keys("")
	}
	return errors.New("the program is still running")
}

// programRuns lets the running program go on for a time, with no key.
func (w *world) programRuns(seconds int) error {
	for end := w.machine.CPU.Cycles + uint64(seconds)*clock.DefaultHz; w.machine.CPU.Cycles < end; {
		before := w.machine.CPU.Cycles
		if w.host.Keys(""); w.machine.CPU.Cycles == before {
			return errors.New("the program is not running")
		}
	}
	return nil
}

func (w *world) shellShows(text string) error {
	got := w.out.String()[w.mark:]
	if !strings.Contains(got, unescapeKeys(text)) {
		return fmt.Errorf("shell output %q does not contain %q", got, unescapeKeys(text))
	}
	return nil
}

func (w *world) shellLacks(text string) error {
	if got := w.out.String()[w.mark:]; strings.Contains(got, unescapeKeys(text)) {
		return fmt.Errorf("shell output %q contains %q", got, unescapeKeys(text))
	}
	return nil
}

// rootFile copies a repo file into the mounted root.
func (w *world) rootFile(name, from string) error {
	body, err := os.ReadFile(filepath.Join(w.prevDir, "..", filepath.FromSlash(from)))
	if err != nil {
		return err
	}
	dst := filepath.Join(w.fileDir, filepath.FromSlash(name))
	if err := os.MkdirAll(filepath.Dir(dst), 0o755); err != nil {
		return err
	}
	return os.WriteFile(dst, body, 0o644)
}

// fileAge sets a root file's modification time to n seconds ago, so make
// sees an order that whole-second times would otherwise hide (ADR 0095).
func (w *world) fileAge(name string, n int) error {
	at := time.Now().Add(-time.Duration(n) * time.Second)
	return os.Chtimes(filepath.Join(w.fileDir, filepath.FromSlash(name)), at, at)
}

// macroText is the text of macro i, size characters that end in its number.
func macroText(i, size int) string {
	n := fmt.Sprintf("+%d", i)
	return strings.Repeat("9", size-len(n)) + n
}

// writeMacros writes a source that defines count macros, then uses each.
func (w *world) writeMacros(count, size int, name string) error {
	var b strings.Builder
	for i := range count {
		fmt.Fprintf(&b, "#define M%d %s\n", i, macroText(i, size))
	}
	for i := range count {
		fmt.Fprintf(&b, "x%d M%d;\n", i, i)
	}
	return os.WriteFile(filepath.Join(w.fileDir, name), []byte(b.String()), 0o644)
}

// macrosExpanded checks that name holds the text of every macro of writeMacros.
func (w *world) macrosExpanded(name string, count, size int) error {
	for i := range count {
		if err := w.fileHas(name, fmt.Sprintf("x%d %s", i, macroText(i, size))); err != nil {
			return err
		}
	}
	return nil
}

// makeProgram puts make, cpp and mcc and the mini-C library in the root.
func (w *world) makeProgram() error {
	if err := w.miniC(); err != nil {
		return err
	}
	return w.rootFile("bin/make.c", "examples/bin/make.c")
}

// miniC copies the mini-C compiler, its sources, and its library into the
// mounted root, where mcc expects them (ADR 0086).
func (w *world) miniC() error {
	for _, f := range []string{
		"bin/mcc.c", "bin/cpp.c",
		"src/mcc/bank.c", "src/mcc/names.c", "src/mcc/types.c", "src/mcc/lex.c", "src/mcc/sym.c", "src/mcc/gen.c",
		"src/mcc/const.c", "src/mcc/parse.c",
		"lib/mcc/crt.asm", "lib/mcc/stdio.asm", "lib/mcc/stdio.h",
		"lib/mcc/string.asm", "lib/mcc/string.h", "lib/mcc/stdlib.asm", "lib/mcc/stdlib.h",
		"lib/mcc/go65.asm", "lib/mcc/go65.h", "lib/mcc/go65.def",
		"lib/mcc/go65sys.asm", "lib/mcc/go65sys.h", "lib/mcc/ovfile.asm", "lib/mcc/ovnone.asm",
	} {
		if err := w.rootFile(f, "examples/"+f); err != nil {
			return err
		}
	}
	return nil
}

// miniCSource copies the compiler's own source under dir, so mcc can compile
// it without the output landing beside the running /bin/mcc (ADR 0090).
func (w *world) miniCSource(dir string) error {
	for _, f := range []string{
		"bin/mcc.c",
		"src/mcc/bank.c", "src/mcc/names.c", "src/mcc/types.c", "src/mcc/lex.c", "src/mcc/sym.c", "src/mcc/gen.c",
		"src/mcc/const.c", "src/mcc/parse.c",
	} {
		if err := w.rootFile(dir+"/"+f, "examples/"+f); err != nil {
			return err
		}
	}
	return nil
}

// assembler puts asm and its sources in the mounted root (ADR 0096).
func (w *world) assembler() error {
	for _, f := range []string{
		"bin/asm.c", "src/asm/optab.c", "src/asm/sym.c", "src/asm/read.c", "src/asm/enc.c",
	} {
		if err := w.rootFile(f, "examples/"+f); err != nil {
			return err
		}
	}
	return nil
}

// nativeBuild installs run, cc, asm, cpp and mcc as images in /bin, built once
// with the host compiler, and turns native build mode on (ADR 0100).
func (w *world) nativeBuild() error {
	if err := w.mountRoot(); err != nil {
		return err
	}
	for _, f := range []string{
		"lib/mcc/crt.asm", "lib/mcc/stdio.asm", "lib/mcc/stdio.h",
		"lib/mcc/string.asm", "lib/mcc/string.h", "lib/mcc/stdlib.asm", "lib/mcc/stdlib.h",
		"lib/mcc/go65.asm", "lib/mcc/go65.h", "lib/mcc/go65.def",
		"lib/mcc/go65sys.asm", "lib/mcc/go65sys.h", "lib/mcc/ovfile.asm", "lib/mcc/ovnone.asm",
	} {
		if err := w.rootFile(f, "examples/"+f); err != nil {
			return err
		}
	}
	for _, name := range []string{"run", "cc", "asm", "cpp", "mcc"} {
		src := filepath.Join(w.prevDir, "..", "examples", "bin", name+".c")
		image, err := w.fs.Compile(src)
		if err != nil {
			return fmt.Errorf("%s: %w", name, err)
		}
		dst := filepath.Join(w.fileDir, "bin", name)
		if err := os.MkdirAll(filepath.Dir(dst), 0o755); err != nil {
			return err
		}
		if err := os.WriteFile(dst, image, 0o644); err != nil {
			return err
		}
	}
	return w.nativeOn()
}

// nativeOn turns native build mode on without installing the tools.
func (w *world) nativeOn() error {
	if err := w.mountRoot(); err != nil {
		return err
	}
	w.fs.NativeBuild = true
	return nil
}

// systemIncludes copies include/*.asm into the root, where the examples find
// them as ../include/ (ADR 0096).
func (w *world) systemIncludes() error {
	found, err := filepath.Glob(filepath.Join(w.prevDir, "..", "include", "*.asm"))
	if err != nil || len(found) == 0 {
		return fmt.Errorf("no include files: %v", err)
	}
	for _, f := range found {
		if err := w.rootFile("include/"+filepath.Base(f), "include/"+filepath.Base(f)); err != nil {
			return err
		}
	}
	return nil
}

// writeBytes writes a file in the workspace from hex bytes.
func (w *world) writeBytes(name, hexBytes string) error {
	data, err := cpu.ParseHexBytes(hexBytes)
	if err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(w.fileDir, filepath.FromSlash(name)), data, 0o644)
}

// imageIs checks that an image in the root is the load address and bytes given
// as hex, and nothing more.
func (w *world) imageIs(name, hexBytes string) error {
	body, err := os.ReadFile(filepath.Join(w.fileDir, filepath.FromSlash(name)))
	if err != nil {
		return err
	}
	want, err := cpu.ParseHexBytes(hexBytes)
	if err != nil {
		return err
	}
	if !bytes.Equal(body, want) {
		return fmt.Errorf("%s holds % X, want % X", name, body, want)
	}
	return nil
}

// imageMatchesHost checks that an image in the root holds the origin and the
// bytes the host assembler writes for the same source file in the root.
func (w *world) imageMatchesHost(image, source string) error {
	body, err := os.ReadFile(filepath.Join(w.fileDir, filepath.FromSlash(image)))
	if err != nil {
		return err
	}
	if len(body) < 2 {
		return fmt.Errorf("%s is %d bytes, not an image", image, len(body))
	}
	src := filepath.Join(w.fileDir, filepath.FromSlash(source))
	text, err := os.ReadFile(src)
	if err != nil {
		return err
	}
	c := cpu.New()
	origin, segs, err := assemble.AssembleOverlays(c, string(text), filepath.Dir(src), w.fileDir, nil)
	if err != nil {
		return err
	}
	if len(segs) > 0 {
		if len(body) < 8 {
			return fmt.Errorf("%s is %d bytes, not an extended image", image, len(body))
		}
		end := int(origin) + (int(body[4]) | int(body[5])<<8)
		if end > len(c.Memory) || !bytes.Equal(body, osfs.BuildImage(int(origin), c.Memory[origin:end], int(origin), segs)) {
			return fmt.Errorf("%s is not the image the host builds with %d segments", image, len(segs))
		}
		return nil
	}
	if got := uint16(body[0]) | uint16(body[1])<<8; got != origin {
		return fmt.Errorf("%s starts at $%04X, the host assembler at $%04X", image, got, origin)
	}
	for i, b := range body[2:] {
		if want := c.Memory[uint16(int(origin)+i)]; b != want {
			return fmt.Errorf("%s differs at $%04X: %02X, the host assembler wrote %02X", image, int(origin)+i, b, want)
		}
	}
	// Nothing the host wrote may be missing from the end of the image.
	for i := len(body) - 2; i < len(body)-2+256 && int(origin)+i <= 0xFFFF; i++ {
		if want := c.Memory[uint16(int(origin)+i)]; want != 0 {
			return fmt.Errorf("%s ends at $%04X, but the host assembler wrote %02X at $%04X", image, int(origin)+len(body)-2, want, int(origin)+i)
		}
	}
	return nil
}

// fileExists checks that a file in the root exists.
func (w *world) fileExists(name string) error {
	if _, err := os.Stat(filepath.Join(w.fileDir, filepath.FromSlash(name))); err != nil {
		return fmt.Errorf("%s does not exist (%v)", name, err)
	}
	return nil
}

var zeroPageWrite = regexp.MustCompile(`(?im)^\s*(STA|STX|STY|INC|DEC|ASL|LSR|ROL|ROR)\s+\$([0-9A-F]{2})(\s|,|;|$)`)

// noLowZeroPage checks that an assembly file in the root names no zero page
// address below $C0 as the operand of a store or read-modify-write.
func (w *world) noLowZeroPage(name string) error {
	body, err := os.ReadFile(filepath.Join(w.fileDir, filepath.FromSlash(name)))
	if err != nil {
		return err
	}
	for _, m := range zeroPageWrite.FindAllStringSubmatch(string(body), -1) {
		if m[2] < "C0" {
			return fmt.Errorf("%s writes zero page $%s", name, m[2])
		}
	}
	return nil
}

func (w *world) toolchain(dir string) error {
	w.cc65 = dir
	return nil
}

// limitedSession runs a session of its own on input that ends.
func (w *world) limitedSession(limit int, input string) error {
	if err := w.mountRoot(); err != nil {
		return err
	}
	w.mark = len(w.out.String())
	w.since = w.proc().Cycles
	monitor.Start(w.proc(), strings.NewReader(unescapeKeys(input)), w.out, monitor.WithFS(w.fs), monitor.WithStart(monitor.Shell),
		monitor.WithBanks(w.machine.Bank), monitor.WithPort(w.machine), monitor.WithCycleLimit(uint64(limit)))
	return nil
}

func (w *world) shellPrompt(prompt string) error {
	if got := w.out.String(); !strings.HasSuffix(got, prompt) {
		return fmt.Errorf("output %q does not end in %q", got, prompt)
	}
	return nil
}

func (w *world) dirExists(name string) error {
	info, err := os.Stat(filepath.Join(w.fileDir, name))
	if err != nil {
		return err
	}
	if !info.IsDir() {
		return fmt.Errorf("%s is not a directory", name)
	}
	return nil
}

func (w *world) press(keys string) error {
	w.ensureHost()
	w.host.Keys(unescapeKeys(keys))
	return nil
}

func (w *world) screenRow(row int) string {
	base := 0x0400 + row*80
	return strings.TrimRight(string(w.machine.Text()[base:base+80]), " ")
}

func (w *world) rowIs(row int, text string) error {
	if got := w.screenRow(row); got != text {
		return fmt.Errorf("row %d = %q want %q", row, got, text)
	}
	return nil
}

func (w *world) statusShows(text string) error {
	if got := w.screenRow(23); !strings.Contains(got, text) {
		return fmt.Errorf("status %q does not contain %q", got, text)
	}
	return nil
}

func (w *world) editorState(state string) error {
	w.ensureHost()
	if open := w.host.FullScreen(); open != (state == "open") {
		return fmt.Errorf("editor open = %v", open)
	}
	return nil
}

func (w *world) fileText(name, text string) error {
	got, err := os.ReadFile(filepath.Join(w.fileDir, name))
	if err != nil {
		return err
	}
	if want := unescapeKeys(text); string(got) != want {
		return fmt.Errorf("%s = %q want %q", name, got, want)
	}
	return nil
}

// fileHas checks that a file in the root contains text.
func (w *world) fileHas(name, text string) error {
	got, err := os.ReadFile(filepath.Join(w.fileDir, name))
	if err != nil {
		return err
	}
	if !strings.Contains(string(got), unescapeKeys(text)) {
		return fmt.Errorf("%s does not contain %q", name, text)
	}
	return nil
}

// fileLacks checks that a file in the root does not contain text.
func (w *world) fileLacks(name, text string) error {
	got, err := os.ReadFile(filepath.Join(w.fileDir, name))
	if err != nil {
		return err
	}
	if strings.Contains(string(got), unescapeKeys(text)) {
		return fmt.Errorf("%s contains %q", name, text)
	}
	return nil
}

// filesEqual checks that two files in the root have the same bytes.
func (w *world) filesEqual(a, b string) error {
	x, err := os.ReadFile(filepath.Join(w.fileDir, a))
	if err != nil {
		return err
	}
	y, err := os.ReadFile(filepath.Join(w.fileDir, b))
	if err != nil {
		return err
	}
	if !bytes.Equal(x, y) {
		return fmt.Errorf("%s (%d bytes) differs from %s (%d bytes)", a, len(x), b, len(y))
	}
	return nil
}

// writeBigFunction writes a C file whose one function has n statements.
func (w *world) writeBigFunction(n int, name string) error {
	var b strings.Builder
	b.WriteString("int main(void)\n{\n    int x;\n    x = 0;\n")
	for i := 0; i < n; i++ {
		b.WriteString("    x = x + 1;\n")
	}
	b.WriteString("    return x;\n}\n")
	return os.WriteFile(filepath.Join(w.fileDir, name), []byte(b.String()), 0o644)
}

func (w *world) noFile(name string) error {
	if _, err := os.Stat(filepath.Join(w.fileDir, name)); !os.IsNotExist(err) {
		return fmt.Errorf("%s exists (%v)", name, err)
	}
	return nil
}

func (w *world) noFileLike(dir, prefix string) error {
	entries, err := os.ReadDir(filepath.Join(w.fileDir, dir))
	if err != nil {
		return err
	}
	for _, e := range entries {
		if strings.HasPrefix(e.Name(), prefix) {
			return fmt.Errorf("%s exists", e.Name())
		}
	}
	return nil
}

// claim reports whether this process is the one to run scenario id. make bdd
// runs several copies of the suite that share dir, and each scenario goes to
// the first copy to create its file. An empty dir runs everything.
func claim(dir, id string) bool {
	if dir == "" {
		return true
	}
	f, err := os.OpenFile(filepath.Join(dir, id), os.O_CREATE|os.O_EXCL, 0o600)
	if errors.Is(err, fs.ErrExist) {
		return false
	}
	// Run on any other error: running twice is safe, running nowhere is not.
	if err == nil {
		_ = f.Close()
	}
	return true
}

func InitializeScenario(ctx *godog.ScenarioContext) {
	w := &world{}
	var started time.Time
	ctx.Before(func(ctx context.Context, sc *godog.Scenario) (context.Context, error) {
		if !claim(os.Getenv("GODOG_CLAIMS"), sc.Id) {
			started = time.Time{}
			return ctx, godog.ErrSkip
		}
		started = time.Now()
		return ctx, w.reset()
	})
	ctx.After(func(ctx context.Context, sc *godog.Scenario, err error) (context.Context, error) {
		if os.Getenv("GODOG_TIMING") != "" && !started.IsZero() {
			fmt.Fprintf(os.Stderr, "scenario-time\t%.3f\t%s\t%s\n", time.Since(started).Seconds(), sc.Uri, sc.Name)
		}
		w.leaveWorkspace()
		return ctx, nil
	})
	ctx.Step(`^a reset processor$`, w.reset)
	ctx.Step(`^the sound is recorded$`, w.recordSound)
	ctx.Step(`^note (\d+) is (\d+) Hz for (\d+) ms$`, w.noteIs)
	ctx.Step(`^(\d+) notes were played$`, w.noteCount)
	ctx.Step(`^both voices played and are off$`, w.bothVoicesPlayed)
	ctx.Step(`^I poke \$([0-9A-Fa-f]{2}) into memory \$([0-9A-Fa-f]{4})$`, w.poke)
	ctx.Step(`^I execute the hex bytes "([^"]*)"$`, w.executeHex)
	ctx.Step(`^the accumulator is \$([0-9A-Fa-f]{2})$`, w.accIs)
	ctx.Step(`^X is \$([0-9A-Fa-f]{2})$`, w.xIs)
	ctx.Step(`^Y is \$([0-9A-Fa-f]{2})$`, w.yIs)
	ctx.Step(`^memory \$([0-9A-Fa-f]{4}) is \$([0-9A-Fa-f]{2})$`, w.memIs)
	ctx.Step(`^text bank \$([0-9A-Fa-f]{4}) is \$([0-9A-Fa-f]{2})$`, w.textBankIs)
	ctx.Step(`^bank (\d) offset \$([0-9A-Fa-f]{4}) is \$([0-9A-Fa-f]{2})$`, w.bankIs)
	ctx.Step(`^bank (\d) has pixels of color (\d+) in rows (\d+) to (\d+)$`, w.bankInk)
	ctx.Step(`^I poke \$([0-9A-Fa-f]{2}) into text bank \$([0-9A-Fa-f]{4})$`, w.pokeText)
	ctx.Step(`^I poke \$([0-9A-Fa-f]{2}) into bank (\d) offset \$([0-9A-Fa-f]{4})$`, w.pokeBank)
	ctx.Step(`^the cycle total is (\d+)$`, w.cycles)
	ctx.Step(`^I enter the monitor command "([^"]*)"$`, w.enter)
	ctx.Step(`^the operator entered "([^"]*)"$`, w.enter)
	ctx.Step(`^the operator enters an empty line$`, w.emptyLine)
	ctx.Step(`^the monitor is at the \* prompt$`, w.atStar)
	ctx.Step(`^the monitor output is "([^"]*)"$`, w.outputIs)
	ctx.Step(`^the (carry|zero|negative|overflow|decimal) flag is (set|clear)$`, w.flagIs)
	ctx.Step(`^the program counter is \$([0-9A-Fa-f]{4})$`, w.pcIs)
	ctx.Step(`^the monitor reports "([^"]*)"$`, w.reports)
	ctx.Step(`^the monitor reports an error$`, w.reportsError)
	ctx.Step(`^a file workspace$`, w.workspace)
	ctx.Step(`^I write a C file of (\d+) macros of (\d+) characters to "([^"]*)"$`, w.writeMacros)
	ctx.Step(`^the file "([^"]*)" expands all (\d+) macros of (\d+) characters$`, w.macrosExpanded)
	ctx.Step(`^I write text "([^"]*)" to "([^"]*)"$`, w.writeText)
	ctx.Step(`^I write the file "([^"]*)":$`, w.writeDoc)
	ctx.Step(`^the file "([^"]*)" contains:$`, w.fileHasDoc)
	ctx.Step(`^I write (\d+) numbered lines to "([^"]*)"$`, w.writeNumbered)
	ctx.Step(`^I edit "([^"]*)"$`, w.edit)
	ctx.Step(`^I press "([^"]*)"$`, w.press)
	ctx.Step(`^editor row (\d+) is "([^"]*)"$`, w.rowIs)
	ctx.Step(`^screen row (\d+) is "([^"]*)"$`, w.rowIs)
	ctx.Step(`^the editor status shows "([^"]*)"$`, w.statusShows)
	ctx.Step(`^the editor is (open|closed)$`, w.editorState)
	ctx.Step(`^the file "([^"]*)" holds text "([^"]*)"$`, w.fileText)
	ctx.Step(`^there is no file "([^"]*)"$`, w.noFile)
	ctx.Step(`^the directory "([^"]*)" holds no file that starts with "([^"]*)"$`, w.noFileLike)
	ctx.Step(`^the host time is "([^"]*)"$`, w.hostTime)
	ctx.Step(`^the root has the example program "([^"]*)"$`, w.example)
	ctx.Step(`^at least (\d+) cycles pass$`, w.cyclesPassed)
	ctx.Step(`^a mounted root$`, w.mountRoot)
	ctx.Step(`^the root has the sample program "([^"]*)"$`, w.sample)
	ctx.Step(`^I enter the shell command "([^"]*)"$`, w.shellCommand)
	ctx.Step(`^the file "([^"]*)" is a (\d+) Hz tone of (\d+) ms$`, w.toneFile)
	ctx.Step(`^the samples are recorded$`, w.recordSamples)
	ctx.Step(`^(\d+) Hz is heard for (\d+) ms$`, w.heard)
	ctx.Step(`^the samples stop within (\d+) ms$`, w.stopped)
	ctx.Step(`^I enter the shell command "([^"]*)" and type "([^"]*)"$`, w.shellCommandKeys)
	ctx.Step(`^a shell session limited to (\d+) cycles reads "([^"]*)"$`, w.limitedSession)
	ctx.Step(`^the program runs to its end$`, w.programEnds)
	ctx.Step(`^the recording is (playing|over)$`, w.recording)
	ctx.Step(`^the program runs for (\d+) seconds$`, w.programRuns)
	ctx.Step(`^the shell shows "([^"]*)"$`, w.shellShows)
	ctx.Step(`^the shell prompt is "([^"]*)"$`, w.shellPrompt)
	ctx.Step(`^the shell does not show "([^"]*)"$`, w.shellLacks)
	ctx.Step(`^the root has the file "([^"]*)" from "([^"]*)"$`, w.rootFile)
	ctx.Step(`^the C toolchain is "([^"]*)"$`, w.toolchain)
	ctx.Step(`^the root has the mini-C compiler$`, w.miniC)
	ctx.Step(`^the root has make and the mini-C compiler$`, w.makeProgram)
	ctx.Step(`^the root has the assembler$`, w.assembler)
	ctx.Step(`^native build is on with the toolchain installed$`, w.nativeBuild)
	ctx.Step(`^native build is on$`, w.nativeOn)
	ctx.Step(`^the root has the system includes$`, w.systemIncludes)
	ctx.Step(`^I write the file "([^"]*)" with the bytes "([^"]*)"$`, w.writeBytes)
	ctx.Step(`^the file "([^"]*)" holds the bytes "([^"]*)"$`, w.imageIs)
	ctx.Step(`^the image "([^"]*)" matches the host assembler on "([^"]*)"$`, w.imageMatchesHost)
	ctx.Step(`^the file "([^"]*)" is (\d+) seconds old$`, w.fileAge)
	ctx.Step(`^the root has the compiler source under "([^"]*)"$`, w.miniCSource)
	ctx.Step(`^there is a file "([^"]*)"$`, w.fileExists)
	ctx.Step(`^the file "([^"]*)" contains "([^"]*)"$`, w.fileHas)
	ctx.Step(`^the file "([^"]*)" does not contain "([^"]*)"$`, w.fileLacks)
	ctx.Step(`^the file "([^"]*)" is the same as "([^"]*)"$`, w.filesEqual)
	ctx.Step(`^I write a C function of (\d+) statements to "([^"]*)"$`, w.writeBigFunction)
	ctx.Step(`^the file "([^"]*)" writes no zero page below \$C0$`, w.noLowZeroPage)
	ctx.Step(`^the directory "([^"]*)" exists$`, w.dirExists)
}

func TestFeatures(t *testing.T) {
	suite := godog.TestSuite{
		ScenarioInitializer: InitializeScenario,
		Options: &godog.Options{
			Format:   "pretty",
			Paths:    []string{"."},
			TestingT: t,
			Strict:   true,
		},
	}
	if suite.Run() != 0 {
		t.Fatal("godog failed")
	}
}
