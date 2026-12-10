package main

import (
	"bufio"
	"embed"
	"fmt"
	"io"
	"os"
	"time"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/load"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/tty"
)

//go:embed lorem.asm scroll.asm rscroll.asm hello.asm ttt.asm
var programs embed.FS

func main() {
	if err := run(os.Args[1:], os.Stdin, os.Stdout); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}

func run(args []string, in io.Reader, out io.Writer) error {
	if len(args) != 1 {
		return fmt.Errorf("usage: go run ./examples lorem|scroll|rscroll|hello|ttt")
	}
	name := args[0]
	source, err := programs.ReadFile(name + ".asm")
	if err != nil {
		return fmt.Errorf("unknown example %q", name)
	}
	machine, err := computer.New()
	if err != nil {
		return err
	}
	if err := load.Source(machine.CPU, string(source)); err != nil {
		return err
	}
	switch name {
	case "lorem":
		cpu.CallFromMemory(machine.CPU, load.Program, cpu.RunOptions{})
		_, err := fmt.Fprintln(out, display.FormatTextPage(machine.CPU))
		return err
	case "ttt":
		return playTtt(machine.CPU, in, out)
	default:
		return playFrames(machine.CPU, out, 50*time.Millisecond)
	}
}

func show(c *cpu.CPU, out io.Writer) {
	display.ClearTerminal(out)
	_, _ = fmt.Fprintln(out, display.FormatTextPage(c))
}

func playFrames(c *cpu.CPU, out io.Writer, frame time.Duration) error {
	result := cpu.CallFromMemory(c, load.Program, cpu.RunOptions{})
	for {
		show(c, out)
		if result.Stop == "rts" {
			return nil
		}
		if result.Stop != "brk" {
			return fmt.Errorf("scroll demo stopped: %s", result.Stop)
		}
		time.Sleep(frame)
		result = cpu.RunFromMemory(c, 0, cpu.RunOptions{})
	}
}

func readHostKey(keys *bufio.Reader) (byte, bool) {
	for {
		b, err := keys.ReadByte()
		if err != nil {
			return 0, false
		}
		if b == '\n' || b == '\r' {
			continue
		}
		return b, true
	}
}

func playTtt(c *cpu.CPU, in io.Reader, out io.Writer) error {
	restore := tty.Raw(in)
	defer restore()
	resume := c.PC
	result := computer.CallFromMemory(c, load.Program, computer.HostedOptions{})
	keys := bufio.NewReader(in)
	for result.Stop == "pause" {
		show(c, out)
		key, ok := readHostKey(keys)
		if !ok || key == 3 {
			return nil
		}
		pending := key
		used := false
		result = computer.RunHosted(c, resume, computer.HostedOptions{
			ReadKey: func() (byte, bool) {
				if used {
					return 0, false
				}
				used = true
				return pending, true
			},
		})
	}
	show(c, out)
	return nil
}
