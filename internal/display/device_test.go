package display_test

import (
	"bytes"
	"image"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

// newDevice attaches a device whose video stores are the ones in want.
func newDevice(c *cpu.CPU, out *bytes.Buffer, tb *text.Bank, want ...uint16) *display.Device {
	dev := display.NewDevice(c, out)
	dev.Text = tb
	dev.IsVideo = func(addr uint16) bool {
		for _, w := range want {
			if addr == w {
				return true
			}
		}
		return false
	}
	return dev
}

func TestGlyphStoreDirtiesAndPaints(t *testing.T) {
	c := cpu.New()
	tb := new(text.Bank)
	text.InitPalette(tb)
	var out bytes.Buffer
	dev := newDevice(c, &out, tb, 0x2400)
	tb[0x0400] = 'A'
	cpu.Store(c, 0x2400, 'A')
	dev.Flush()
	got := out.String()
	if !strings.Contains(got, "\x1b[H") || !strings.Contains(got, "A") {
		t.Fatalf("%q", got)
	}
	if strings.Contains(got, "\x1b[2J") {
		t.Fatalf("erase-display %q", got)
	}
	out.Reset()
	dev.Flush()
	if out.Len() != 0 {
		t.Fatalf("second flush %q", out.String())
	}
}

type recordSink struct {
	pages [][][]display.Cell
}

func (r *recordSink) Paint(page [][]display.Cell) {
	r.pages = append(r.pages, page)
}

func TestFlushPaintsSinkWithoutCSI(t *testing.T) {
	c := cpu.New()
	tb := new(text.Bank)
	text.InitPalette(tb)
	tb[0x0b80] = 0x17
	tb[0x0400] = 'A'
	var out bytes.Buffer
	dev := newDevice(c, &out, tb)
	sink := &recordSink{}
	dev.Sink = sink
	dev.MarkDirty()
	dev.Flush()
	if out.Len() != 0 {
		t.Fatalf("ANSI %q", out.String())
	}
	if len(sink.pages) != 1 || sink.pages[0][0][0].Ch != 'A' {
		t.Fatalf("%v", sink.pages)
	}
	fg, _ := text.ReadPalette(tb, 1)
	bg, _ := text.ReadPalette(tb, 7)
	if sink.pages[0][0][0].FG != fg || sink.pages[0][0][0].BG != bg {
		t.Fatalf("colors %#v", sink.pages[0][0][0])
	}
	dev.Flush()
	if len(sink.pages) != 1 {
		t.Fatalf("second flush %d", len(sink.pages))
	}
}

func TestBitmapStoreDirties(t *testing.T) {
	c := cpu.New()
	tb := new(text.Bank)
	text.InitPalette(tb)
	var out bytes.Buffer
	dev := newDevice(c, &out, tb, 0x2000)
	var aux [65536]byte
	dev.Shown = func() *[65536]byte { return &aux }
	sink := &recordBitmap{}
	dev.Sink = sink
	c.Memory[0x28] = 1
	aux[0] = 0x02
	cpu.Store(c, 0x2000, 0x02)
	dev.Flush()
	if len(sink.imgs) != 1 {
		t.Fatalf("paints %d", len(sink.imgs))
	}
	r, g, b, a := sink.imgs[0].At(0, 0).RGBA()
	slot, err := text.ReadPalette(tb, 2)
	if err != nil {
		t.Fatal(err)
	}
	if byte(r>>8) != slot[0] || byte(g>>8) != slot[1] || byte(b>>8) != slot[2] || byte(a>>8) != slot[3] {
		t.Fatalf("pixel %d %d %d %d want %v", r>>8, g>>8, b>>8, a>>8, slot)
	}
}

func TestFlushBlendsTheOtherPage(t *testing.T) {
	c := cpu.New()
	tb := new(text.Bank)
	text.InitPalette(tb)
	set := func(slot int, r, g, b, a byte) {
		base := text.PaletteBase + slot*text.PaletteEntryBytes
		tb[base], tb[base+1], tb[base+2], tb[base+3] = r, g, b, a
	}
	set(5, 200, 100, 0, 128)
	set(6, 0, 0, 200, 255)
	var out bytes.Buffer
	dev := newDevice(c, &out, tb, 0x2000)
	var shown, other [65536]byte
	shown[0], other[0] = 5, 6
	dev.Shown = func() *[65536]byte { return &shown }
	dev.Other = func() *[65536]byte { return &other }
	sink := &recordBitmap{}
	dev.Sink = sink
	c.Memory[0x28] = 1
	cpu.Store(c, 0x2000, 0x05)
	dev.Flush()
	if len(sink.imgs) != 1 {
		t.Fatalf("paints %d", len(sink.imgs))
	}
	if got := sink.imgs[0].RGBAAt(0, 0); got.A != 255 || near(got.R, 100) || near(got.G, 50) || near(got.B, 100) {
		t.Fatalf("blend %v", got)
	}
}

// near reports whether v is more than 1 away from want.
func near(v byte, want int) bool {
	d := int(v) - want
	return d < -1 || d > 1
}

type recordBitmap struct {
	imgs []*image.RGBA
}

func (r *recordBitmap) Paint(page [][]display.Cell) {}

func (r *recordBitmap) PaintBitmap(img *image.RGBA) {
	r.imgs = append(r.imgs, img)
}

func TestZeroPageDoesNotDirty(t *testing.T) {
	c := cpu.New()
	tb := new(text.Bank)
	text.InitPalette(tb)
	var out bytes.Buffer
	dev := newDevice(c, &out, tb)
	cpu.Store(c, 0x0000, 'Z')
	cpu.Store(c, 0x0400, 'Z')
	dev.Flush()
	if out.Len() != 0 {
		t.Fatalf("zero page painted %q", out.String())
	}
}

func TestFlushWithoutTextBankPaintsNothing(t *testing.T) {
	c := cpu.New()
	var out bytes.Buffer
	dev := display.NewDevice(c, &out)
	cpu.Store(c, 0x28, 0)
	dev.Flush()
	if out.Len() != 0 {
		t.Fatalf("%q", out.String())
	}
}
