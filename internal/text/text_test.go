package text_test

import (
	"testing"

	"github.com/codemonkeyking/sixfiveohtwo/internal/text"
)

func TestPackColorErrors(t *testing.T) {
	if _, err := text.PackColor(16, 0); err == nil {
		t.Fatal("fg")
	}
	if err := text.WriteString(new(text.Bank), 99, 0, "x", 1, 0); err == nil {
		t.Fatal("row")
	}
}

func TestWriteStringPastTheLastCellNamesTheText(t *testing.T) {
	b := new(text.Bank)
	err := text.WriteString(b, text.TextRows-1, text.TextColumns-1, "ab", 1, 0)
	if err == nil || err.Error() != "text of 2 bytes does not fit from row 23, column 79" {
		t.Fatalf("err %v", err)
	}
	if b[text.TextBase+text.TextCells-1] != 0 {
		t.Fatal("a partial write was made")
	}
	if err := text.WriteString(b, text.TextRows-1, text.TextColumns-1, "a", 1, 0); err != nil {
		t.Fatal(err)
	}
}

func TestPackColorPacksNibbles(t *testing.T) {
	got, err := text.PackColor(0xa, 0x5)
	if err != nil || got != 0xa5 {
		t.Fatalf("got %02X %v", got, err)
	}
	for _, c := range [][2]int{{-1, 0}, {0, 16}, {16, 0}} {
		if _, err := text.PackColor(c[0], c[1]); err == nil {
			t.Fatalf("PackColor(%d, %d) accepted", c[0], c[1])
		}
	}
}

func TestCellAddresses(t *testing.T) {
	g, err := text.GlyphAddress(1, 2)
	if err != nil || g != text.TextBase+text.TextColumns+2 {
		t.Fatalf("glyph %04X %v", g, err)
	}
	c, err := text.ColorAddress(23, 79)
	if err != nil || c != text.ColorBase+text.TextCells-1 {
		t.Fatalf("color %04X %v", c, err)
	}
	for _, rc := range [][2]int{{-1, 0}, {24, 0}, {0, -1}, {0, 80}} {
		if _, err := text.GlyphAddress(rc[0], rc[1]); err == nil {
			t.Fatalf("GlyphAddress(%d, %d) accepted", rc[0], rc[1])
		}
		if _, err := text.ColorAddress(rc[0], rc[1]); err == nil {
			t.Fatalf("ColorAddress(%d, %d) accepted", rc[0], rc[1])
		}
	}
}

func TestWriteCellSetsGlyphAndColor(t *testing.T) {
	b := new(text.Bank)
	if err := text.WriteCell(b, 2, 3, 'Q', 0x1f); err != nil {
		t.Fatal(err)
	}
	if b[text.TextBase+2*text.TextColumns+3] != 'Q' || b[text.ColorBase+2*text.TextColumns+3] != 0x1f {
		t.Fatal("cell not written")
	}
	if err := text.WriteCell(b, 24, 0, 'x', 0); err == nil {
		t.Fatal("row 24 accepted")
	}
	if err := text.WriteCell(b, 0, 80, 'x', 0); err == nil {
		t.Fatal("column 80 accepted")
	}
}

func TestWriteStringWrapsAcrossRowsAndChecksArguments(t *testing.T) {
	b := new(text.Bank)
	if err := text.WriteString(b, 0, 78, "abcd", 2, 1); err != nil {
		t.Fatal(err)
	}
	if b[text.TextBase+78] != 'a' || b[text.TextBase+text.TextColumns] != 'c' || b[text.ColorBase+text.TextColumns+1] != 0x21 {
		t.Fatal("string did not wrap to the next row")
	}
	if err := text.WriteString(b, 0, 80, "x", 1, 0); err == nil {
		t.Fatal("column 80 accepted")
	}
	if err := text.WriteString(b, 0, 0, "x", 16, 0); err == nil {
		t.Fatal("foreground 16 accepted")
	}
}

func TestPaletteDefaultsAndGrayRamp(t *testing.T) {
	b := new(text.Bank)
	text.InitPalette(b)
	black, err := text.ReadPalette(b, 0)
	if err != nil || black != [4]byte{0, 0, 0, 255} {
		t.Fatalf("slot 0 %v %v", black, err)
	}
	white, err := text.ReadPalette(b, 15)
	if err != nil || white != [4]byte{255, 255, 255, 255} {
		t.Fatalf("slot 15 %v %v", white, err)
	}
	first, _ := text.ReadPalette(b, 16) // the gray ramp starts after the 16 colors
	if first != [4]byte{16, 16, 16, 255} {
		t.Fatalf("slot 16 %v", first)
	}
	last, err := text.ReadPalette(b, text.PaletteSlots-1)
	if err != nil || last != [4]byte{255, 255, 255, 255} {
		t.Fatalf("last slot %v %v", last, err)
	}
	mid, _ := text.ReadPalette(b, 128)
	if mid[0] != mid[1] || mid[1] != mid[2] || mid[3] != 255 || mid[0] == 0 || mid[0] == 255 {
		t.Fatalf("slot 128 is not a gray: %v", mid)
	}
	for _, i := range []int{-1, text.PaletteSlots} {
		if _, err := text.ReadPalette(b, i); err == nil {
			t.Fatalf("slot %d accepted", i)
		}
	}
}
