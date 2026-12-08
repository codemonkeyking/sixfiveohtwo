/*jslint bitwise, indent2, long, node*/
const TEXT_BASE = 0x0400;
const TEXT_COLUMNS = 80;
const TEXT_ROWS = 24;
const CELL_BYTES = 2;
const ROW_BYTES = TEXT_COLUMNS * CELL_BYTES;
const TEXT_CELLS = TEXT_COLUMNS * TEXT_ROWS;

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

function cellAddress(row, col) {
  requireRow(row);
  requireCol(col);
  return TEXT_BASE + ((row * TEXT_COLUMNS) + col) * CELL_BYTES;
}

function writeCell(cpu, row, col, glyph, color) {
  const addr = cellAddress(row, col);
  cpu.memory[addr] = glyph & 0xff;
  cpu.memory[addr + 1] = color & 0xff;
}

function copyRows(cpu, srcRow, destRow, count) {
  requireRow(srcRow);
  requireRow(destRow);
  requireCount(count, TEXT_ROWS - Math.max(srcRow, destRow));
  const src = TEXT_BASE + (srcRow * ROW_BYTES);
  const dest = TEXT_BASE + (destRow * ROW_BYTES);
  const length = count * ROW_BYTES;
  cpu.memory.copyWithin(dest, src, src + length);
}

function fillCells(cpu, row, col, count, glyph, color) {
  const start = cellAddress(row, col);
  const index = (row * TEXT_COLUMNS) + col;
  requireCount(count, TEXT_CELLS - index);
  const g = glyph & 0xff;
  const c = color & 0xff;
  let offset = 0;
  while (offset < count) {
    const addr = start + (offset * CELL_BYTES);
    cpu.memory[addr] = g;
    cpu.memory[addr + 1] = c;
    offset += 1;
  }
}

export {
  CELL_BYTES,
  TEXT_BASE,
  TEXT_COLUMNS,
  TEXT_ROWS,
  cellAddress,
  copyRows,
  fillCells,
  writeCell
};
