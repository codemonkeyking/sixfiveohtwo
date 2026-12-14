package display

import (
	"fmt"
	"image"
	"image/color"
	"io"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
	"github.com/codemonkeyking/sixfiveohtwo/internal/video"
)

type Cell struct {
	Ch byte
	FG [4]byte
	BG [4]byte
}

func glyphChar(b byte) byte {
	if b >= 0x20 && b <= 0x7e {
		return b
	}
	return '.'
}

func sgrRgba(fg, bg [4]byte) string {
	return fmt.Sprintf("\x1b[38;2;%d;%d;%d;48;2;%d;%d;%dm", fg[0], fg[1], fg[2], bg[0], bg[1], bg[2])
}

func ClearTerminal(out io.Writer) {
	_, _ = io.WriteString(out, "\x1b[2J\x1b[H")
}

func FormatCells(b *text.Bank) [][]Cell {
	page := make([][]Cell, text.TextRows)
	for row := 0; row < text.TextRows; row++ {
		page[row] = make([]Cell, text.TextColumns)
		for col := 0; col < text.TextColumns; col++ {
			index := row*text.TextColumns + col
			packed := b[text.ColorBase+index]
			fg, _ := text.ReadPalette(b, int(packed>>4)&0x0f)
			bg, _ := text.ReadPalette(b, int(packed)&0x0f)
			page[row][col] = Cell{
				Ch: glyphChar(b[text.TextBase+index]),
				FG: fg,
				BG: bg,
			}
		}
	}
	return page
}

func FormatGlyphPage(b *text.Bank) string {
	var lines []string
	for row := 0; row < text.TextRows; row++ {
		var line strings.Builder
		line.Grow(text.TextColumns)
		for col := 0; col < text.TextColumns; col++ {
			index := row*text.TextColumns + col
			line.WriteByte(glyphChar(b[text.TextBase+index]))
		}
		lines = append(lines, line.String())
	}
	return strings.Join(lines, "\n")
}

func FormatTextPage(b *text.Bank) string {
	var lines []string
	for row := 0; row < text.TextRows; row++ {
		var line strings.Builder
		for col := 0; col < text.TextColumns; col++ {
			index := row*text.TextColumns + col
			glyph := b[text.TextBase+index]
			color := b[text.ColorBase+index]
			fg, _ := text.ReadPalette(b, int(color>>4)&0x0f)
			bg, _ := text.ReadPalette(b, int(color)&0x0f)
			line.WriteString(sgrRgba(fg, bg))
			line.WriteByte(glyphChar(glyph))
		}
		line.WriteString("\x1b[0m")
		lines = append(lines, line.String())
	}
	return strings.Join(lines, "\n")
}

// FormatBitmap rasterizes the shown hires bank through the text bank's
// palette, blended over the other hires bank by palette alpha (ADR 0070).
// The other bank is first composited over opaque black with its own alpha,
// then the shown bank over that: per channel (top·a + under·(255−a) + 127)
// / 255. The result is always opaque, and an alpha of 255 shows the shown
// pixel unchanged. A nil other bank counts as black.
func FormatBitmap(b *text.Bank, shown, other *[65536]byte) *image.RGBA {
	img := image.NewRGBA(image.Rect(0, 0, video.Width, video.Height))
	if shown == nil {
		return img
	}
	for y := 0; y < video.Height; y++ {
		for x := 0; x < video.Width; x++ {
			at := y*video.Width + x
			top := text.PaletteBase + int(shown[at])*text.PaletteEntryBytes
			a := int(b[top+3])
			if a == 255 {
				img.SetRGBA(x, y, color.RGBA{R: b[top], G: b[top+1], B: b[top+2], A: 255})
				continue
			}
			var under [3]int
			if other != nil {
				low := text.PaletteBase + int(other[at])*text.PaletteEntryBytes
				la := int(b[low+3])
				for c := range under {
					under[c] = (int(b[low+c])*la + 127) / 255
				}
			}
			var out [3]byte
			for c := range out {
				out[c] = byte((int(b[top+c])*a + under[c]*(255-a) + 127) / 255)
			}
			img.SetRGBA(x, y, color.RGBA{R: out[0], G: out[1], B: out[2], A: 255})
		}
	}
	return img
}
