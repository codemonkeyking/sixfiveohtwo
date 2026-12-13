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

func TestGlyphStoreDirtiesAndPaints(t *testing.T) {
	c := cpu.New()
	text.InitPalette(c)
	var out bytes.Buffer
	dev := display.NewDevice(c, &out)
	cpu.Store(c, 0x0400, 'A')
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
	text.InitPalette(c)
	c.Memory[0x0b80] = 0x17
	var out bytes.Buffer
	dev := display.NewDevice(c, &out)
	sink := &recordSink{}
	dev.Sink = sink
	cpu.Store(c, 0x0400, 'A')
	dev.Flush()
	if out.Len() != 0 {
		t.Fatalf("ANSI %q", out.String())
	}
	if len(sink.pages) != 1 || sink.pages[0][0][0].Ch != 'A' {
		t.Fatalf("%v", sink.pages)
	}
	fg, _ := text.ReadPalette(c, 1)
	bg, _ := text.ReadPalette(c, 7)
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
	text.InitPalette(c)
	var out bytes.Buffer
	dev := display.NewDevice(c, &out)
	var aux [65536]byte
	dev.Aux = &aux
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
	slot, err := text.ReadPalette(c, 2)
	if err != nil {
		t.Fatal(err)
	}
	if byte(r>>8) != slot[0] || byte(g>>8) != slot[1] || byte(b>>8) != slot[2] || byte(a>>8) != slot[3] {
		t.Fatalf("pixel %d %d %d %d want %v", r>>8, g>>8, b>>8, a>>8, slot)
	}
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
	text.InitPalette(c)
	var out bytes.Buffer
	dev := display.NewDevice(c, &out)
	cpu.Store(c, 0x0000, 'Z')
	dev.Flush()
	if out.Len() != 0 {
		t.Fatalf("zero page painted %q", out.String())
	}
}
