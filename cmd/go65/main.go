package main

import (
	"errors"
	"flag"
	"fmt"
	"io"
	"os"

	"github.com/codemonkeyking/sixfiveohtwo/internal/clock"
	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/keyboard"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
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

var rawStdin = tty.Raw

var startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
	monitor.Start(c, in, out)
}

func parseArgs(args []string, out io.Writer) (files []string, hz int, help bool, err error) {
	fs := flag.NewFlagSet("go65", flag.ContinueOnError)
	fs.SetOutput(out)
	hzFlag := fs.Int("hz", 0, "CPU clock Hertz (default 1023000)")
	fs.Usage = func() {
		_, _ = fmt.Fprint(out, "Usage: go65 [-hz n] [file.asm ...]\n")
		_, _ = fmt.Fprint(out, "Assemble and run .asm files, then exit. With no files, enter the monitor.\n")
		fs.PrintDefaults()
	}
	if err := fs.Parse(args); err != nil {
		if errors.Is(err, flag.ErrHelp) {
			return nil, 0, true, nil
		}
		return nil, 0, false, err
	}
	return fs.Args(), *hzFlag, false, nil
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
	if tty {
		screen = display.NewDevice(machine.CPU, out)
	}
	if len(files) > 0 {
		if tty {
			restore := rawStdin(in)
			defer restore()
		}
		var origin uint16
		for i, path := range files {
			fileOrigin, err := load.File(machine.CPU, path)
			if err != nil {
				return err
			}
			if i == 0 {
				origin = fileOrigin
			}
		}
		keys := keyboard.NewDevice(machine.CPU, in)
		hosted := computer.HostedOptions{}
		clk.Start(machine.CPU.Cycles)
		result := computer.CallFromMemory(machine.CPU, origin, hosted)
		for {
			clk.Sync(machine.CPU.Cycles)
			if screen != nil {
				screen.Flush()
			}
			switch result.Stop {
			case "rts", "unknown":
				return nil
			case "pause":
				if machine.CPU.PC != computer.RDKEY {
					return fmt.Errorf("program stopped: pause")
				}
				if !keys.Fill() {
					return nil
				}
				result = computer.RunHosted(machine.CPU, 0, hosted)
			case "brk":
				result = computer.RunHosted(machine.CPU, 0, hosted)
			default:
				return fmt.Errorf("program stopped: %s", result.Stop)
			}
		}
	}
	machine.CPU.PC = 0xf000
	if tty {
		_, _ = fmt.Fprintln(out, "6502 monitor")
	}
	startSession(machine.CPU, in, out)
	return nil
}

func run(args []string) error {
	files, hz, help, err := parseArgs(args, stdout)
	if err != nil {
		return err
	}
	if help {
		return nil
	}
	fi, err := statStdin()
	tty := err == nil && fi != nil && fi.Mode()&os.ModeCharDevice != 0
	return startWithFiles(stdin, stdout, tty, files, hz)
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
