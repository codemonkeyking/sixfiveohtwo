package keyboard

import (
	"bufio"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

type Device struct {
	CPU *cpu.CPU
	in  *bufio.Reader
}

func NewDevice(c *cpu.CPU, in io.Reader) *Device {
	return &Device{CPU: c, in: bufio.NewReader(in)}
}

func (d *Device) Read() (byte, bool) {
	for {
		b, err := d.in.ReadByte()
		if err != nil {
			return 0, false
		}
		if b == '\n' || b == '\r' {
			continue
		}
		if b == 3 {
			return 0, false
		}
		return b, true
	}
}

func (d *Device) Fill() bool {
	key, ok := d.Read()
	if !ok {
		return false
	}
	return computer.FillKey(d.CPU, func() (byte, bool) {
		return key, true
	})
}
