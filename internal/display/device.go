package display

import (
	"fmt"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

const paletteBytes = 64

type Sink interface {
	Paint(page string)
}

type Device struct {
	CPU   *cpu.CPU
	Out   io.Writer
	Sink  Sink
	dirty bool
}

func NewDevice(c *cpu.CPU, out io.Writer) *Device {
	d := &Device{CPU: c, Out: out}
	c.OnStore = d.OnStore
	return d
}

func mapped(addr uint16) bool {
	if addr >= text.TextBase && addr < text.TextBase+uint16(text.TextCells) {
		return true
	}
	if addr >= text.ColorBase && addr < text.ColorBase+uint16(text.TextCells) {
		return true
	}
	if addr >= text.PaletteBase && addr < text.PaletteBase+paletteBytes {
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
	if d.Sink != nil {
		d.Sink.Paint(FormatGlyphPage(d.CPU))
	} else {
		_, _ = io.WriteString(d.Out, "\x1b[H")
		_, _ = fmt.Fprintln(d.Out, FormatTextPage(d.CPU))
	}
	d.dirty = false
}
