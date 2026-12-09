/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {describe, test} from "node:test";
import {createComputer} from "../computer.js";
import {createCpu} from "../cpu.js";
import {clearTerminal, formatTextPage} from "../display.js";
import {writeLorem} from "../examples/lorem.js";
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

function loremAsm() {
  return readFileSync(new URL("../examples/lorem.asm", import.meta.url), "utf8");
}

function loremParagraph(source) {
  const parts = [];
  source.split("\n").forEach(function (line) {
    const quoted = line.match(/^\s*\.text\s+"(.+)"\s*$/);
    if (quoted) {
      parts.push(quoted[1]);
    }
  });
  return parts.join("");
}

function loremPalettes(source) {
  const palettes = [];
  let inTable = false;
  source.split("\n").forEach(function (line) {
    if (/^palettes:/.test(line)) {
      inTable = true;
      return;
    }
    if (inTable && (/^\w+:/).test(line)) {
      inTable = false;
      return;
    }
    const row = line.match(/^\s*\.byte\s+(\d+),\s*(\d+),\s*(\d+)\s*$/);
    if (inTable && row) {
      palettes.push({
        bg: Number(row[2]),
        fgBase: Number(row[1])
      });
    }
  });
  return palettes;
}

describe("clearTerminal", function () {
  test("writes ANSI erase and home", function () {
    let text = "";
    clearTerminal({
      write: function (chunk) {
        text += chunk;
      }
    });
    assert.equal(text, "\u001b[2J\u001b[H");
  });
});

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
    const source = loremAsm();
    assert.match(source, /Lorem ipsum/);
    assert.match(source, /JSR \$FFD2/);
  });

  test("repeats the paragraph and fills the text page", function () {
    const source = loremAsm();
    const paragraph = loremParagraph(source);
    const palettes = loremPalettes(source);
    const cpu = createComputer();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0xdf80] = 0xaa;
    writeLorem(cpu);
    assert.equal(palettes.length, 6);
    palettes.slice(0, 5).forEach(function (palette, copy) {
      const index = copy * paragraph.length;
      assert.equal(cpu.memory[TEXT_BASE + index], 0x4c);
      assert.equal(
        cpu.memory[COLOR_BASE + index],
        packColor(palette.fgBase, palette.bg)
      );
    });
    const blackCopy = palettes.findIndex(function (palette) {
      return palette.bg === 0;
    });
    const black = blackCopy * paragraph.length;
    const blackFg = palettes[blackCopy].fgBase;
    assert.equal(cpu.memory[COLOR_BASE + black], packColor(blackFg, 0));
    assert.equal(cpu.memory[COLOR_BASE + black + 1], packColor(blackFg + 1, 0));
    assert.equal(
      cpu.memory[COLOR_BASE + 1],
      packColor(palettes[0].fgBase, palettes[0].bg)
    );
    const pageCells = TEXT_COLUMNS * TEXT_ROWS;
    const lastIndex = pageCells - (5 * paragraph.length) - 1;
    assert.equal(
      cpu.memory[TEXT_BASE + pageCells - 1],
      paragraph.charCodeAt(lastIndex)
    );
    assert.equal(
      cpu.memory[COLOR_BASE + pageCells - 1],
      packColor(palettes[5].fgBase, palettes[5].bg)
    );
    assert.equal(cpu.memory[0x0b80], 0xaa);
    assert.equal(cpu.memory[0xdf80], 0xaa);
  });
});

describe("scroll example", function () {
  test("uses CLS and SCROLL", function () {
    const source = readFileSync(
      new URL("../examples/scroll.asm", import.meta.url),
      "utf8"
    );
    assert.match(source, /JSR \$FFE7/);
    assert.match(source, /JSR \$FFEA/);
  });
});

describe("rscroll example", function () {
  test("uses CLS and RSCROLL", function () {
    const source = readFileSync(
      new URL("../examples/rscroll.asm", import.meta.url),
      "utf8"
    );
    assert.match(source, /JSR \$FFE7/);
    assert.match(source, /JSR \$FFD5/);
  });
});

describe("tic-tac-toe example", function () {
  test("uses RDKEY and RND", function () {
    const source = readFileSync(
      new URL("../examples/ttt.asm", import.meta.url),
      "utf8"
    );
    assert.match(source, /RDKEY = \$FD0C/);
    assert.match(source, /RANDOM = \$FFE4/);
    assert.match(source, /JSR RDKEY/);
    assert.match(source, /JSR RANDOM/);
    assert.match(source, /X/);
    assert.match(source, /O/);
  });
});

describe("hello example", function () {
  test("scrolls Lorem off then writes Hello, World!", function () {
    const source = readFileSync(
      new URL("../examples/hello.asm", import.meta.url),
      "utf8"
    );
    assert.match(source, /Lorem ipsum/);
    assert.match(source, /JSR \$FFEA/);
    assert.match(source, /LDX #33/);
    assert.match(source, /LDY #11/);
    assert.match(source, /JSR \$FFED/);
    assert.match(source, /Hello, World!/);
    assert.match(source, /LDA #12/);
    assert.match(source, /JSR \$FFD5/);
  });
});
