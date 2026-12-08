/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {assemble} from "../assemble.js";
import {createComputer} from "../computer.js";
import {callFromMemory} from "../cpu.js";

describe("createComputer", function () {
  test("loads CHROUT and leaves hardware vectors", function () {
    const cpu = createComputer();
    assert.equal(cpu.memory[0xffd2], 0x4c);
    assert.equal(cpu.memory[0xfffa], 0);
    assert.equal(cpu.memory[0x0c00], 0);
    assert.equal(cpu.memory[0xe000], 0);
    assert.equal(cpu.memory[0xe004], 170);
    assert.equal(cpu.memory[0xe040], 0);
  });

  test("CHROUT writes glyph and color at home", function () {
    const cpu = createComputer();
    assemble(
      cpu,
      "* = $0C00\nLDA #0\nSTA $24\nSTA $25\nLDA #$70\nSTA $26\n" +
      "LDA #$41\nJSR $FFD2\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0400], 0x41);
    assert.equal(cpu.memory[0xd800], 0x70);
    assert.equal(cpu.memory[0x24], 1);
  });

  test("CLS fills the page with spaces and homes the cursor", function () {
    const cpu = createComputer();
    cpu.memory[0x0400] = 0x41;
    cpu.memory[0x0b7f] = 0x42;
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0x24] = 7;
    cpu.memory[0x25] = 3;
    cpu.memory[0x26] = 0x70;
    assemble(cpu, "* = $0C00\nJSR $FFE7\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0400], 0x20);
    assert.equal(cpu.memory[0xd800], 0x70);
    assert.equal(cpu.memory[0x0b7f], 0x20);
    assert.equal(cpu.memory[0x0b80], 0xaa);
    assert.equal(cpu.memory[0x24], 0);
    assert.equal(cpu.memory[0x25], 0);
  });

  test("SCROLL copies row 1 to home and blanks the last row", function () {
    const cpu = createComputer();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0x0450] = 0x41;
    cpu.memory[0xd850] = 0x70;
    cpu.memory[0x0b30] = 0x42;
    cpu.memory[0xdf30] = 0x12;
    cpu.memory[0x26] = 0x07;
    assemble(cpu, "* = $0C00\nJSR $FFEA\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0400], 0x41);
    assert.equal(cpu.memory[0xd800], 0x70);
    assert.equal(cpu.memory[0x0b30], 0x20);
    assert.equal(cpu.memory[0xdf30], 0x07);
    assert.equal(cpu.memory[0x0b80], 0xaa);
  });

  test("RSCROLL copies home to row 1 and blanks the first row", function () {
    const cpu = createComputer();
    cpu.memory[0x0b80] = 0xaa;
    cpu.memory[0x0400] = 0x41;
    cpu.memory[0xd800] = 0x70;
    cpu.memory[0x0ae0] = 0x42;
    cpu.memory[0xdde0] = 0x12;
    cpu.memory[0x26] = 0x07;
    assemble(cpu, "* = $0C00\nJSR $FFD5\nRTS\n");
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0450], 0x41);
    assert.equal(cpu.memory[0xd850], 0x70);
    assert.equal(cpu.memory[0x0b30], 0x42);
    assert.equal(cpu.memory[0x0400], 0x20);
    assert.equal(cpu.memory[0xd800], 0x07);
    assert.equal(cpu.memory[0x0b80], 0xaa);
  });

  test("PLOT sets column and row", function () {
    const cpu = createComputer();
    assemble(
      cpu,
      "* = $0C00\nLDA #0\nSTA $24\nSTA $25\nLDX #$21\nLDY #$0B\n" +
      "JSR $FFED\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x24], 0x21);
    assert.equal(cpu.memory[0x25], 0x0b);
    assert.equal(cpu.memory[0x0400], 0);
  });

  test("PLOT leaves the cursor when the column is 80", function () {
    const cpu = createComputer();
    assemble(
      cpu,
      "* = $0C00\nLDA #5\nSTA $24\nLDA #6\nSTA $25\nLDX #$50\nLDY #$0B\n" +
      "JSR $FFED\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x24], 5);
    assert.equal(cpu.memory[0x25], 6);
  });

  test("CHROUT at row 24 scrolls then writes", function () {
    const cpu = createComputer();
    cpu.memory[0x0450] = 0x41;
    assemble(
      cpu,
      "* = $0C00\nLDA #0\nSTA $24\nLDA #24\nSTA $25\nLDA #$70\nSTA $26\n" +
      "LDA #$5A\nJSR $FFD2\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.memory[0x0400], 0x41);
    assert.equal(cpu.memory[0x0b30], 0x5a);
    assert.equal(cpu.memory[0x25], 0x17);
  });

  test("assembles an alternate kernal path", function () {
    const cpu = createComputer(
      new URL("./fixtures/alt-kernal.asm", import.meta.url)
    );
    assert.equal(cpu.memory[0xffd2], 0x60);
    assert.equal(cpu.memory[0xfffa], 0);
  });
});
