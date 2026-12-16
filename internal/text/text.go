package text

import "fmt"

// Bank is the text bank (aux bank 1, ADR 0067). The offsets below are
// within it: glyphs at TextBase, colors at ColorBase, palette at
// PaletteBase.
type Bank = [65536]byte

const (
	TextBase          = 0x0400
	ColorBase         = 0x0b80
	PaletteBase       = 0x1300
	TextColumns       = 80
	TextRows          = 24
	TextCells         = TextColumns * TextRows
	RowBytes          = TextColumns
	PaletteEntryBytes = 4
	PaletteSlots      = 256
	PaletteBytes      = PaletteSlots * PaletteEntryBytes
)

var defaultPalette = []byte{
	0, 0, 0, 255,
	152, 40, 40, 255,
	40, 136, 48, 255,
	152, 80, 40, 255,
	40, 48, 136, 255,
	136, 40, 136, 255,
	40, 136, 136, 255,
	170, 170, 170, 255,
	85, 85, 85, 255,
	255, 85, 85, 255,
	85, 255, 85, 255,
	255, 255, 85, 255,
	85, 85, 255, 255,
	255, 85, 255, 255,
	85, 255, 255, 255,
	255, 255, 255, 255,
}

func requireRow(row int) error {
	if row < 0 || row >= TextRows {
		return fmt.Errorf("invalid text row: %d", row)
	}
	return nil
}

func requireCol(col int) error {
	if col < 0 || col >= TextColumns {
		return fmt.Errorf("invalid text column: %d", col)
	}
	return nil
}

func requireNibble(name string, value int) error {
	if value < 0 || value > 15 {
		return fmt.Errorf("invalid text %s: %d", name, value)
	}
	return nil
}

func PackColor(fg, bg int) (byte, error) {
	if err := requireNibble("foreground", fg); err != nil {
		return 0, err
	}
	if err := requireNibble("background", bg); err != nil {
		return 0, err
	}
	return byte((fg&0x0f)<<4 | (bg & 0x0f)), nil
}

func paletteAddress(index int) (int, error) {
	if index < 0 || index >= PaletteSlots {
		return 0, fmt.Errorf("invalid text palette: %d", index)
	}
	return PaletteBase + index*PaletteEntryBytes, nil
}

func ReadPalette(b *Bank, index int) ([4]byte, error) {
	addr, err := paletteAddress(index)
	if err != nil {
		return [4]byte{}, err
	}
	return [4]byte{b[addr], b[addr+1], b[addr+2], b[addr+3]}, nil
}

func InitPalette(b *Bank) {
	copy(b[PaletteBase:PaletteBase+len(defaultPalette)], defaultPalette)
	for i := len(defaultPalette) / PaletteEntryBytes; i < PaletteSlots; i++ {
		g := byte((i * 255) / (PaletteSlots - 1))
		base := PaletteBase + i*PaletteEntryBytes
		b[base] = g
		b[base+1] = g
		b[base+2] = g
		b[base+3] = 255
	}
}

func cellIndex(row, col int) (int, error) {
	if err := requireRow(row); err != nil {
		return 0, err
	}
	if err := requireCol(col); err != nil {
		return 0, err
	}
	return row*TextColumns + col, nil
}

func GlyphAddress(row, col int) (int, error) {
	index, err := cellIndex(row, col)
	if err != nil {
		return 0, err
	}
	return TextBase + index, nil
}

func ColorAddress(row, col int) (int, error) {
	index, err := cellIndex(row, col)
	if err != nil {
		return 0, err
	}
	return ColorBase + index, nil
}

func WriteCell(b *Bank, row, col int, glyph, color byte) error {
	g, err := GlyphAddress(row, col)
	if err != nil {
		return err
	}
	colAddr, err := ColorAddress(row, col)
	if err != nil {
		return err
	}
	b[g] = glyph
	b[colAddr] = color
	return nil
}

func WriteString(b *Bank, row, col int, text string, fg, bg int) error {
	color, err := PackColor(fg, bg)
	if err != nil {
		return err
	}
	if err := requireRow(row); err != nil {
		return err
	}
	if err := requireCol(col); err != nil {
		return err
	}
	start := row*TextColumns + col
	chars := []byte(text)
	if start+len(chars) > TextCells {
		return fmt.Errorf("text of %d bytes does not fit from row %d, column %d", len(chars), row, col)
	}
	for i, ch := range chars {
		index := start + i
		cellRow := index / TextColumns
		cellCol := index % TextColumns
		if err := WriteCell(b, cellRow, cellCol, ch, color); err != nil {
			return err
		}
	}
	return nil
}
