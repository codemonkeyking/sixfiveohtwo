package display

import (
	"image/color"
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
)

func paletteColor(t *testing.T, b *text.Bank, i int) color.RGBA {
	t.Helper()
	c, err := text.ReadPalette(b, i)
	if err != nil {
		t.Fatal(err)
	}
	return color.RGBA{R: c[0], G: c[1], B: c[2], A: 255}
}

func TestSnapshotTextUsesCellColors(t *testing.T) {
	b := new(text.Bank)
	text.InitPalette(b)
	b[text.TextBase] = 'A'
	b[text.ColorBase] = 0x17
	img := Snapshot(video.ModeText, b, nil, nil)
	if img.Bounds().Dx() != 640 || img.Bounds().Dy() != 384 {
		t.Fatalf("size %v", img.Bounds())
	}
	fg, bg := paletteColor(t, b, 1), paletteColor(t, b, 7)
	rows := text.Glyph('A')
	inked := 0
	for y := 0; y < 16; y++ {
		for x := 0; x < 8; x++ {
			want := bg
			if rows[y/2]&(0x80>>x) != 0 {
				want = fg
				inked++
			}
			if got := img.RGBAAt(x, y); got != want {
				t.Fatalf("(%d,%d) %v want %v", x, y, got, want)
			}
		}
	}
	if inked == 0 {
		t.Fatal("A drew no ink")
	}
}

func TestSnapshotAlphaZeroIsOpaqueAndNonPrintableIsDot(t *testing.T) {
	b := new(text.Bank)
	text.InitPalette(b)
	b[text.PaletteBase+1*text.PaletteEntryBytes+3] = 0
	b[text.TextBase] = 0x01
	b[text.ColorBase] = 0x10
	img := Snapshot(video.ModeText, b, nil, nil)
	fg := paletteColor(t, b, 1)
	dot := text.Glyph('.')
	for y := 0; y < 16; y++ {
		for x := 0; x < 8; x++ {
			if (img.RGBAAt(x, y) == fg) != (dot[y/2]&(0x80>>x) != 0) {
				t.Fatalf("(%d,%d) %v", x, y, img.RGBAAt(x, y))
			}
		}
	}
}

func TestSnapshotBitmapIsDoubled(t *testing.T) {
	b := new(text.Bank)
	text.InitPalette(b)
	shown := new([65536]byte)
	shown[0] = 2
	img := Snapshot(video.ModeBitmap, b, shown, nil)
	if img.Bounds().Dx() != 640 || img.Bounds().Dy() != 400 {
		t.Fatalf("size %v", img.Bounds())
	}
	want := paletteColor(t, b, 2)
	for _, p := range [][2]int{{0, 0}, {1, 0}, {0, 1}, {1, 1}} {
		if got := img.RGBAAt(p[0], p[1]); got != want {
			t.Fatalf("%v %v", p, got)
		}
	}
	if img.RGBAAt(2, 0) == want {
		t.Fatal("pixel spilled")
	}
}

func TestFormatPlainPage(t *testing.T) {
	b := new(text.Bank)
	copy(b[text.TextBase:], "hi \x00x\x01  ")
	got := FormatPlainPage(b)
	lines := strings.Split(got, "\n")
	if len(lines) != text.TextRows || lines[0] != "hi  x." || lines[1] != "" || strings.Contains(got, "\x1b") {
		t.Fatalf("%d %q", len(lines), lines[0])
	}
}
