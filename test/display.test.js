/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {describe, test} from "node:test";
import {createCpu} from "../cpu.js";
import {formatTextPage} from "../display.js";
import {LOREM, PALETTES, writeLorem} from "../examples/lorem.js";
import {
  COLOR_BASE,
  TEXT_BASE,
  TEXT_COLUMNS,
  TEXT_ROWS,
  initPalette,
  packColor,
  writePalette,
  writeString
} from "../text.js";

describe("formatTextPage", function () {
  test("shows written letters with palette RGBA SGR", function () {
    const cpu = createCpu();
    initPalette(cpu);
    writeString(cpu, 0, 0, "Hi", 7, 0);
    const formatted = formatTextPage(cpu);
    const lines = formatted.split("\n");
    assert.equal(lines.length, 24);
    assert.match(formatted, /\u001b\[38;2;170;170;170;48;2;0;0;0mH/);
    assert.equal(cpu.a, 0);
  });

  test("uses the RGBA table not the nibble as ANSI", function () {
    const cpu = createCpu();
    writePalette(cpu, 7, 1, 2, 3, 255);
    writePalette(cpu, 0, 4, 5, 6, 255);
    writeString(cpu, 0, 0, "A", 7, 0);
    const formatted = formatTextPage(cpu);
    assert.match(formatted, /\u001b\[38;2;1;2;3;48;2;4;5;6mA/);
  });
});

describe("lorem example", function () {
  test("writes Lorem Ipsum with cycling foregrounds", function () {
    const source = readFileSync(
      new URL("../examples/lorem.js", import.meta.url),
      "utf8"
    );
    assert.match(source, /Lorem ipsum/);
    assert.match(source, /palette\.bg === 0/);
    assert.match(source, /fgBase \+ \(i % 7\)/);
  });

  test("repeats the paragraph and fills the text page", function () {
    const cpu = createCpu();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0xdf80] = 0xaa;
    writeLorem(cpu);
    assert.equal(PALETTES.length, 6);
    PALETTES.slice(0, 5).forEach(function (palette, copy) {
      const index = copy * LOREM.length;
      assert.equal(cpu.memory[TEXT_BASE + index], 0x4c);
      assert.equal(
        cpu.memory[COLOR_BASE + index],
        packColor(palette.fgBase, palette.bg)
      );
    });
    const blackCopy = PALETTES.findIndex(function (palette) {
      return palette.bg === 0;
    });
    const black = blackCopy * LOREM.length;
    const blackFg = PALETTES[blackCopy].fgBase;
    assert.equal(cpu.memory[COLOR_BASE + black], packColor(blackFg, 0));
    assert.equal(cpu.memory[COLOR_BASE + black + 1], packColor(blackFg + 1, 0));
    assert.equal(cpu.memory[COLOR_BASE + 1], packColor(PALETTES[0].fgBase, PALETTES[0].bg));
    const pageCells = TEXT_COLUMNS * TEXT_ROWS;
    const lastIndex = pageCells - (5 * LOREM.length) - 1;
    assert.equal(cpu.memory[TEXT_BASE + pageCells - 1], LOREM.charCodeAt(lastIndex));
    assert.equal(
      cpu.memory[COLOR_BASE + pageCells - 1],
      packColor(PALETTES[5].fgBase, PALETTES[5].bg)
    );
    assert.equal(cpu.memory[0x0b80], 0xaa);
    assert.equal(cpu.memory[0xdf80], 0xaa);
  });
});
