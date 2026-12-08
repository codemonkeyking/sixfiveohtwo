/*jslint devel, indent2, long, node*/
import {pathToFileURL} from "node:url";
import {createCpu} from "../cpu.js";
import {formatTextPage} from "../display.js";
import {initPalette, TEXT_COLUMNS, TEXT_ROWS, writeString} from "../text.js";

const LOREM = (
  "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod " +
  "tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim " +
  "veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea " +
  "commodo consequat. Duis aute irure dolor in reprehenderit in voluptate " +
  "velit esse cillum dolore eu fugiat nulla pariatur."
);

const PALETTES = [
  {bg: 4, fgBase: 1},
  {bg: 1, fgBase: 1},
  {bg: 0, fgBase: 8},
  {bg: 5, fgBase: 2},
  {bg: 2, fgBase: 9},
  {bg: 3, fgBase: 4}
];

function writeLorem(cpu) {
  initPalette(cpu);
  const pageCells = TEXT_COLUMNS * TEXT_ROWS;
  let offset = 0;
  PALETTES.forEach(function (palette) {
    let i = 0;
    while (i < LOREM.length && offset < pageCells) {
      const fg = (
        palette.bg === 0
        ? palette.fgBase + (i % 7)
        : palette.fgBase
      );
      writeString(
        cpu,
        Math.floor(offset / TEXT_COLUMNS),
        offset % TEXT_COLUMNS,
        LOREM.charAt(i),
        fg,
        palette.bg
      );
      offset += 1;
      i += 1;
    }
  });
}

function main() {
  const cpu = createCpu();
  writeLorem(cpu);
  console.log(formatTextPage(cpu));
}

const entry = process.argv[1];
if (entry && import.meta.url === pathToFileURL(entry).href) {
  main();
}

export {LOREM, PALETTES, main, writeLorem};
