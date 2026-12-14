package display_test

import (
	"image/color"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

func TestFormatCellsUsesPalette(t *testing.T) {
	c := new(text.Bank)
	text.InitPalette(c)
	c[0x0400] = 0x41
	c[0x0b80] = 0x17
	page := display.FormatCells(c)
	if len(page) != 24 || len(page[0]) != 80 {
		t.Fatalf("size %d x %d", len(page), len(page[0]))
	}
	cell := page[0][0]
	if cell.Ch != 'A' {
		t.Fatalf("ch %q", cell.Ch)
	}
	fg, err := text.ReadPalette(c, 1)
	if err != nil {
		t.Fatal(err)
	}
	bg, err := text.ReadPalette(c, 7)
	if err != nil {
		t.Fatal(err)
	}
	if cell.FG != fg || cell.BG != bg {
		t.Fatalf("fg %#v bg %#v", cell.FG, cell.BG)
	}
}

func TestFormatGlyphPageIgnoresColorRAM(t *testing.T) {
	c := new(text.Bank)
	c[0x0400] = 0x41
	c[0x0b80] = 0x17
	page := display.FormatGlyphPage(c)
	if strings.Contains(page, "\x1b") {
		t.Fatalf("SGR in glyph page %q", page[:32])
	}
	lines := strings.Split(page, "\n")
	if len(lines) != 24 {
		t.Fatalf("lines %d", len(lines))
	}
	if len(lines[0]) != 80 || lines[0][0] != 'A' {
		t.Fatalf("home %q", lines[0][:8])
	}
	c[0x0400] = 0x00
	page = display.FormatGlyphPage(c)
	if display.FormatGlyphPage(c)[0] != '.' {
		t.Fatalf("nul %q", page[:8])
	}
}

// bitmapPixel blends one pixel: shown palette entry s over other entry o.
func bitmapPixel(t *testing.T, s, o [4]byte, haveOther bool) [4]byte {
	t.Helper()
	tb := new(text.Bank)
	text.InitPalette(tb)
	for slot, e := range map[int][4]byte{5: s, 6: o} {
		copy(tb[text.PaletteBase+slot*text.PaletteEntryBytes:], e[:])
	}
	var shown, other [65536]byte
	shown[0], other[0] = 5, 6
	var oth *[65536]byte
	if haveOther {
		oth = &other
	}
	px := display.FormatBitmap(tb, &shown, oth).RGBAAt(0, 0)
	return [4]byte{px.R, px.G, px.B, px.A}
}

func closeTo(got, want [4]byte) bool {
	for i := range got {
		if d := int(got[i]) - int(want[i]); d < -1 || d > 1 {
			return false
		}
	}
	return true
}

func TestFormatBitmapBlendsByAlpha(t *testing.T) {
	blue := [4]byte{0, 0, 200, 255}
	cases := []struct {
		name        string
		top, bottom [4]byte
		wantNoOther bool
		want        [4]byte
	}{
		{"opaque hides the other page", [4]byte{200, 100, 0, 255}, blue, false, [4]byte{200, 100, 0, 255}},
		{"half alpha shows both", [4]byte{200, 100, 0, 128}, blue, false, [4]byte{100, 50, 100, 255}},
		{"alpha 0 shows the other page", [4]byte{200, 100, 0, 0}, blue, false, [4]byte{0, 0, 200, 255}},
		{"the other page blends over black", [4]byte{200, 100, 0, 0}, [4]byte{200, 200, 200, 128}, false, [4]byte{100, 100, 100, 255}},
		{"no other page counts as black", [4]byte{200, 100, 0, 128}, blue, true, [4]byte{100, 50, 0, 255}},
	}
	for _, c := range cases {
		if got := bitmapPixel(t, c.top, c.bottom, !c.wantNoOther); !closeTo(got, c.want) {
			t.Errorf("%s: got %v want %v", c.name, got, c.want)
		}
	}
}

func TestFormatBitmapNilShownIsBlank(t *testing.T) {
	tb := new(text.Bank)
	text.InitPalette(tb)
	if px := display.FormatBitmap(tb, nil, nil).RGBAAt(0, 0); px != (color.RGBA{}) {
		t.Fatalf("pixel %v", px)
	}
}
