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

	srcWait, inWait pending // reads in flight (Fill with both sources)
	inDone          bool    // stdin reached its end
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

// pending is one read that has been started and not yet delivered.
type pending chan struct {
	b  byte
	ok bool
}

// begin starts read unless one is already in flight, so a read that lost a
// race keeps running and its key is delivered by a later Fill, not dropped.
func begin(p *pending, read func() (byte, bool)) {
	if *p != nil {
		return
	}
	ch := make(pending, 1)
	*p = ch
	go func() {
		b, ok := read()
		ch <- struct {
			b  byte
			ok bool
		}{b, ok}
	}()
}

func (d *Device) Fill() bool {
	if d.src == nil {
		return d.fillByte(d.Read())
	}
	if d.in == nil || d.inDone {
		// One source: read it in place, no goroutine to leave behind. A
		// window read is never in flight here: Fill only sets inDone while
		// it waits for that read, and returns once it arrives.
		return d.fillWindow(d.src.Read())
	}
	begin(&d.srcWait, d.src.Read)
	begin(&d.inWait, d.Read)
	for {
		select {
		case r := <-d.srcWait:
			d.srcWait = nil
			return d.fillWindow(r.b, r.ok)
		case r := <-d.inWait:
			d.inWait = nil
			if !r.ok {
				d.inDone = true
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
