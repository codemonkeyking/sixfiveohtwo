package window

import (
	"image/color"
	"testing"

	"fyne.io/fyne/v2/test"
	"fyne.io/fyne/v2/widget"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
	"github.com/codemonkeyking/sixfiveohtwo/internal/display"
)

func TestApplyPageGreenOnBlack(t *testing.T) {
	a := test.NewApp()
	t.Cleanup(a.Quit)
	c := cpu.New()
	c.Memory[0x0400] = 'A'
	grid := widget.NewTextGrid()
	applyPage(grid, display.FormatGlyphPage(c))
	if len(grid.Rows) < 1 || len(grid.Rows[0].Cells) < 1 {
		t.Fatalf("rows %d", len(grid.Rows))
	}
	cell := grid.Rows[0].Cells[0]
	if cell.Rune != 'A' {
		t.Fatalf("home %q", cell.Rune)
	}
	if cell.Style == nil {
		t.Fatal("style")
	}
	if !sameRGB(cell.Style.TextColor(), Green) {
		t.Fatalf("fg %#v", cell.Style.TextColor())
	}
	if !sameRGB(cell.Style.BackgroundColor(), Black) {
		t.Fatalf("bg %#v", cell.Style.BackgroundColor())
	}
}

func sameRGB(got, want color.Color) bool {
	if got == nil {
		return false
	}
	gr, gg, gb, _ := got.RGBA()
	wr, wg, wb, _ := want.RGBA()
	return gr == wr && gg == wg && gb == wb
}
