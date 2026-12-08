/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu} from "../cpu.js";
import {
  COLOR_BASE,
  PALETTE_BASE,
  TEXT_BASE,
  cellAddress,
  colorAddress,
  copyRows,
  fillCells,
  initPalette,
  packColor,
  readPalette,
  writeCell,
  writePalette,
  writeString
} from "../text.js";

describe("cellAddress", function () {
  test("home and last glyph", function () {
    assert.equal(cellAddress(0, 0), TEXT_BASE);
    assert.equal(cellAddress(23, 79), 0x0b7f);
    assert.equal(colorAddress(0, 0), COLOR_BASE);
    assert.equal(colorAddress(23, 79), 0xdf7f);
  });
});

describe("writeCell", function () {
  test("stores glyph at $0400 and color at $D800", function () {
    const cpu = createCpu();
    writeCell(cpu, 0, 0, 0x41, 0x07);
    assert.equal(cpu.memory[0x0400], 0x41);
    assert.equal(cpu.memory[0x0401], 0);
    assert.equal(cpu.memory[0xd800], 0x07);
  });

  test("rejects row 24 and leaves memory", function () {
    const cpu = createCpu();
    assert.throws(function () {
      writeCell(cpu, 24, 0, 0x41, 0x07);
    }, /invalid text row: 24/);
    assert.equal(cpu.memory[0x0400], 0);
    assert.equal(cpu.memory[0xd800], 0);
  });
});

describe("copyRows", function () {
  test("copies one glyph row and one color row down", function () {
    const cpu = createCpu();
    writeCell(cpu, 0, 0, 0x41, 0x07);
    copyRows(cpu, 0, 1, 1);
    assert.equal(cpu.memory[0x0450], 0x41);
    assert.equal(cpu.memory[0xd850], 0x07);
    assert.equal(cpu.a, 0);
    assert.equal(cpu.cycles, 0);
  });

  test("scrolls up with overlap", function () {
    const cpu = createCpu();
    writeCell(cpu, 1, 0, 0x42, 0x01);
    copyRows(cpu, 1, 0, 1);
    assert.equal(cpu.memory[0x0400], 0x42);
    assert.equal(cpu.memory[0xd800], 0x01);
  });
});

describe("packColor", function () {
  test("packs foreground in the high nibble", function () {
    assert.equal(packColor(14, 1), 0xe1);
  });

  test("rejects foreground 16", function () {
    assert.throws(function () {
      packColor(16, 0);
    }, /invalid text foreground: 16/);
  });
});

describe("writeString", function () {
  test("wraps at column 80 with color RAM", function () {
    const cpu = createCpu();
    writeString(cpu, 0, 79, "AB", 7, 0);
    assert.equal(cpu.memory[0x044f], 0x41);
    assert.equal(cpu.memory[0xd84f], 0x70);
    assert.equal(cpu.memory[0x0450], 0x42);
    assert.equal(cpu.memory[0xd850], 0x70);
  });

  test("rejects overflow of the page", function () {
    const cpu = createCpu();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0xdf80] = 0xaa;
    assert.throws(function () {
      writeString(cpu, 23, 79, "AB", 7, 0);
    }, /invalid text row: 23/);
    assert.equal(cpu.memory[0x0b7f], 0);
    assert.equal(cpu.memory[0xdf7f], 0);
    assert.equal(cpu.memory[0x0b80], 0xaa);
    assert.equal(cpu.memory[0xdf80], 0xaa);
  });

  test("last cell write leaves $0B80 and $DF80 unchanged", function () {
    const cpu = createCpu();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0xdf80] = 0xaa;
    writeString(cpu, 23, 79, "Z", 1, 2);
    assert.equal(cpu.memory[0x0b7f], 0x5a);
    assert.equal(cpu.memory[0xdf7f], packColor(1, 2));
    assert.equal(cpu.memory[0x0b80], 0xaa);
    assert.equal(cpu.memory[0xdf80], 0xaa);
  });

  test("rejects foreground 16 without writing", function () {
    const cpu = createCpu();
    assert.throws(function () {
      writeString(cpu, 0, 0, "A", 16, 0);
    }, /invalid text foreground: 16/);
    assert.equal(cpu.memory[0x0400], 0);
    assert.equal(cpu.memory[0xd800], 0);
  });
});

describe("palette table", function () {
  test("stores RGBA at $E000", function () {
    const cpu = createCpu();
    writePalette(cpu, 1, 10, 20, 30, 40);
    assert.equal(cpu.memory[PALETTE_BASE + 4], 10);
    assert.equal(cpu.memory[PALETTE_BASE + 5], 20);
    assert.equal(cpu.memory[PALETTE_BASE + 6], 30);
    assert.equal(cpu.memory[PALETTE_BASE + 7], 40);
    assert.deepEqual(readPalette(cpu, 1), [10, 20, 30, 40]);
  });

  test("initPalette writes CGA defaults and leaves $E040", function () {
    const cpu = createCpu();
    cpu.memory[0xe040] = 0xaa;
    initPalette(cpu);
    assert.deepEqual(readPalette(cpu, 0), [0, 0, 0, 255]);
    assert.deepEqual(readPalette(cpu, 7), [170, 170, 170, 255]);
    assert.equal(cpu.memory[0xe040], 0xaa);
  });

  test("rejects palette index 16", function () {
    const cpu = createCpu();
    assert.throws(function () {
      writePalette(cpu, 16, 0, 0, 0, 255);
    }, /invalid text palette: 16/);
    assert.equal(cpu.memory[PALETTE_BASE], 0);
  });
});

describe("fillCells", function () {
  test("fills two cells in row-major order", function () {
    const cpu = createCpu();
    fillCells(cpu, 0, 0, 2, 0x20, 0x00);
    assert.equal(cpu.memory[0x0400], 0x20);
    assert.equal(cpu.memory[0x0401], 0x20);
    assert.equal(cpu.memory[0xd800], 0);
    assert.equal(cpu.memory[0xd801], 0);
  });

  test("rejects a fill that would pass the last cell", function () {
    const cpu = createCpu();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0xdf80] = 0xaa;
    assert.throws(function () {
      fillCells(cpu, 23, 79, 2, 0x20, 0x00);
    }, /invalid text count: 2/);
    assert.equal(cpu.memory[0x0b7f], 0);
    assert.equal(cpu.memory[0xdf7f], 0);
    assert.equal(cpu.memory[0x0b80], 0xaa);
    assert.equal(cpu.memory[0xdf80], 0xaa);
  });
});
