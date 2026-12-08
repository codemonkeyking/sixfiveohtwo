/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu} from "../cpu.js";
import {
  packStatus,
  push,
  readWordSamePage,
  unpackStatus
} from "../cpu/helpers.js";

describe("push", function () {
  test("writes the stack page and decrements S", function () {
    const cpu = createCpu();
    push(cpu, 0x42);
    assert.equal(cpu.memory[0x01ff], 0x42);
    assert.equal(cpu.s, 0xfe);
  });
});

describe("packStatus and unpackStatus", function () {
  test("packs N and C with B and unused set", function () {
    const cpu = createCpu();
    cpu.n = true;
    cpu.c = true;
    assert.equal(packStatus(cpu), 0xb1);
  });

  test("packs Z, I, D, and V", function () {
    const cpu = createCpu();
    cpu.z = true;
    cpu.i = true;
    cpu.d = true;
    cpu.v = true;
    assert.equal(packStatus(cpu), 0x7e);
  });

  test("unpacks C and I and ignores B and unused", function () {
    const cpu = createCpu();
    unpackStatus(cpu, 0x05);
    assert.equal(cpu.c, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.i, true);
    assert.equal(cpu.d, false);
    assert.equal(cpu.v, false);
    assert.equal(cpu.n, false);
  });

  test("unpacks Z, D, V, and N", function () {
    const cpu = createCpu();
    unpackStatus(cpu, 0xca);
    assert.equal(cpu.c, false);
    assert.equal(cpu.z, true);
    assert.equal(cpu.i, false);
    assert.equal(cpu.d, true);
    assert.equal(cpu.v, true);
    assert.equal(cpu.n, true);
  });
});

describe("readWordSamePage", function () {
  test("reads a pointer that wraps inside the page", function () {
    const cpu = createCpu();
    cpu.memory[0x30ff] = 0x00;
    cpu.memory[0x3000] = 0x40;
    cpu.memory[0x3100] = 0x99;
    assert.equal(readWordSamePage(cpu, 0x30ff), 0x4000);
  });

  test("reads a pointer that does not wrap", function () {
    const cpu = createCpu();
    cpu.memory[0x3000] = 0x00;
    cpu.memory[0x3001] = 0x40;
    assert.equal(readWordSamePage(cpu, 0x3000), 0x4000);
  });
});
