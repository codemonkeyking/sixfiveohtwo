package display

import (
	"image"
	"image/color"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
)

// Snapshot sizes (ADR 0084): each text cell is the 8×8 font with its rows
// doubled, and each bitmap pixel is doubled both ways.
const (
	cellWidth  = 8
	cellHeight = 16

	TextSnapshotWidth    = text.TextColumns * cellWidth
	TextSnapshotHeight   = text.TextRows * cellHeight
	BitmapSnapshotWidth  = video.Width * 2
	BitmapSnapshotHeight = video.Height * 2
)

// Snapshot draws the screen as an image without a window: the shown hires
// bank when mode is video.ModeBitmap, else the text page.
func Snapshot(mode byte, b *text.Bank, shown, other *[65536]byte) *image.RGBA {
	if mode == video.ModeBitmap {
		return double(FormatBitmap(b, shown, other))
	}
	img := image.NewRGBA(image.Rect(0, 0, TextSnapshotWidth, TextSnapshotHeight))
	for row, cells := range FormatCells(b) {
		for col, cell := range cells {
			fg, bg := opaque(cell.FG), opaque(cell.BG)
			rows := text.Glyph(cell.Ch)
			for y := 0; y < cellHeight; y++ {
				bits := rows[y/2]
				for x := 0; x < cellWidth; x++ {
					c := bg
					if bits&(0x80>>x) != 0 {
						c = fg
					}
					img.SetRGBA(col*cellWidth+x, row*cellHeight+y, c)
				}
			}
		}
	}
	return img
}

// opaque draws a palette color as the window does: alpha 0 is opaque.
func opaque(c [4]byte) color.RGBA {
	n := color.NRGBA{R: c[0], G: c[1], B: c[2], A: c[3]}
	if n.A == 0 {
		n.A = 255
	}
	return color.RGBAModel.Convert(n).(color.RGBA)
}

func double(src *image.RGBA) *image.RGBA {
	size := src.Bounds().Size()
	img := image.NewRGBA(image.Rect(0, 0, size.X*2, size.Y*2))
	for y := 0; y < size.Y*2; y++ {
		for x := 0; x < size.X*2; x++ {
			img.SetRGBA(x, y, src.RGBAAt(x/2, y/2))
		}
	}
	return img
}

// FormatPlainPage is the text page with no escape sequences: glyph $00 is a
// space, other non-printable bytes are '.', and trailing spaces are dropped.
func FormatPlainPage(b *text.Bank) string {
	lines := make([]string, text.TextRows)
	for row := range lines {
		var line strings.Builder
		for col := 0; col < text.TextColumns; col++ {
			glyph := b[text.TextBase+row*text.TextColumns+col]
			if glyph == 0 {
				glyph = ' '
			}
			line.WriteByte(glyphChar(glyph))
		}
		lines[row] = strings.TrimRight(line.String(), " ")
	}
	return strings.Join(lines, "\n")
}
