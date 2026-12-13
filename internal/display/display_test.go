package display_test

import (
	"strings"
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

func TestFormatCellsUsesPalette(t *testing.T) {
	c := cpu.New()
	text.InitPalette(c)
	c.Memory[0x0400] = 0x41
	c.Memory[0x0b80] = 0x17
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
	c := cpu.New()
	c.Memory[0x0400] = 0x41
	c.Memory[0x0b80] = 0x17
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
	c.Memory[0x0400] = 0x00
	page = display.FormatGlyphPage(c)
	if display.FormatGlyphPage(c)[0] != '.' {
		t.Fatalf("nul %q", page[:8])
	}
}
