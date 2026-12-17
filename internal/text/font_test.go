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

func TestGlyphMatchesTheInstalledFont(t *testing.T) {
	b := new(Bank)
	InitFont(b)
	for c := FontFirst; c < 0x7f; c++ {
		rows := Glyph(byte(c))
		at := FontBase + (c-FontFirst)*FontRows
		for r, row := range rows {
			if b[at+r] != row {
				t.Fatalf("%02X row %d: %02X != %02X", c, r, row, b[at+r])
			}
		}
	}
	for _, c := range []byte{0x00, 0x1f, 0x7f, 0xff} {
		if Glyph(c) != ([FontRows]byte{}) {
			t.Fatalf("%02X not blank", c)
		}
	}
}
