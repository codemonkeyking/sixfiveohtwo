package keyboard

import (
	"bufio"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/computer"
	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

type Source interface {
	Read() (byte, bool)
}

type Tryer interface {
	TryRead() (b byte, ready bool, halt bool)
}

type Device struct {
	CPU *cpu.CPU
	in  *bufio.Reader
	src Source
}

func NewDevice(c *cpu.CPU, in io.Reader) *Device {
	d := &Device{CPU: c}
	if in != nil {
		d.in = bufio.NewReader(in)
	}
	return d
}

func (d *Device) SetSource(src Source) {
	d.src = src
}

func (d *Device) Read() (byte, bool) {
	if d.in == nil {
		return 0, false
	}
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
	if d.src == nil {
		return d.fillByte(d.Read())
	}
	srcCh := make(chan struct {
		b  byte
		ok bool
	}, 1)
	go func() {
		b, ok := d.src.Read()
		srcCh <- struct {
			b  byte
			ok bool
		}{b, ok}
	}()
	if d.in == nil {
		r := <-srcCh
		return d.fillWindow(r.b, r.ok)
	}
	readCh := make(chan struct {
		b  byte
		ok bool
	}, 1)
	go func() {
		b, ok := d.Read()
		readCh <- struct {
			b  byte
			ok bool
		}{b, ok}
	}()
	for {
		select {
		case r := <-srcCh:
			return d.fillWindow(r.b, r.ok)
		case r := <-readCh:
			if !r.ok {
				readCh = nil
				continue
			}
			return d.fillByte(r.b, true)
		}
	}
}

func (d *Device) TryFill() (ok bool, halt bool) {
	t, has := d.src.(Tryer)
	if !has {
		return false, false
	}
	b, ready, closed := t.TryRead()
	if closed || b == 3 {
		return false, true
	}
	if !ready {
		return false, false
	}
	return d.fillWindow(b, true), false
}

func (d *Device) fillWindow(b byte, ok bool) bool {
	if !ok || b == 3 {
		return false
	}
	return d.fillByte(b, true)
}

func (d *Device) fillByte(b byte, ok bool) bool {
	if !ok {
		return false
	}
	return computer.FillKey(d.CPU, func() (byte, bool) {
		return b, true
	})
}
