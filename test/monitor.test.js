/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu} from "../cpu.js";
import {handleLine} from "../monitor.js";

describe("handleLine", function () {
  test("examines one address", function () {
    const cpu = createCpu();
    cpu.memory[0x0010] = 0x42;

    const result = handleLine(cpu, "10");

    assert.equal(result.error, undefined);
    assert.deepEqual(result.lines, ["$0010: 42"]);
    assert.equal(result.quit, false);
  });

  test("examines with a dollar prefix", function () {
    const cpu = createCpu();
    cpu.memory[0xc000] = 0xea;

    const result = handleLine(cpu, "$C000");

    assert.deepEqual(result.lines, ["$C000: EA"]);
  });

  test("dumps eight bytes in one row", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0xa9;
    cpu.memory[0x0801] = 0x42;
    cpu.memory[0x0802] = 0x85;
    cpu.memory[0x0803] = 0x10;
    cpu.memory[0x0804] = 0xa9;
    cpu.memory[0x0805] = 0x00;
    cpu.memory[0x0806] = 0xa5;
    cpu.memory[0x0807] = 0x10;

    const result = handleLine(cpu, "800.807");

    assert.deepEqual(result.lines, ["$0800: A9 42 85 10 A9 00 A5 10"]);
  });

  test("wraps a dump at the end of memory", function () {
    const cpu = createCpu();
    cpu.memory[0xffff] = 0xaa;
    cpu.memory[0x0000] = 0xbb;

    const result = handleLine(cpu, "FFFF.0000");

    assert.deepEqual(result.lines, ["$FFFF: AA BB"]);
  });

  test("deposits bytes without changing registers or cycles", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.n = true;
    cpu.z = false;
    cpu.pc = 0x0200;
    cpu.cycles = 4;

    const result = handleLine(cpu, "800: A9 42");

    assert.equal(result.error, undefined);
    assert.equal(cpu.memory[0x0800], 0xa9);
    assert.equal(cpu.memory[0x0801], 0x42);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.pc, 0x0200);
    assert.equal(cpu.cycles, 4);
  });

  test("wraps a deposit at the end of memory", function () {
    const cpu = createCpu();

    handleLine(cpu, "FFFF: AA BB");

    assert.equal(cpu.memory[0xffff], 0xaa);
    assert.equal(cpu.memory[0x0000], 0xbb);
  });

  test("prints processor state for R", function () {
    const cpu = createCpu();

    const result = handleLine(cpu, "R");

    assert.deepEqual(result.lines, ["A=$00 N=0 Z=0 PC=$0000 CYC=0"]);
    assert.equal(result.quit, false);
  });

  test("rejects a bare instruction stream", function () {
    const cpu = createCpu();
    cpu.memory[0x0000] = 0x11;

    const result = handleLine(cpu, "A9 42");

    assert.equal(result.error.message, "invalid command: A9 42");
    assert.deepEqual(result.lines, []);
    assert.equal(cpu.a, 0);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0x0000], 0x11);
  });

  test("rejects an incomplete deposit", function () {
    const cpu = createCpu();

    const result = handleLine(cpu, "800:");

    assert.equal(result.error.message, "invalid command: 800:");
    assert.equal(cpu.memory[0x0800], 0);
  });

  test("rejects an unknown command without writing memory", function () {
    const cpu = createCpu();
    cpu.memory[0x0010] = 0x00;

    const result = handleLine(cpu, "M 10");

    assert.equal(result.error.message, "invalid command: M 10");
    assert.equal(cpu.memory[0x0010], 0);
  });

  test("G 800 runs a deposited load until RTS", function () {
    const cpu = createCpu();
    handleLine(cpu, "800: A9 42 60");

    const result = handleLine(cpu, "G 800");

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0000);
    assert.equal(cpu.cycles, 8);
    assert.deepEqual(result.lines, ["A=$42 N=0 Z=0 PC=$0000 CYC=8"]);
    assert.equal(result.error, undefined);
  });

  test("800G runs a deposited load until RTS", function () {
    const cpu = createCpu();
    handleLine(cpu, "800: A9 00 60");

    const result = handleLine(cpu, "800G");

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.z, true);
    assert.equal(cpu.pc, 0x0000);
    assert.deepEqual(result.lines, ["A=$00 N=0 Z=1 PC=$0000 CYC=8"]);
  });

  test("GO stops on BRK and reports it", function () {
    const cpu = createCpu();
    handleLine(cpu, "800: A9 42 00");

    const result = handleLine(cpu, "G 800");

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0803);
    assert.equal(cpu.cycles, 9);
    assert.deepEqual(result.lines, ["A=$42 N=0 Z=0 PC=$0803 CYC=9"]);
    assert.equal(result.error.message, "BRK stopped execution");
  });

  test("GO stops on an unknown opcode", function () {
    const cpu = createCpu();
    handleLine(cpu, "800: A9 42 EA");

    const result = handleLine(cpu, "G 800");

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0802);
    assert.equal(cpu.cycles, 2);
    assert.equal(result.error.message, "unimplemented opcode $EA");
  });

  test("rejects G without an address", function () {
    const cpu = createCpu();

    const result = handleLine(cpu, "G");

    assert.equal(result.error.message, "invalid command: G");
    assert.equal(cpu.a, 0);
    assert.equal(cpu.cycles, 0);
  });

  test("quits on X, q, quit, and exit", function () {
    const cpu = createCpu();

    assert.equal(handleLine(cpu, "X").quit, true);
    assert.equal(handleLine(cpu, "q").quit, true);
    assert.equal(handleLine(cpu, "quit").quit, true);
    assert.equal(handleLine(cpu, "exit").quit, true);
  });
});
