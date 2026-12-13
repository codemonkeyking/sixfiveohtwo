package features_test

import (
	"context"
	"fmt"
	"os"
	"path/filepath"
	"strconv"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
	"github.com/cucumber/godog"
)

type world struct {
	machine *computer.Computer
	host    *monitor.Host
	out     *strings.Builder
	fileDir string
}

func (w *world) proc() *cpu.CPU {
	return w.machine.CPU
}

func (w *world) reset() error {
	if w.fileDir != "" {
		_ = os.RemoveAll(w.fileDir)
		w.fileDir = ""
	}
	machine, err := computer.New()
	if err != nil {
		return err
	}
	w.machine = machine
	w.out = &strings.Builder{}
	w.host = nil
	return nil
}

func (w *world) ensureHost() {
	if w.host == nil {
		w.host = monitor.Attach(w.proc(), w.out)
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
	if strings.Contains(got, text) {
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
	return nil
}

func (w *world) writeHex(hex, name string) error {
	bytes, err := cpu.ParseHexBytes(hex)
	if err != nil {
		return err
	}
	return os.WriteFile(filepath.Join(w.fileDir, name), bytes, 0o644)
}

func (w *world) save(rng, name string) error {
	w.ensureHost()
	w.host.Type("S " + rng + " " + filepath.Join(w.fileDir, name))
	return nil
}

func (w *world) load(addr, name string) error {
	w.ensureHost()
	w.host.Type("L " + addr + " " + filepath.Join(w.fileDir, name))
	return nil
}

func (w *world) fileHolds(name, hex string) error {
	want, err := cpu.ParseHexBytes(hex)
	if err != nil {
		return err
	}
	got, err := os.ReadFile(filepath.Join(w.fileDir, name))
	if err != nil {
		return err
	}
	if string(got) != string(want) {
		return fmt.Errorf("%s = %x want %x", name, got, want)
	}
	return nil
}

func InitializeScenario(ctx *godog.ScenarioContext) {
	w := &world{}
	ctx.Before(func(ctx context.Context, sc *godog.Scenario) (context.Context, error) {
		return ctx, w.reset()
	})
	ctx.After(func(ctx context.Context, sc *godog.Scenario, err error) (context.Context, error) {
		if w.fileDir != "" {
			_ = os.RemoveAll(w.fileDir)
		}
		return ctx, nil
	})
	ctx.Step(`^a reset processor$`, w.reset)
	ctx.Step(`^I poke \$([0-9A-Fa-f]{2}) into memory \$([0-9A-Fa-f]{4})$`, w.poke)
	ctx.Step(`^I execute the hex bytes "([^"]*)"$`, w.executeHex)
	ctx.Step(`^the accumulator is \$([0-9A-Fa-f]{2})$`, w.accIs)
	ctx.Step(`^X is \$([0-9A-Fa-f]{2})$`, w.xIs)
	ctx.Step(`^Y is \$([0-9A-Fa-f]{2})$`, w.yIs)
	ctx.Step(`^memory \$([0-9A-Fa-f]{4}) is \$([0-9A-Fa-f]{2})$`, w.memIs)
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
	ctx.Step(`^I write hex "([^"]*)" to "([^"]*)"$`, w.writeHex)
	ctx.Step(`^I save "([^"]*)" to "([^"]*)"$`, w.save)
	ctx.Step(`^I load "([^"]*)" from "([^"]*)"$`, w.load)
	ctx.Step(`^the file "([^"]*)" holds hex "([^"]*)"$`, w.fileHolds)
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
