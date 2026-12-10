package load

import (
	"os"

	"github.com/codemonkeyking/sixfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const Program = 0x0c00

func Source(c *cpu.CPU, source string) (uint16, error) {
	return assemble.Assemble(c, source)
}

func File(c *cpu.CPU, path string) (uint16, error) {
	body, err := os.ReadFile(path)
	if err != nil {
		return 0, err
	}
	return Source(c, string(body))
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
