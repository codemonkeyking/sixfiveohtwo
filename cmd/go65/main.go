package main

import (
	"fmt"
	"io"
	"os"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/monitor"
)

var (
	stdin     io.Reader = os.Stdin
	stdout    io.Writer = os.Stdout
	stderr    io.Writer = os.Stderr
	fatalExit           = os.Exit
	statStdin           = func() (os.FileInfo, error) { return os.Stdin.Stat() }
)

var newComputer = computer.New

func start(in io.Reader, out io.Writer, tty bool) error {
	machine, err := newComputer()
	if err != nil {
		return err
	}
	if tty {
		fmt.Fprintln(out, "6502 monitor")
	}
	machine.CPU.PC = 0xf000
	monitor.Start(machine.CPU, in, out)
	return nil
}

func runApp() error {
	fi, err := statStdin()
	tty := err == nil && fi != nil && fi.Mode()&os.ModeCharDevice != 0
	return start(stdin, stdout, tty)
}

func main() {
	if err := runApp(); err != nil {
		fmt.Fprintln(stderr, err)
		fatalExit(1)
	}
}
