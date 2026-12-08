/*jslint bitwise, indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu} from "../cpu.js";
import {
  absoluteIndexed,
  compare,
  readAlu,
  readModifyWrite,
  readWordZeroPage,
  zeroPageIndexed
} from "../cpu/helpers.js";

describe("address helpers", function () {
  test("zero-page index wraps $FF+$01 to $00", function () {
    assert.equal(zeroPageIndexed(0xff, 0x01), 0x00);
  });

  test("absolute index of $20FF+$01 is $2100", function () {
    const cpu = createCpu();
    assert.equal(absoluteIndexed(cpu, 0x20ff, 0x01, false), 0x2100);
    assert.equal(cpu.cycles, 0);
  });

  test("absolute index adds a cycle on a page cross when asked", function () {
    const cpu = createCpu();
    assert.equal(absoluteIndexed(cpu, 0x20ff, 0x01, true), 0x2100);
    assert.equal(cpu.cycles, 1);
  });

  test("zero-page word high byte wraps $FF to $00", function () {
    const cpu = createCpu();
    cpu.memory[0x00ff] = 0x34;
    cpu.memory[0x0000] = 0x12;
    assert.equal(readWordZeroPage(cpu, 0xff), 0x1234);
  });

  test("readAlu zp,X wraps $FF+$01 to $00", function () {
    const cpu = createCpu();
    cpu.x = 0x01;
    cpu.memory[0x0000] = 0x42;
    assert.equal(readAlu(cpu, 0xff, "zpx", false), 0x42);
  });

  test("readAlu abs,X of $20FF+$01 adds a cycle when asked", function () {
    const extra = createCpu();
    extra.x = 0x01;
    extra.memory[0x2100] = 0x99;
    assert.equal(readAlu(extra, 0x20ff, "absx", true), 0x99);
    assert.equal(extra.cycles, 1);

    const plain = createCpu();
    plain.x = 0x01;
    plain.memory[0x2100] = 0x99;
    assert.equal(readAlu(plain, 0x20ff, "absx", false), 0x99);
    assert.equal(plain.cycles, 0);
  });

  test("readAlu (ind,X) wraps the pointer high byte $FF to $00", function () {
    const cpu = createCpu();
    cpu.x = 0x00;
    cpu.memory[0x00ff] = 0x00;
    cpu.memory[0x0000] = 0x20;
    cpu.memory[0x2000] = 0x7f;
    assert.equal(readAlu(cpu, 0xff, "indx", false), 0x7f);
  });

  test("RMW abs,X does not add a page-cross cycle", function () {
    const cpu = createCpu();
    cpu.x = 0x01;
    cpu.memory[0x2100] = 0x01;
    readModifyWrite(cpu, 0x20ff, "absx", function (state, value) {
      assert.equal(state, cpu);
      return value + 1;
    });
    assert.equal(cpu.memory[0x2100], 0x02);
    assert.equal(cpu.cycles, 0);
  });

  test("compare of X vs a memory byte leaves X unchanged", function () {
    const cpu = createCpu();
    cpu.x = 0x01;
    cpu.memory[0x10] = 0x02;
    compare(cpu, cpu.x, cpu.memory[0x10]);
    assert.equal(cpu.x, 0x01);
    assert.equal(cpu.c, false);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
  });
});
