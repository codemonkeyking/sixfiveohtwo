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

  test("assembles an alternate kernal path", function () {
    const cpu = createComputer(
      new URL("./fixtures/alt-kernal.asm", import.meta.url)
    );
    assert.equal(cpu.memory[0xffd2], 0x60);
    assert.equal(cpu.memory[0xfffa], 0);
  });
});
