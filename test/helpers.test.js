/*jslint bitwise, indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu} from "../cpu.js";
import {absoluteIndexed, readWordZeroPage, zeroPageIndexed} from "../cpu/helpers.js";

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
});
