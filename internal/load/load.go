package load

import (
	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

// Program is the default origin, just above the OS buffers (ADR 0067).
const Program = 0x0800

func Source(c *cpu.CPU, source string) (uint16, error) {
	return assemble.Assemble(c, source)
}

func File(c *cpu.CPU, path string) (uint16, error) {
	return assemble.AssembleFile(c, path)
}

func Run(c *cpu.CPU, source string, addr uint16) (cpu.Result, error) {
	origin, err := Source(c, source)
	if err != nil {
		return cpu.Result{}, err
	}
	if addr != 0 {
		origin = addr
	}
	return cpu.CallFromMemory(c, origin, cpu.RunOptions{}), nil
}
