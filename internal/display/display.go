package display

import (
	"fmt"
	"image"
	"image/color"
	"io"
	"strings"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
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

func FormatCells(c *cpu.CPU) [][]Cell {
	page := make([][]Cell, text.TextRows)
	for row := 0; row < text.TextRows; row++ {
		page[row] = make([]Cell, text.TextColumns)
		for col := 0; col < text.TextColumns; col++ {
			index := row*text.TextColumns + col
			packed := c.Memory[text.ColorBase+index]
			fg, _ := text.ReadPalette(c, int(packed>>4)&0x0f)
			bg, _ := text.ReadPalette(c, int(packed)&0x0f)
			page[row][col] = Cell{
				Ch: glyphChar(c.Memory[text.TextBase+index]),
				FG: fg,
				BG: bg,
			}
		}
	}
	return page
}

func FormatGlyphPage(c *cpu.CPU) string {
	var lines []string
	for row := 0; row < text.TextRows; row++ {
		var line strings.Builder
		line.Grow(text.TextColumns)
		for col := 0; col < text.TextColumns; col++ {
			index := row*text.TextColumns + col
			line.WriteByte(glyphChar(c.Memory[text.TextBase+index]))
		}
		lines = append(lines, line.String())
	}
	return strings.Join(lines, "\n")
}

func FormatTextPage(c *cpu.CPU) string {
	var lines []string
	for row := 0; row < text.TextRows; row++ {
		var line strings.Builder
		for col := 0; col < text.TextColumns; col++ {
			index := row*text.TextColumns + col
			glyph := c.Memory[text.TextBase+index]
			color := c.Memory[text.ColorBase+index]
			fg, _ := text.ReadPalette(c, int(color>>4)&0x0f)
			bg, _ := text.ReadPalette(c, int(color)&0x0f)
			line.WriteString(sgrRgba(fg, bg))
			line.WriteByte(glyphChar(glyph))
		}
		line.WriteString("\x1b[0m")
		lines = append(lines, line.String())
	}
	return strings.Join(lines, "\n")
}

func FormatBitmap(c *cpu.CPU, aux *[65536]byte) *image.RGBA {
	img := image.NewRGBA(image.Rect(0, 0, video.Width, video.Height))
	if aux == nil {
		return img
	}
	for y := 0; y < video.Height; y++ {
		for x := 0; x < video.Width; x++ {
			idx := aux[y*video.Width+x]
			base := text.PaletteBase + int(idx)*text.PaletteEntryBytes
			img.SetRGBA(x, y, color.RGBA{
				R: c.Memory[base],
				G: c.Memory[base+1],
				B: c.Memory[base+2],
				A: c.Memory[base+3],
			})
		}
	}
	return img
}
