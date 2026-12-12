package text

import (
	"fmt"

	"github.com/codemonkeyking/sixfiveohtwo/internal/cpu"
)

const (
	TextBase          = 0x0400
	ColorBase         = 0xd800
	PaletteBase       = 0xe000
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

func ReadPalette(c *cpu.CPU, index int) ([4]byte, error) {
	addr, err := paletteAddress(index)
	if err != nil {
		return [4]byte{}, err
	}
	return [4]byte{c.Memory[addr], c.Memory[addr+1], c.Memory[addr+2], c.Memory[addr+3]}, nil
}

func InitPalette(c *cpu.CPU) {
	copy(c.Memory[PaletteBase:PaletteBase+len(defaultPalette)], defaultPalette)
	for i := len(defaultPalette) / PaletteEntryBytes; i < PaletteSlots; i++ {
		g := byte((i * 255) / (PaletteSlots - 1))
		base := PaletteBase + i*PaletteEntryBytes
		c.Memory[base] = g
		c.Memory[base+1] = g
		c.Memory[base+2] = g
		c.Memory[base+3] = 255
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

func WriteCell(c *cpu.CPU, row, col int, glyph, color byte) error {
	g, err := GlyphAddress(row, col)
	if err != nil {
		return err
	}
	colAddr, err := ColorAddress(row, col)
	if err != nil {
		return err
	}
	c.Memory[g] = glyph
	c.Memory[colAddr] = color
	return nil
}

func WriteString(c *cpu.CPU, row, col int, text string, fg, bg int) error {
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
		return fmt.Errorf("invalid text row: %d", row)
	}
	for i, ch := range chars {
		index := start + i
		cellRow := index / TextColumns
		cellCol := index % TextColumns
		if err := WriteCell(c, cellRow, cellCol, ch, color); err != nil {
			return err
		}
	}
	return nil
}
