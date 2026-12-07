/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu, executeBytes, formatState, parseHexBytes} from "../cpu.js";

describe("LDA #oper", function () {
  test("loads the operand and clears N and Z", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa9, 0x42]);

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, false);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.memory[0], 0xa9);
    assert.equal(cpu.memory[1], 0x42);
  });

  test("sets Z when the operand is zero", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa9, 0x00]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, true);
  });

  test("sets N when bit 7 of the operand is set", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa9, 0x80]);

    assert.equal(cpu.a, 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
  });

  test("runs each instruction in order", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa9, 0x01, 0xa9, 0x02]);

    assert.equal(cpu.a, 0x02);
    assert.equal(cpu.pc, 0x0004);
    assert.deepEqual([...cpu.memory.subarray(0, 4)], [0xa9, 0x01, 0xa9, 0x02]);
  });

  test("wraps the program counter and the operand byte at the end of memory", function () {
    const cpu = createCpu();
    cpu.pc = 0xffff;

    executeBytes(cpu, [0xa9, 0x42]);

    assert.equal(cpu.memory[0xffff], 0xa9);
    assert.equal(cpu.memory[0], 0x42);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0001);
  });

  test("leaves the processor unchanged when the operand byte is missing", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.pc = 0x0100;

    assert.throws(() => executeBytes(cpu, [0xa9]), /incomplete LDA #oper/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0x0100);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0x0100], 0);
  });

  test("leaves the processor unchanged when an opcode is unimplemented", function () {
    const cpu = createCpu();

    assert.throws(() => executeBytes(cpu, [0xa9, 0x01, 0xea]), /unimplemented opcode \$EA/);
    assert.equal(cpu.a, 0);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0], 0);
  });
});

describe("STA zero page", function () {
  test("stores a nonzero accumulator and keeps the flags", function () {
    const cpu = createCpu();
    cpu.a = 0x42;

    executeBytes(cpu, [0x85, 0x10]);

    assert.equal(cpu.memory[0x0010], 0x42);
    assert.equal(cpu.memory[0], 0x85);
    assert.equal(cpu.memory[1], 0x10);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, false);
    assert.equal(cpu.pc, 0x0002);
  });

  test("stores zero without changing flags", function () {
    const cpu = createCpu();
    cpu.a = 0x00;
    cpu.n = true;
    cpu.z = false;

    executeBytes(cpu, [0x85, 0x01]);

    assert.equal(cpu.memory[0x0001], 0x00);
    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
  });

  test("stores to the last zero-page address", function () {
    const cpu = createCpu();
    cpu.a = 0x7f;

    executeBytes(cpu, [0x85, 0xff]);

    assert.equal(cpu.memory[0x00ff], 0x7f);
    assert.equal(cpu.a, 0x7f);
  });

  test("stores after the operand has been captured at the end of memory", function () {
    const cpu = createCpu();
    cpu.pc = 0xffff;
    cpu.a = 0x99;

    executeBytes(cpu, [0x85, 0x00]);

    assert.equal(cpu.memory[0xffff], 0x85);
    assert.equal(cpu.memory[0x0000], 0x99);
    assert.equal(cpu.pc, 0x0001);
  });

  test("leaves the processor unchanged when the operand byte is missing", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.pc = 0x0100;
    cpu.cycles = 2;

    assert.throws(() => executeBytes(cpu, [0x85]), /incomplete STA zero page/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0x0100);
    assert.equal(cpu.cycles, 2);
    assert.equal(cpu.memory[0x0100], 0);
  });
});

describe("LDA zero page", function () {
  test("loads a value with bit 7 set and leaves memory unchanged", function () {
    const cpu = createCpu();
    cpu.pc = 0x0200;
    cpu.memory[0x0020] = 0x80;

    executeBytes(cpu, [0xa5, 0x20]);

    assert.equal(cpu.a, 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.memory[0x0020], 0x80);
    assert.equal(cpu.memory[0x0200], 0xa5);
    assert.equal(cpu.memory[0x0201], 0x20);
    assert.equal(cpu.pc, 0x0202);
  });

  test("loads zero from a zero-page address the instruction does not occupy", function () {
    const cpu = createCpu();
    cpu.pc = 0x0200;
    cpu.a = 0xff;
    cpu.memory[0x0000] = 0x00;

    executeBytes(cpu, [0xa5, 0x00]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, true);
    assert.equal(cpu.memory[0x0000], 0x00);
  });

  test("leaves the processor unchanged when the operand byte is missing", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.pc = 0x0100;

    assert.throws(() => executeBytes(cpu, [0xa5]), /incomplete LDA zero page/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0x0100);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0x0100], 0);
  });
});

describe("instruction cycles", function () {
  test("starts at zero", function () {
    assert.equal(createCpu().cycles, 0);
  });

  test("charges two cycles for immediate load and three for zero-page load and store", function () {
    const immediate = createCpu();
    executeBytes(immediate, [0xa9, 0x42]);
    assert.equal(immediate.cycles, 2);

    const load = createCpu();
    executeBytes(load, [0xa5, 0x10]);
    assert.equal(load.cycles, 3);

    const store = createCpu();
    executeBytes(store, [0x85, 0x10]);
    assert.equal(store.cycles, 3);
  });

  test("accumulates across instructions and executions", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa9, 0x42, 0x85, 0x10]);
    executeBytes(cpu, [0xa5, 0x10]);

    assert.equal(cpu.cycles, 8);
    assert.equal(cpu.a, 0x42);
  });
});

describe("parseHexBytes", function () {
  test("parses separated hex bytes with optional prefixes", function () {
    assert.deepEqual(parseHexBytes("  A9, $42 0x80\n"), [0xa9, 0x42, 0x80]);
  });

  test("rejects a token that is not one byte", function () {
    assert.throws(() => parseHexBytes("A942"), /invalid byte: A942/);
  });
});

describe("formatState", function () {
  test("prints the accumulator, flags, and program counter", function () {
    const cpu = createCpu();
    executeBytes(cpu, [0xa9, 0x00]);

    assert.equal(formatState(cpu), "A=$00 N=0 Z=1 PC=$0002 CYC=2");
  });
});
