/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu} from "../cpu.js";
import {
  TEXT_BASE,
  cellAddress,
  copyRows,
  fillCells,
  writeCell
} from "../text.js";

describe("cellAddress", function () {
  test("home and last cell", function () {
    assert.equal(cellAddress(0, 0), TEXT_BASE);
    assert.equal(cellAddress(23, 79), 0x12fe);
  });
});

describe("writeCell", function () {
  test("stores glyph then color at home", function () {
    const cpu = createCpu();
    writeCell(cpu, 0, 0, 0x41, 0x07);
    assert.equal(cpu.memory[0x0400], 0x41);
    assert.equal(cpu.memory[0x0401], 0x07);
  });

  test("rejects row 24 and leaves memory", function () {
    const cpu = createCpu();
    assert.throws(function () {
      writeCell(cpu, 24, 0, 0x41, 0x07);
    }, /invalid text row: 24/);
    assert.equal(cpu.memory[0x0400], 0);
  });
});

describe("copyRows", function () {
  test("copies one packed row down", function () {
    const cpu = createCpu();
    writeCell(cpu, 0, 0, 0x41, 0x07);
    copyRows(cpu, 0, 1, 1);
    assert.equal(cpu.memory[0x04a0], 0x41);
    assert.equal(cpu.memory[0x04a1], 0x07);
    assert.equal(cpu.a, 0);
    assert.equal(cpu.cycles, 0);
  });

  test("scrolls up with overlap", function () {
    const cpu = createCpu();
    writeCell(cpu, 1, 0, 0x42, 0x01);
    copyRows(cpu, 1, 0, 1);
    assert.equal(cpu.memory[0x0400], 0x42);
    assert.equal(cpu.memory[0x0401], 0x01);
  });
});

describe("fillCells", function () {
  test("fills two cells in row-major order", function () {
    const cpu = createCpu();
    fillCells(cpu, 0, 0, 2, 0x20, 0x00);
    assert.equal(cpu.memory[0x0400], 0x20);
    assert.equal(cpu.memory[0x0402], 0x20);
  });
});
