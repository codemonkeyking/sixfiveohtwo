package load

import (
	"os"

	"github.com/codemonkeyking/sixtyfiveohtwo/internal/assemble"
	"github.com/codemonkeyking/sixtyfiveohtwo/internal/cpu"
)

const Program = 0x0c00

func Source(c *cpu.CPU, source string) error {
	return assemble.Assemble(c, source)
}

func File(c *cpu.CPU, path string) error {
	body, err := os.ReadFile(path)
	if err != nil {
		return err
	}
	return Source(c, string(body))
}

func Run(c *cpu.CPU, source string, addr uint16) (cpu.Result, error) {
	if err := Source(c, source); err != nil {
		return cpu.Result{}, err
	}
	origin := addr
	if origin == 0 {
		origin = Program
	}
	return cpu.CallFromMemory(c, origin, cpu.RunOptions{}), nil
}
