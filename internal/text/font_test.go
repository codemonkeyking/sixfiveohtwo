package text

import "testing"

func glyphAt(b *Bank, c byte) []byte {
	start := FontBase + int(c-FontFirst)*FontRows
	return b[start : start+FontRows]
}

func TestInitFontBlankGlyphs(t *testing.T) {
	var b Bank
	InitFont(&b)
	for _, c := range []byte{0x20, 0x7f} {
		for r, v := range glyphAt(&b, c) {
			if v != 0 {
				t.Fatalf("glyph %02X row %d = %02X", c, r, v)
			}
		}
	}
}

func TestInitFontLetterAIsMSBLeft(t *testing.T) {
	var b Bank
	InitFont(&b)
	want := []byte{0x30, 0x78, 0xCC, 0xCC, 0xFC, 0xCC, 0xCC, 0x00}
	for r, v := range glyphAt(&b, 'A') {
		if v != want[r] {
			t.Fatalf("A row %d = %02X, want %02X", r, v, want[r])
		}
	}
}

func TestInitFontWritesOnlyFontRange(t *testing.T) {
	var b Bank
	InitFont(&b)
	for i, v := range b {
		if v != 0 && (i < FontBase || i >= FontBase+FontBytes) {
			t.Fatalf("byte %04X = %02X outside the font", i, v)
		}
	}
}

func TestInitFontEveryPrintableHasInk(t *testing.T) {
	var b Bank
	InitFont(&b)
	for c := byte('!'); c <= '~'; c++ {
		ink := false
		for _, v := range glyphAt(&b, c) {
			ink = ink || v != 0
		}
		if !ink {
			t.Fatalf("glyph %q is blank", c)
		}
	}
}
