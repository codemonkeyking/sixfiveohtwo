package load

import (
	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// Program is the default origin, above the aux window (ADR 0064).
const Program = 0xa000

func Source(c *cpu.CPU, source string) (uint16, error) {
	return assemble.Assemble(c, source)
}

func File(c *cpu.CPU, path string) (uint16, error) {
	return assemble.AssembleFile(c, path)
}

func Run(c *cpu.CPU, source string, addr uint16) (cpu.Result, error) {
	if _, err := Source(c, source); err != nil {
		return cpu.Result{}, err
	}
	origin := addr
	if origin == 0 {
		origin = Program
	}
	return cpu.CallFromMemory(c, origin, cpu.RunOptions{}), nil
}
