/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {assemble} from "../assemble.js";
import {callFromMemory, createCpu} from "../cpu.js";

describe("assemble", function () {
  test("LDA immediate at $0C00", function () {
    const cpu = createCpu();
    assemble(cpu, "* = $0C00\nLDA #$42\n");
    assert.equal(cpu.memory[0x0c00], 0xa9);
    assert.equal(cpu.memory[0x0c01], 0x42);
  });

  test(".org is the same as * =", function () {
    const cpu = createCpu();
    assemble(cpu, ".org $0C00\nLDA #$42\n");
    assert.equal(cpu.memory[0x0c00], 0xa9);
  });

  test("unknown mnemonic leaves memory", function () {
    const cpu = createCpu();
    assert.throws(function () {
      assemble(cpu, "* = $0C00\nZZZ\n");
    }, /unknown mnemonic: ZZZ/);
    assert.equal(cpu.memory[0x0c00], 0);
  });

  test("forward BNE skips a load", function () {
    const cpu = createCpu();
    assemble(
      cpu,
      "* = $0C00\nBNE done\nLDA #$00\ndone:\nRTS\n"
    );
    callFromMemory(cpu, 0x0c00);
    assert.equal(cpu.a, 0);
  });

  test("macro expands LDA immediate", function () {
    const cpu = createCpu();
    assemble(
      cpu,
      ".macro ldimm val\nLDA #val\n.endmacro\n* = $0C00\nldimm $42\n"
    );
    assert.equal(cpu.memory[0x0c00], 0xa9);
    assert.equal(cpu.memory[0x0c01], 0x42);
  });
});

