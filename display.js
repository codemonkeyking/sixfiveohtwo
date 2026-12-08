/*jslint bitwise, indent2, long, node*/
import {
  COLOR_BASE,
  TEXT_BASE,
  TEXT_COLUMNS,
  TEXT_ROWS,
  readPalette
} from "./text.js";

function glyphChar(byte) {
  if (byte >= 0x20 && byte <= 0x7e) {
    return String.fromCharCode(byte);
  }
  return ".";
}

function sgrRgba(fg, bg) {
  return (
    `\u001b[38;2;${fg[0]};${fg[1]};${fg[2]};` +
    `48;2;${bg[0]};${bg[1]};${bg[2]}m`
  );
}

function formatTextPage(cpu) {
  const lines = [];
  let row = 0;
  while (row < TEXT_ROWS) {
    let line = "";
    let col = 0;
    while (col < TEXT_COLUMNS) {
      const index = (row * TEXT_COLUMNS) + col;
      const glyph = cpu.memory[TEXT_BASE + index];
      const color = cpu.memory[COLOR_BASE + index];
      const fg = readPalette(cpu, (color >> 4) & 0x0f);
      const bg = readPalette(cpu, color & 0x0f);
      line += sgrRgba(fg, bg) + glyphChar(glyph);
      col += 1;
    }
    line += "\u001b[0m";
    lines.push(line);
    row += 1;
  }
  return lines.join("\n");
}

function clearTerminal(output) {
  output.write("\u001b[2J\u001b[H");
}

export {clearTerminal, formatTextPage};
