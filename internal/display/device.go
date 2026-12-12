package display

import (
	"fmt"
	"image"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
)

type Sink interface {
	Paint(page [][]Cell)
}

type BitmapSink interface {
	PaintBitmap(img *image.RGBA)
}

type Device struct {
	CPU   *cpu.CPU
	Aux   *[65536]byte
	Out   io.Writer
	Sink  Sink
	dirty bool
}

func NewDevice(c *cpu.CPU, out io.Writer) *Device {
	d := &Device{CPU: c, Out: out}
	prev := c.OnStore
	c.OnStore = func(addr uint16, value byte) {
		if prev != nil {
			prev(addr, value)
		}
		d.OnStore(addr, value)
	}
	return d
}

func mapped(addr uint16) bool {
	if addr >= text.TextBase && addr < text.TextBase+uint16(text.TextCells) {
		return true
	}
	if addr >= text.ColorBase && addr < text.ColorBase+uint16(text.TextCells) {
		return true
	}
	if addr >= text.PaletteBase && addr < text.PaletteBase+uint16(text.PaletteBytes) {
		return true
	}
	if addr == 0x28 {
		return true
	}
	if addr >= video.WindowBase && addr <= video.WindowLast {
		return true
	}
	return false
}

func (d *Device) OnStore(addr uint16, _ byte) {
	if mapped(addr) {
		d.dirty = true
	}
}

func (d *Device) Flush() {
	if !d.dirty {
		return
	}
	if d.CPU.Memory[0x28] == 1 {
		if d.Aux != nil {
			img := FormatBitmap(d.CPU, d.Aux)
			if bs, ok := d.Sink.(BitmapSink); ok {
				bs.PaintBitmap(img)
			}
		}
		d.dirty = false
		return
	}
	if d.Sink != nil {
		d.Sink.Paint(FormatCells(d.CPU))
	} else {
		_, _ = io.WriteString(d.Out, "\x1b[H")
		_, _ = fmt.Fprintln(d.Out, FormatTextPage(d.CPU))
	}
	d.dirty = false
}
