/*jslint bitwise, indent2, long, node*/
const TEXT_BASE = 0x0400;
const COLOR_BASE = 0xd800;
const PALETTE_BASE = 0xe000;
const TEXT_COLUMNS = 80;
const TEXT_ROWS = 24;
const TEXT_CELLS = TEXT_COLUMNS * TEXT_ROWS;
const ROW_BYTES = TEXT_COLUMNS;
const PALETTE_ENTRY_BYTES = 4;
const DEFAULT_PALETTE = [
  0, 0, 0, 255,
  170, 0, 0, 255,
  0, 170, 0, 255,
  170, 85, 0, 255,
  0, 0, 170, 255,
  170, 0, 170, 255,
  0, 170, 170, 255,
  170, 170, 170, 255,
  85, 85, 85, 255,
  255, 85, 85, 255,
  85, 255, 85, 255,
  255, 255, 85, 255,
  85, 85, 255, 255,
  255, 85, 255, 255,
  85, 255, 255, 255,
  255, 255, 255, 255
];

function requireRow(row) {
  if (!Number.isInteger(row) || row < 0 || row >= TEXT_ROWS) {
    throw new Error(`invalid text row: ${row}`);
  }
}

function requireCol(col) {
  if (!Number.isInteger(col) || col < 0 || col >= TEXT_COLUMNS) {
    throw new Error(`invalid text column: ${col}`);
  }
}

function requireCount(count, max) {
  if (!Number.isInteger(count) || count < 1 || count > max) {
    throw new Error(`invalid text count: ${count}`);
  }
}

function requireNibble(name, value) {
  if (!Number.isInteger(value) || value < 0 || value > 15) {
    throw new Error(`invalid text ${name}: ${value}`);
  }
}

function packColor(fg, bg) {
  requireNibble("foreground", fg);
  requireNibble("background", bg);
  return ((fg & 0x0f) << 4) | (bg & 0x0f);
}

function requireByte(name, value) {
  if (!Number.isInteger(value) || value < 0 || value > 255) {
    throw new Error(`invalid text ${name}: ${value}`);
  }
}

function paletteAddress(index) {
  requireNibble("palette", index);
  return PALETTE_BASE + (index * PALETTE_ENTRY_BYTES);
}

function writePalette(cpu, index, r, g, b, a) {
  requireByte("red", r);
  requireByte("green", g);
  requireByte("blue", b);
  requireByte("alpha", a);
  const addr = paletteAddress(index);
  cpu.memory[addr] = r;
  cpu.memory[addr + 1] = g;
  cpu.memory[addr + 2] = b;
  cpu.memory[addr + 3] = a;
}

function readPalette(cpu, index) {
  const addr = paletteAddress(index);
  return [
    cpu.memory[addr],
    cpu.memory[addr + 1],
    cpu.memory[addr + 2],
    cpu.memory[addr + 3]
  ];
}

function initPalette(cpu) {
  cpu.memory.set(DEFAULT_PALETTE, PALETTE_BASE);
}

function cellIndex(row, col) {
  requireRow(row);
  requireCol(col);
  return (row * TEXT_COLUMNS) + col;
}

function glyphAddress(row, col) {
  return TEXT_BASE + cellIndex(row, col);
}

function colorAddress(row, col) {
  return COLOR_BASE + cellIndex(row, col);
}

function cellAddress(row, col) {
  return glyphAddress(row, col);
}

function writeCell(cpu, row, col, glyph, color) {
  cpu.memory[glyphAddress(row, col)] = glyph & 0xff;
  cpu.memory[colorAddress(row, col)] = color & 0xff;
}

function copyRows(cpu, srcRow, destRow, count) {
  requireRow(srcRow);
  requireRow(destRow);
  requireCount(count, TEXT_ROWS - Math.max(srcRow, destRow));
  const length = count * ROW_BYTES;
  const glyphSrc = TEXT_BASE + (srcRow * ROW_BYTES);
  const glyphDest = TEXT_BASE + (destRow * ROW_BYTES);
  const colorSrc = COLOR_BASE + (srcRow * ROW_BYTES);
  const colorDest = COLOR_BASE + (destRow * ROW_BYTES);
  cpu.memory.copyWithin(glyphDest, glyphSrc, glyphSrc + length);
  cpu.memory.copyWithin(colorDest, colorSrc, colorSrc + length);
}

function writeString(cpu, row, col, text, fg, bg) {
  const color = packColor(fg, bg);
  requireRow(row);
  requireCol(col);
  const chars = String(text);
  const start = (row * TEXT_COLUMNS) + col;
  if (start + chars.length > TEXT_CELLS) {
    throw new Error(`invalid text row: ${row}`);
  }
  let i = 0;
  while (i < chars.length) {
    const index = start + i;
    const cellRow = Math.floor(index / TEXT_COLUMNS);
    const cellCol = index % TEXT_COLUMNS;
    writeCell(cpu, cellRow, cellCol, chars.charCodeAt(i), color);
    i += 1;
  }
}

function fillCells(cpu, row, col, count, glyph, color) {
  const index = cellIndex(row, col);
  requireCount(count, TEXT_CELLS - index);
  const g = glyph & 0xff;
  const c = color & 0xff;
  let offset = 0;
  while (offset < count) {
    cpu.memory[TEXT_BASE + index + offset] = g;
    cpu.memory[COLOR_BASE + index + offset] = c;
    offset += 1;
  }
}

export {
  COLOR_BASE,
  PALETTE_BASE,
  TEXT_BASE,
  TEXT_COLUMNS,
  TEXT_ROWS,
  cellAddress,
  colorAddress,
  copyRows,
  fillCells,
  glyphAddress,
  initPalette,
  packColor,
  readPalette,
  writeCell,
  writePalette,
  writeString
};
