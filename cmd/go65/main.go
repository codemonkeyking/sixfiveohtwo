package main

import (
	"errors"
	"flag"
	"fmt"
	"io"
	"os"
	"time"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/load"
	"github.com/codemonkeyking/sixfiveohtwo/internal/monitor"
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

var startSession = func(c *cpu.CPU, in io.Reader, out io.Writer) {
	monitor.Start(c, in, out)
}

var framePause = func() { time.Sleep(50 * time.Millisecond) }

func showPage(c *cpu.CPU, out io.Writer) {
	display.ClearTerminal(out)
	_, _ = fmt.Fprintln(out, display.FormatTextPage(c))
}

func parseArgs(args []string, out io.Writer) (files []string, help bool, err error) {
	fs := flag.NewFlagSet("go65", flag.ContinueOnError)
	fs.SetOutput(out)
	fs.Usage = func() {
		fmt.Fprint(out, "Usage: go65 [file.asm ...]\n")
		fmt.Fprint(out, "Assemble and run .asm files, then enter the monitor.\n")
	}
	if err := fs.Parse(args); err != nil {
		if errors.Is(err, flag.ErrHelp) {
			return nil, true, nil
		}
		return nil, false, err
	}
	return fs.Args(), false, nil
}

func start(in io.Reader, out io.Writer, tty bool) error {
	return startWithFiles(in, out, tty, nil)
}

func startWithFiles(in io.Reader, out io.Writer, tty bool, files []string) error {
	machine, err := newComputer()
	if err != nil {
		return err
	}
	if len(files) > 0 {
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
		hosted := computer.HostedOptions{}
		result := computer.CallFromMemory(machine.CPU, origin, hosted)
		for {
			if tty {
				showPage(machine.CPU, out)
			}
			if result.Stop == "rts" || result.Stop == "unknown" || result.Stop == "pause" {
				break
			}
			if result.Stop != "brk" {
				return fmt.Errorf("program stopped: %s", result.Stop)
			}
			if tty {
				framePause()
			}
			result = computer.RunHosted(machine.CPU, 0, hosted)
		}
	} else {
		machine.CPU.PC = 0xf000
	}
	if tty {
		fmt.Fprintln(out, "6502 monitor")
	}
	startSession(machine.CPU, in, out)
	return nil
}

func run(args []string) error {
	files, help, err := parseArgs(args, stdout)
	if err != nil {
		return err
	}
	if help {
		return nil
	}
	fi, err := statStdin()
	tty := err == nil && fi != nil && fi.Mode()&os.ModeCharDevice != 0
	return startWithFiles(stdin, stdout, tty, files)
}

func runApp() error {
	return run(getArgs())
}

func main() {
	if err := runApp(); err != nil {
		fmt.Fprintln(stderr, err)
		fatalExit(1)
	}
}
