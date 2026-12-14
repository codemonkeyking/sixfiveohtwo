package display

import (
	"fmt"
	"image"
	"io"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

type Sink interface {
	Paint(page [][]Cell)
}

type BitmapSink interface {
	PaintBitmap(img *image.RGBA)
}

// Device paints the picture when a video store has made it dirty. Text is
// the text bank, Shown the hires bank on screen, and Other the hires bank
// that is not shown (blended under it by palette alpha); IsVideo says whether
// a processor store changed the picture (computer.VideoStore). Without
// IsVideo only the mode byte $28 counts.
type Device struct {
	CPU     *cpu.CPU
	Text    *text.Bank
	Shown   func() *[65536]byte
	Other   func() *[65536]byte
	IsVideo func(addr uint16) bool
	Out     io.Writer
	Sink    Sink
	dirty   bool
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

// OnStore marks the picture dirty when the store changed it.
func (d *Device) OnStore(addr uint16, _ byte) {
	if d.IsVideo != nil && d.IsVideo(addr) || addr == 0x28 {
		d.dirty = true
	}
}

// MarkDirty forces the next Flush to paint (memory-manager writes).
func (d *Device) MarkDirty() { d.dirty = true }

func (d *Device) Flush() {
	if !d.dirty || d.Text == nil {
		return
	}
	if d.CPU.Memory[0x28] == 1 {
		if d.Shown != nil {
			var other *[65536]byte
			if d.Other != nil {
				other = d.Other()
			}
			img := FormatBitmap(d.Text, d.Shown(), other)
			if bs, ok := d.Sink.(BitmapSink); ok {
				bs.PaintBitmap(img)
			}
		}
		d.dirty = false
		return
	}
	if d.Sink != nil {
		d.Sink.Paint(FormatCells(d.Text))
	} else {
		_, _ = io.WriteString(d.Out, "\x1b[H")
		_, _ = fmt.Fprintln(d.Out, FormatTextPage(d.Text))
	}
	d.dirty = false
}
