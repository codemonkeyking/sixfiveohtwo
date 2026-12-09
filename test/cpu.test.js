/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {opcodes as branchOpcodes} from "../cpu/branches.js";
import {opcodes as controlOpcodes} from "../cpu/control.js";
import {opcodes as flagOpcodes} from "../cpu/flags.js";
import {opcodes as mathOpcodes} from "../cpu/math.js";
import {opcodes as registerOpcodes} from "../cpu/registers.js";
import {callFromMemory, createCpu, disassemble, executeBytes, formatState, parseHexBytes, runFromMemory} from "../cpu.js";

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

    assert.throws(() => executeBytes(cpu, [0xa9, 0x01, 0x02]), /unimplemented opcode \$02/);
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

describe("absolute LDA and STA", function () {
  test("STA writes $2000 and LDA reads it back", function () {
    const store = createCpu();
    store.a = 0x42;
    store.n = false;
    store.z = false;

    executeBytes(store, [0x8d, 0x00, 0x20]);

    assert.equal(store.memory[0x2000], 0x42);
    assert.equal(store.a, 0x42);
    assert.equal(store.n, false);
    assert.equal(store.z, false);
    assert.equal(store.pc, 0x0003);
    assert.equal(store.cycles, 4);

    const load = createCpu();
    load.memory[0x2000] = 0x80;

    executeBytes(load, [0xad, 0x00, 0x20]);

    assert.equal(load.a, 0x80);
    assert.equal(load.n, true);
    assert.equal(load.z, false);
    assert.equal(load.memory[0x2000], 0x80);
    assert.equal(load.pc, 0x0003);
    assert.equal(load.cycles, 4);
  });

  test("LDA of zero from $2000 sets Z", function () {
    const cpu = createCpu();
    cpu.memory[0x2000] = 0x00;

    executeBytes(cpu, [0xad, 0x00, 0x20]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.z, true);
    assert.equal(cpu.n, false);
  });

  test("STA wraps instruction bytes at the end of memory", function () {
    const cpu = createCpu();
    cpu.pc = 0xffff;
    cpu.a = 0x99;

    executeBytes(cpu, [0x8d, 0x00, 0x20]);

    assert.equal(cpu.memory[0xffff], 0x8d);
    assert.equal(cpu.memory[0x0000], 0x00);
    assert.equal(cpu.memory[0x0001], 0x20);
    assert.equal(cpu.memory[0x2000], 0x99);
    assert.equal(cpu.pc, 0x0002);
  });

  test("leaves the processor unchanged when absolute operands are missing", function () {
    const none = createCpu();
    none.a = 0x11;
    none.pc = 0x0800;

    assert.throws(function () {
      executeBytes(none, [0xad]);
    }, /incomplete LDA absolute/);
    assert.equal(none.a, 0x11);
    assert.equal(none.pc, 0x0800);
    assert.equal(none.cycles, 0);
    assert.equal(none.memory[0x0800], 0);

    const partial = createCpu();
    partial.a = 0x11;
    partial.pc = 0x0800;

    assert.throws(function () {
      executeBytes(partial, [0xad, 0x00]);
    }, /incomplete LDA absolute/);
    assert.equal(partial.a, 0x11);
    assert.equal(partial.pc, 0x0800);
    assert.equal(partial.cycles, 0);
    assert.equal(partial.memory[0x0800], 0);
    assert.equal(partial.memory[0x0801], 0);

    const sta = createCpu();
    sta.a = 0x11;
    sta.pc = 0x0800;

    assert.throws(function () {
      executeBytes(sta, [0x8d, 0x00]);
    }, /incomplete STA absolute/);
    assert.equal(sta.a, 0x11);
    assert.equal(sta.pc, 0x0800);
    assert.equal(sta.memory[0x0800], 0);
  });
});

describe("ADC", function () {
  test("adds with carry clear", function () {
    const cpu = createCpu();
    cpu.a = 0x01;

    executeBytes(cpu, [0x69, 0x01]);

    assert.equal(cpu.a, 0x02);
    assert.equal(cpu.c, false);
    assert.equal(cpu.v, false);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 2);
  });

  test("add of $FF+$01 sets carry and Z", function () {
    const cpu = createCpu();
    cpu.a = 0xff;

    executeBytes(cpu, [0x69, 0x01]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.c, true);
    assert.equal(cpu.z, true);
    assert.equal(cpu.v, false);
  });

  test("includes incoming carry", function () {
    const cpu = createCpu();
    cpu.a = 0x00;
    cpu.c = true;

    executeBytes(cpu, [0x69, 0x00]);

    assert.equal(cpu.a, 0x01);
    assert.equal(cpu.c, false);
  });

  test("positive plus positive sets overflow", function () {
    const cpu = createCpu();
    cpu.a = 0x7f;

    executeBytes(cpu, [0x69, 0x01]);

    assert.equal(cpu.a, 0x80);
    assert.equal(cpu.v, true);
    assert.equal(cpu.n, true);
    assert.equal(cpu.c, false);
  });

  test("negative plus negative sets overflow", function () {
    const cpu = createCpu();
    cpu.a = 0x80;

    executeBytes(cpu, [0x69, 0x80]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.v, true);
    assert.equal(cpu.c, true);
    assert.equal(cpu.z, true);
  });

  test("zero page and absolute leave source memory", function () {
    const zp = createCpu();
    zp.a = 0x01;
    zp.memory[0x10] = 0x02;

    executeBytes(zp, [0x65, 0x10]);

    assert.equal(zp.a, 0x03);
    assert.equal(zp.memory[0x10], 0x02);
    assert.equal(zp.pc, 0x0002);
    assert.equal(zp.cycles, 3);

    const abs = createCpu();
    abs.a = 0x01;
    abs.memory[0x2000] = 0x02;

    executeBytes(abs, [0x6d, 0x00, 0x20]);

    assert.equal(abs.a, 0x03);
    assert.equal(abs.memory[0x2000], 0x02);
    assert.equal(abs.pc, 0x0003);
    assert.equal(abs.cycles, 4);
  });

  test("leaves the processor unchanged when the operand is missing", function () {
    const cpu = createCpu();
    cpu.a = 0x11;

    assert.throws(function () {
      executeBytes(cpu, [0x69]);
    }, /incomplete ADC #oper/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0], 0);
  });
});

describe("SBC", function () {
  test("subtracts with carry set", function () {
    const cpu = createCpu();
    cpu.a = 0x03;
    cpu.c = true;

    executeBytes(cpu, [0xe9, 0x01]);

    assert.equal(cpu.a, 0x02);
    assert.equal(cpu.c, true);
    assert.equal(cpu.v, false);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 2);
  });

  test("subtract with carry clear borrows", function () {
    const cpu = createCpu();
    cpu.a = 0x00;
    cpu.c = false;

    executeBytes(cpu, [0xe9, 0x00]);

    assert.equal(cpu.a, 0xff);
    assert.equal(cpu.c, false);
    assert.equal(cpu.n, true);
  });

  test("subtract equal with carry set", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    cpu.c = true;

    executeBytes(cpu, [0xe9, 0x42]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.c, true);
    assert.equal(cpu.z, true);
  });

  test("negative minus positive sets overflow", function () {
    const cpu = createCpu();
    cpu.a = 0x80;
    cpu.c = true;

    executeBytes(cpu, [0xe9, 0x01]);

    assert.equal(cpu.a, 0x7f);
    assert.equal(cpu.v, true);
    assert.equal(cpu.c, true);
  });

  test("zero page and absolute leave source memory", function () {
    const zp = createCpu();
    zp.a = 0x05;
    zp.c = true;
    zp.memory[0x10] = 0x02;

    executeBytes(zp, [0xe5, 0x10]);

    assert.equal(zp.a, 0x03);
    assert.equal(zp.memory[0x10], 0x02);
    assert.equal(zp.pc, 0x0002);
    assert.equal(zp.cycles, 3);

    const abs = createCpu();
    abs.a = 0x05;
    abs.c = true;
    abs.memory[0x2000] = 0x02;

    executeBytes(abs, [0xed, 0x00, 0x20]);

    assert.equal(abs.a, 0x03);
    assert.equal(abs.memory[0x2000], 0x02);
    assert.equal(abs.pc, 0x0003);
    assert.equal(abs.cycles, 4);
  });

  test("leaves the processor unchanged when absolute operands are missing", function () {
    const cpu = createCpu();
    cpu.a = 0x11;

    assert.throws(function () {
      executeBytes(cpu, [0xed, 0x00]);
    }, /incomplete SBC absolute/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0], 0);
  });
});

describe("CMP", function () {
  test("starts with carry clear", function () {
    assert.equal(createCpu().c, false);
  });

  test("immediate equal sets Z and carry", function () {
    const cpu = createCpu();
    cpu.a = 0x42;

    executeBytes(cpu, [0xc9, 0x42]);

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.z, true);
    assert.equal(cpu.c, true);
    assert.equal(cpu.n, false);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 2);
  });

  test("immediate greater sets carry and clears Z and N", function () {
    const cpu = createCpu();
    cpu.a = 0x42;

    executeBytes(cpu, [0xc9, 0x01]);

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.c, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.n, false);
  });

  test("immediate less clears carry and sets N", function () {
    const cpu = createCpu();
    cpu.a = 0x01;

    executeBytes(cpu, [0xc9, 0x02]);

    assert.equal(cpu.a, 0x01);
    assert.equal(cpu.c, false);
    assert.equal(cpu.z, false);
    assert.equal(cpu.n, true);
  });

  test("zero page equal leaves memory and A", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    cpu.memory[0x10] = 0x42;

    executeBytes(cpu, [0xc5, 0x10]);

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.memory[0x10], 0x42);
    assert.equal(cpu.z, true);
    assert.equal(cpu.c, true);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 3);
  });

  test("leaves the processor unchanged when the operand byte is missing", function () {
    const cpu = createCpu();
    cpu.a = 0x11;

    assert.throws(function () {
      executeBytes(cpu, [0xc9]);
    }, /incomplete CMP #oper/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.c, false);
    assert.equal(cpu.memory[0], 0);
  });
});

describe("indexed ADC and SBC", function () {
  test("ADC zp,X adds a table byte", function () {
    const cpu = createCpu();
    cpu.a = 0x01;
    cpu.x = 0x01;
    cpu.memory[0x11] = 0x02;

    executeBytes(cpu, [0x75, 0x10]);

    assert.equal(cpu.a, 0x03);
    assert.equal(cpu.memory[0x11], 0x02);
    assert.equal(cpu.cycles, 4);
  });

  test("ADC abs,X page cross costs five cycles", function () {
    const cpu = createCpu();
    cpu.a = 0x01;
    cpu.x = 0x01;
    cpu.memory[0x2100] = 0x02;

    executeBytes(cpu, [0x7d, 0xff, 0x20]);

    assert.equal(cpu.a, 0x03);
    assert.equal(cpu.cycles, 5);
  });

  test("ADC abs,Y and (ind,X) add memory", function () {
    const absy = createCpu();
    absy.a = 0x01;
    absy.y = 0x01;
    absy.memory[0x2001] = 0x02;
    executeBytes(absy, [0x79, 0x00, 0x20]);
    assert.equal(absy.a, 0x03);

    const indx = createCpu();
    indx.a = 0x01;
    indx.x = 0x01;
    indx.memory[0x11] = 0x00;
    indx.memory[0x12] = 0x20;
    indx.memory[0x2000] = 0x02;
    executeBytes(indx, [0x61, 0x10]);
    assert.equal(indx.a, 0x03);
    assert.equal(indx.cycles, 6);
  });

  test("ADC (ind),Y adds a pointer offset", function () {
    const cpu = createCpu();
    cpu.a = 0x01;
    cpu.y = 0x01;
    cpu.memory[0x10] = 0x00;
    cpu.memory[0x11] = 0x20;
    cpu.memory[0x2001] = 0x02;

    executeBytes(cpu, [0x71, 0x10]);

    assert.equal(cpu.a, 0x03);
  });

  test("SBC zp,X subtracts a table byte", function () {
    const cpu = createCpu();
    cpu.a = 0x05;
    cpu.c = true;
    cpu.x = 0x01;
    cpu.memory[0x11] = 0x02;

    executeBytes(cpu, [0xf5, 0x10]);

    assert.equal(cpu.a, 0x03);
  });

  test("SBC abs,X abs,Y (ind,X) and (ind),Y subtract memory", function () {
    const absx = createCpu();
    absx.a = 0x05;
    absx.c = true;
    absx.x = 0x01;
    absx.memory[0x2001] = 0x02;
    executeBytes(absx, [0xfd, 0x00, 0x20]);
    assert.equal(absx.a, 0x03);

    const absy = createCpu();
    absy.a = 0x05;
    absy.c = true;
    absy.y = 0x01;
    absy.memory[0x2001] = 0x02;
    executeBytes(absy, [0xf9, 0x00, 0x20]);
    assert.equal(absy.a, 0x03);

    const indx = createCpu();
    indx.a = 0x05;
    indx.c = true;
    indx.pc = 0x0200;
    indx.memory[0x00] = 0x00;
    indx.memory[0x01] = 0x20;
    indx.memory[0x2000] = 0x02;
    executeBytes(indx, [0xe1, 0x00]);
    assert.equal(indx.a, 0x03);

    const indy = createCpu();
    indy.a = 0x05;
    indy.c = true;
    indy.y = 0x01;
    indy.memory[0x10] = 0x00;
    indy.memory[0x11] = 0x20;
    indy.memory[0x2001] = 0x02;
    executeBytes(indy, [0xf1, 0x10]);
    assert.equal(indy.a, 0x03);
  });

  test("leaves the processor unchanged when ADC abs,X is incomplete", function () {
    const cpu = createCpu();
    cpu.a = 0x11;

    assert.throws(function () {
      executeBytes(cpu, [0x7d, 0x00]);
    }, /incomplete ADC absolute,X/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0], 0);
  });
});

describe("indexed CMP CPX and CPY", function () {
  test("CMP absolute equal leaves A", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    cpu.memory[0x2000] = 0x42;

    executeBytes(cpu, [0xcd, 0x00, 0x20]);

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.z, true);
    assert.equal(cpu.c, true);
    assert.equal(cpu.pc, 0x0003);
  });

  test("CMP zp,X less than leaves A", function () {
    const cpu = createCpu();
    cpu.a = 0x01;
    cpu.x = 0x01;
    cpu.memory[0x11] = 0x02;

    executeBytes(cpu, [0xd5, 0x10]);

    assert.equal(cpu.a, 0x01);
    assert.equal(cpu.c, false);
  });

  test("CMP abs,X abs,Y (ind,X) and (ind),Y compare A", function () {
    const absx = createCpu();
    absx.a = 0x42;
    absx.x = 0x01;
    absx.memory[0x2001] = 0x42;
    executeBytes(absx, [0xdd, 0x00, 0x20]);
    assert.equal(absx.z, true);

    const absy = createCpu();
    absy.a = 0x42;
    absy.y = 0x01;
    absy.memory[0x2001] = 0x42;
    executeBytes(absy, [0xd9, 0x00, 0x20]);
    assert.equal(absy.z, true);

    const indx = createCpu();
    indx.a = 0x42;
    indx.pc = 0x0200;
    indx.memory[0x00] = 0x00;
    indx.memory[0x01] = 0x20;
    indx.memory[0x2000] = 0x42;
    executeBytes(indx, [0xc1, 0x00]);
    assert.equal(indx.a, 0x42);
    assert.equal(indx.z, true);

    const indy = createCpu();
    indy.a = 0x01;
    indy.y = 0x01;
    indy.memory[0x10] = 0x00;
    indy.memory[0x11] = 0x20;
    indy.memory[0x2001] = 0x02;
    executeBytes(indy, [0xd1, 0x10]);
    assert.equal(indy.a, 0x01);
    assert.equal(indy.c, false);
  });

  test("CPX immediate equal leaves X", function () {
    const cpu = createCpu();
    cpu.x = 0x42;

    executeBytes(cpu, [0xe0, 0x42]);

    assert.equal(cpu.x, 0x42);
    assert.equal(cpu.z, true);
    assert.equal(cpu.c, true);
  });

  test("CPY zero page less than leaves Y", function () {
    const cpu = createCpu();
    cpu.y = 0x01;
    cpu.memory[0x10] = 0x02;

    executeBytes(cpu, [0xc4, 0x10]);

    assert.equal(cpu.y, 0x01);
    assert.equal(cpu.c, false);
    assert.equal(cpu.n, true);
  });

  test("CPX zp abs and CPY immediate abs", function () {
    const cpxZp = createCpu();
    cpxZp.x = 0x42;
    cpxZp.memory[0x10] = 0x42;
    executeBytes(cpxZp, [0xe4, 0x10]);
    assert.equal(cpxZp.z, true);

    const cpxAbs = createCpu();
    cpxAbs.x = 0x42;
    cpxAbs.memory[0x2000] = 0x42;
    executeBytes(cpxAbs, [0xec, 0x00, 0x20]);
    assert.equal(cpxAbs.z, true);

    const cpyImm = createCpu();
    cpyImm.y = 0x42;
    executeBytes(cpyImm, [0xc0, 0x42]);
    assert.equal(cpyImm.z, true);

    const cpyAbs = createCpu();
    cpyAbs.y = 0x42;
    cpyAbs.memory[0x2000] = 0x42;
    executeBytes(cpyAbs, [0xcc, 0x00, 0x20]);
    assert.equal(cpyAbs.y, 0x42);
    assert.equal(cpyAbs.z, true);
  });

  test("leaves the processor unchanged when CPX has no operand", function () {
    const cpu = createCpu();
    cpu.x = 0x11;

    assert.throws(function () {
      executeBytes(cpu, [0xe0]);
    }, /incomplete CPX #oper/);
    assert.equal(cpu.x, 0x11);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.cycles, 0);
  });
});

describe("AND ORA EOR and BIT", function () {
  test("AND ORA and EOR immediate set N and Z without changing C or V", function () {
    const andCpu = createCpu();
    andCpu.a = 0xf0;
    executeBytes(andCpu, [0x29, 0x0f]);
    assert.equal(andCpu.a, 0x00);
    assert.equal(andCpu.z, true);
    assert.equal(andCpu.c, false);
    assert.equal(andCpu.v, false);
    assert.equal(andCpu.cycles, 2);

    const ora = createCpu();
    ora.a = 0x0f;
    executeBytes(ora, [0x09, 0xf0]);
    assert.equal(ora.a, 0xff);
    assert.equal(ora.n, true);

    const eor = createCpu();
    eor.a = 0xff;
    executeBytes(eor, [0x49, 0x0f]);
    assert.equal(eor.a, 0xf0);
    assert.equal(eor.n, true);
  });

  test("AND zero page leaves the source byte", function () {
    const cpu = createCpu();
    cpu.a = 0xff;
    cpu.memory[0x10] = 0x0f;

    executeBytes(cpu, [0x25, 0x10]);

    assert.equal(cpu.a, 0x0f);
    assert.equal(cpu.memory[0x10], 0x0f);
  });

  test("ORA (ind),Y and remaining AND EOR modes", function () {
    const ora = createCpu();
    ora.a = 0x00;
    ora.y = 0x01;
    ora.memory[0x10] = 0x00;
    ora.memory[0x11] = 0x20;
    ora.memory[0x2001] = 0x80;
    executeBytes(ora, [0x11, 0x10]);
    assert.equal(ora.a, 0x80);
    assert.equal(ora.n, true);

    const andZpx = createCpu();
    andZpx.a = 0xff;
    andZpx.x = 0x01;
    andZpx.memory[0x11] = 0x0f;
    executeBytes(andZpx, [0x35, 0x10]);
    assert.equal(andZpx.a, 0x0f);

    const andAbs = createCpu();
    andAbs.a = 0xff;
    andAbs.memory[0x2000] = 0x0f;
    executeBytes(andAbs, [0x2d, 0x00, 0x20]);
    assert.equal(andAbs.a, 0x0f);

    const andAbsx = createCpu();
    andAbsx.a = 0xff;
    andAbsx.x = 0x01;
    andAbsx.memory[0x2100] = 0x0f;
    executeBytes(andAbsx, [0x3d, 0xff, 0x20]);
    assert.equal(andAbsx.a, 0x0f);
    assert.equal(andAbsx.cycles, 5);

    const andAbsy = createCpu();
    andAbsy.a = 0xff;
    andAbsy.y = 0x01;
    andAbsy.memory[0x2001] = 0x0f;
    executeBytes(andAbsy, [0x39, 0x00, 0x20]);
    assert.equal(andAbsy.a, 0x0f);

    const andIndx = createCpu();
    andIndx.a = 0xff;
    andIndx.pc = 0x0200;
    andIndx.memory[0x00] = 0x00;
    andIndx.memory[0x01] = 0x20;
    andIndx.memory[0x2000] = 0x0f;
    executeBytes(andIndx, [0x21, 0x00]);
    assert.equal(andIndx.a, 0x0f);

    const andIndy = createCpu();
    andIndy.a = 0xff;
    andIndy.y = 0x01;
    andIndy.memory[0x10] = 0x00;
    andIndy.memory[0x11] = 0x20;
    andIndy.memory[0x2001] = 0x0f;
    executeBytes(andIndy, [0x31, 0x10]);
    assert.equal(andIndy.a, 0x0f);

    const eorZp = createCpu();
    eorZp.a = 0xff;
    eorZp.memory[0x10] = 0x0f;
    executeBytes(eorZp, [0x45, 0x10]);
    assert.equal(eorZp.a, 0xf0);

    const eorZpx = createCpu();
    eorZpx.a = 0xff;
    eorZpx.x = 0x01;
    eorZpx.memory[0x11] = 0x0f;
    executeBytes(eorZpx, [0x55, 0x10]);
    assert.equal(eorZpx.a, 0xf0);

    const eorAbs = createCpu();
    eorAbs.a = 0xff;
    eorAbs.memory[0x2000] = 0x0f;
    executeBytes(eorAbs, [0x4d, 0x00, 0x20]);
    assert.equal(eorAbs.a, 0xf0);

    const eorAbsx = createCpu();
    eorAbsx.a = 0xff;
    eorAbsx.x = 0x01;
    eorAbsx.memory[0x2001] = 0x0f;
    executeBytes(eorAbsx, [0x5d, 0x00, 0x20]);
    assert.equal(eorAbsx.a, 0xf0);

    const eorAbsy = createCpu();
    eorAbsy.a = 0xff;
    eorAbsy.y = 0x01;
    eorAbsy.memory[0x2001] = 0x0f;
    executeBytes(eorAbsy, [0x59, 0x00, 0x20]);
    assert.equal(eorAbsy.a, 0xf0);

    const eorIndx = createCpu();
    eorIndx.a = 0xff;
    eorIndx.pc = 0x0200;
    eorIndx.memory[0x00] = 0x00;
    eorIndx.memory[0x01] = 0x20;
    eorIndx.memory[0x2000] = 0x0f;
    executeBytes(eorIndx, [0x41, 0x00]);
    assert.equal(eorIndx.a, 0xf0);

    const eorIndy = createCpu();
    eorIndy.a = 0xff;
    eorIndy.y = 0x01;
    eorIndy.memory[0x10] = 0x00;
    eorIndy.memory[0x11] = 0x20;
    eorIndy.memory[0x2001] = 0x0f;
    executeBytes(eorIndy, [0x51, 0x10]);
    assert.equal(eorIndy.a, 0xf0);

    const oraZp = createCpu();
    oraZp.a = 0x0f;
    oraZp.memory[0x10] = 0xf0;
    executeBytes(oraZp, [0x05, 0x10]);
    assert.equal(oraZp.a, 0xff);

    const oraZpx = createCpu();
    oraZpx.a = 0x0f;
    oraZpx.x = 0x01;
    oraZpx.memory[0x11] = 0xf0;
    executeBytes(oraZpx, [0x15, 0x10]);
    assert.equal(oraZpx.a, 0xff);

    const oraAbs = createCpu();
    oraAbs.a = 0x0f;
    oraAbs.memory[0x2000] = 0xf0;
    executeBytes(oraAbs, [0x0d, 0x00, 0x20]);
    assert.equal(oraAbs.a, 0xff);

    const oraAbsx = createCpu();
    oraAbsx.a = 0x0f;
    oraAbsx.x = 0x01;
    oraAbsx.memory[0x2001] = 0xf0;
    executeBytes(oraAbsx, [0x1d, 0x00, 0x20]);
    assert.equal(oraAbsx.a, 0xff);

    const oraAbsy = createCpu();
    oraAbsy.a = 0x0f;
    oraAbsy.y = 0x01;
    oraAbsy.memory[0x2001] = 0xf0;
    executeBytes(oraAbsy, [0x19, 0x00, 0x20]);
    assert.equal(oraAbsy.a, 0xff);

    const oraIndx = createCpu();
    oraIndx.a = 0x0f;
    oraIndx.pc = 0x0200;
    oraIndx.memory[0x00] = 0x00;
    oraIndx.memory[0x01] = 0x20;
    oraIndx.memory[0x2000] = 0xf0;
    executeBytes(oraIndx, [0x01, 0x00]);
    assert.equal(oraIndx.a, 0xff);
  });

  test("leaves the processor unchanged when AND has no operand", function () {
    const cpu = createCpu();
    cpu.a = 0x11;

    assert.throws(function () {
      executeBytes(cpu, [0x29]);
    }, /incomplete AND #oper/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0);
  });

  test("BIT zero page copies N and V and tests A and M", function () {
    const cpu = createCpu();
    cpu.a = 0x00;
    cpu.memory[0x10] = 0xc0;

    executeBytes(cpu, [0x24, 0x10]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.n, true);
    assert.equal(cpu.v, true);
    assert.equal(cpu.z, true);
    assert.equal(cpu.cycles, 3);
  });

  test("BIT absolute clears N V and Z when bit 0 matches", function () {
    const cpu = createCpu();
    cpu.a = 0x01;
    cpu.memory[0x2000] = 0x01;

    executeBytes(cpu, [0x2c, 0x00, 0x20]);

    assert.equal(cpu.z, false);
    assert.equal(cpu.n, false);
    assert.equal(cpu.v, false);
    assert.equal(cpu.a, 0x01);
    assert.equal(cpu.cycles, 4);
  });

  test("leaves the processor unchanged when BIT has no operand", function () {
    const cpu = createCpu();
    cpu.a = 0x11;

    assert.throws(function () {
      executeBytes(cpu, [0x24]);
    }, /incomplete BIT zero page/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0);
  });
});

describe("shifts rotates and increment", function () {
  test("ASL A shifts $80 to $00 and sets carry", function () {
    const cpu = createCpu();
    cpu.a = 0x80;

    executeBytes(cpu, [0x0a]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.c, true);
    assert.equal(cpu.z, true);
    assert.equal(cpu.cycles, 2);
  });

  test("LSR ROL and ROR A through carry", function () {
    const lsr = createCpu();
    lsr.a = 0x01;
    executeBytes(lsr, [0x4a]);
    assert.equal(lsr.a, 0x00);
    assert.equal(lsr.c, true);

    const rol = createCpu();
    rol.a = 0x80;
    rol.c = true;
    executeBytes(rol, [0x2a]);
    assert.equal(rol.a, 0x01);
    assert.equal(rol.c, true);

    const ror = createCpu();
    ror.a = 0x01;
    ror.c = true;
    executeBytes(ror, [0x6a]);
    assert.equal(ror.a, 0x80);
    assert.equal(ror.c, true);
    assert.equal(ror.n, true);
  });

  test("ASL zero page writes back", function () {
    const cpu = createCpu();
    cpu.memory[0x10] = 0x40;

    executeBytes(cpu, [0x06, 0x10]);

    assert.equal(cpu.memory[0x10], 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.c, false);
    assert.equal(cpu.cycles, 5);
  });

  test("ROR abs,X writes across a page in seven cycles", function () {
    const cpu = createCpu();
    cpu.x = 0x01;
    cpu.memory[0x2100] = 0x01;

    executeBytes(cpu, [0x7e, 0xff, 0x20]);

    assert.equal(cpu.memory[0x2100], 0x00);
    assert.equal(cpu.c, true);
    assert.equal(cpu.cycles, 7);
    assert.equal(cpu.pc, 0x0003);
  });

  test("remaining memory shifts", function () {
    const aslZpx = createCpu();
    aslZpx.x = 0x01;
    aslZpx.memory[0x11] = 0x01;
    executeBytes(aslZpx, [0x16, 0x10]);
    assert.equal(aslZpx.memory[0x11], 0x02);

    const aslAbs = createCpu();
    aslAbs.memory[0x2000] = 0x01;
    executeBytes(aslAbs, [0x0e, 0x00, 0x20]);
    assert.equal(aslAbs.memory[0x2000], 0x02);
    assert.equal(aslAbs.cycles, 6);

    const aslAbsx = createCpu();
    aslAbsx.x = 0x01;
    aslAbsx.memory[0x2100] = 0x01;
    executeBytes(aslAbsx, [0x1e, 0xff, 0x20]);
    assert.equal(aslAbsx.memory[0x2100], 0x02);
    assert.equal(aslAbsx.cycles, 7);

    const lsrZp = createCpu();
    lsrZp.memory[0x10] = 0x02;
    executeBytes(lsrZp, [0x46, 0x10]);
    assert.equal(lsrZp.memory[0x10], 0x01);

    const lsrZpx = createCpu();
    lsrZpx.x = 0x01;
    lsrZpx.memory[0x11] = 0x02;
    executeBytes(lsrZpx, [0x56, 0x10]);
    assert.equal(lsrZpx.memory[0x11], 0x01);

    const lsrAbs = createCpu();
    lsrAbs.memory[0x2000] = 0x02;
    executeBytes(lsrAbs, [0x4e, 0x00, 0x20]);
    assert.equal(lsrAbs.memory[0x2000], 0x01);

    const lsrAbsx = createCpu();
    lsrAbsx.x = 0x01;
    lsrAbsx.memory[0x2001] = 0x02;
    executeBytes(lsrAbsx, [0x5e, 0x00, 0x20]);
    assert.equal(lsrAbsx.memory[0x2001], 0x01);

    const rolZp = createCpu();
    rolZp.memory[0x10] = 0x80;
    rolZp.c = true;
    executeBytes(rolZp, [0x26, 0x10]);
    assert.equal(rolZp.memory[0x10], 0x01);

    const rolZpx = createCpu();
    rolZpx.x = 0x01;
    rolZpx.memory[0x11] = 0x01;
    executeBytes(rolZpx, [0x36, 0x10]);
    assert.equal(rolZpx.memory[0x11], 0x02);

    const rolAbs = createCpu();
    rolAbs.memory[0x2000] = 0x01;
    executeBytes(rolAbs, [0x2e, 0x00, 0x20]);
    assert.equal(rolAbs.memory[0x2000], 0x02);

    const rolAbsx = createCpu();
    rolAbsx.x = 0x01;
    rolAbsx.memory[0x2001] = 0x01;
    executeBytes(rolAbsx, [0x3e, 0x00, 0x20]);
    assert.equal(rolAbsx.memory[0x2001], 0x02);

    const rorZp = createCpu();
    rorZp.memory[0x10] = 0x02;
    executeBytes(rorZp, [0x66, 0x10]);
    assert.equal(rorZp.memory[0x10], 0x01);

    const rorZpx = createCpu();
    rorZpx.x = 0x01;
    rorZpx.memory[0x11] = 0x02;
    executeBytes(rorZpx, [0x76, 0x10]);
    assert.equal(rorZpx.memory[0x11], 0x01);

    const rorAbs = createCpu();
    rorAbs.memory[0x2000] = 0x02;
    executeBytes(rorAbs, [0x6e, 0x00, 0x20]);
    assert.equal(rorAbs.memory[0x2000], 0x01);
  });

  test("leaves the processor unchanged when ASL zp has no operand", function () {
    const cpu = createCpu();
    cpu.memory[0x10] = 0x01;

    assert.throws(function () {
      executeBytes(cpu, [0x06]);
    }, /incomplete ASL zero page/);
    assert.equal(cpu.memory[0x10], 0x01);
    assert.equal(cpu.pc, 0);
  });

  test("INC zero page sets N without changing carry", function () {
    const cpu = createCpu();
    cpu.memory[0x10] = 0x7f;

    executeBytes(cpu, [0xe6, 0x10]);

    assert.equal(cpu.memory[0x10], 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.c, false);
    assert.equal(cpu.cycles, 5);
  });

  test("DEC abs,X wraps across a page", function () {
    const cpu = createCpu();
    cpu.x = 0x01;
    cpu.memory[0x2100] = 0x00;

    executeBytes(cpu, [0xde, 0xff, 0x20]);

    assert.equal(cpu.memory[0x2100], 0xff);
    assert.equal(cpu.n, true);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 7);
  });

  test("remaining INC and DEC modes", function () {
    const incZpx = createCpu();
    incZpx.x = 0x01;
    incZpx.memory[0x11] = 0x01;
    executeBytes(incZpx, [0xf6, 0x10]);
    assert.equal(incZpx.memory[0x11], 0x02);

    const incAbs = createCpu();
    incAbs.memory[0x2000] = 0x01;
    executeBytes(incAbs, [0xee, 0x00, 0x20]);
    assert.equal(incAbs.memory[0x2000], 0x02);
    assert.equal(incAbs.cycles, 6);

    const incAbsx = createCpu();
    incAbsx.x = 0x01;
    incAbsx.memory[0x2001] = 0x01;
    executeBytes(incAbsx, [0xfe, 0x00, 0x20]);
    assert.equal(incAbsx.memory[0x2001], 0x02);

    const decZp = createCpu();
    decZp.memory[0x10] = 0x02;
    executeBytes(decZp, [0xc6, 0x10]);
    assert.equal(decZp.memory[0x10], 0x01);

    const decZpx = createCpu();
    decZpx.x = 0x01;
    decZpx.memory[0x11] = 0x02;
    executeBytes(decZpx, [0xd6, 0x10]);
    assert.equal(decZpx.memory[0x11], 0x01);

    const decAbs = createCpu();
    decAbs.memory[0x2000] = 0x02;
    executeBytes(decAbs, [0xce, 0x00, 0x20]);
    assert.equal(decAbs.memory[0x2000], 0x01);
  });

  test("INX wraps and DEY INY DEX update index registers", function () {
    const inx = createCpu();
    inx.x = 0xff;
    executeBytes(inx, [0xe8]);
    assert.equal(inx.x, 0x00);
    assert.equal(inx.z, true);
    assert.equal(inx.pc, 0x0001);
    assert.equal(inx.cycles, 2);

    const dey = createCpu();
    dey.y = 0x01;
    executeBytes(dey, [0x88]);
    assert.equal(dey.y, 0x00);
    assert.equal(dey.z, true);

    const iny = createCpu();
    iny.y = 0xff;
    executeBytes(iny, [0xc8]);
    assert.equal(iny.y, 0x00);

    const dex = createCpu();
    dex.x = 0x01;
    executeBytes(dex, [0xca]);
    assert.equal(dex.x, 0x00);
  });

  test("leaves the processor unchanged when INC zp has no operand", function () {
    const cpu = createCpu();
    cpu.memory[0x10] = 0x01;

    assert.throws(function () {
      executeBytes(cpu, [0xe6]);
    }, /incomplete INC zero page/);
    assert.equal(cpu.memory[0x10], 0x01);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.cycles, 0);
  });

  test("incomplete INC abs,X adds no cycles", function () {
    const cpu = createCpu();
    cpu.cycles = 2;

    assert.throws(function () {
      executeBytes(cpu, [0xfe, 0x00]);
    }, /incomplete INC absolute,X/);
    assert.equal(cpu.cycles, 2);
  });
});

describe("status flags and NOP", function () {
  test("starts with overflow, D, and I clear", function () {
    const cpu = createCpu();
    assert.equal(cpu.v, false);
    assert.equal(cpu.d, false);
    assert.equal(cpu.i, false);
  });

  test("SEC then CLC toggles carry without changing A, N, Z, or V", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    cpu.n = true;
    cpu.z = true;
    cpu.v = true;

    executeBytes(cpu, [0x38]);
    assert.equal(cpu.c, true);
    assert.equal(cpu.pc, 0x0001);
    assert.equal(cpu.cycles, 2);

    executeBytes(cpu, [0x18]);
    assert.equal(cpu.c, false);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, true);
    assert.equal(cpu.v, true);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 4);
  });

  test("CLV clears seeded overflow and leaves carry", function () {
    const cpu = createCpu();
    cpu.v = true;
    cpu.c = true;
    cpu.a = 0x42;

    executeBytes(cpu, [0xb8]);

    assert.equal(cpu.v, false);
    assert.equal(cpu.c, true);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0001);
    assert.equal(cpu.cycles, 2);
  });

  test("NOP leaves A and flags and costs two cycles", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    cpu.n = true;
    cpu.z = true;
    cpu.c = true;
    cpu.v = true;
    cpu.s = 0xfe;

    executeBytes(cpu, [0xea]);

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, true);
    assert.equal(cpu.c, true);
    assert.equal(cpu.v, true);
    assert.equal(cpu.s, 0xfe);
    assert.equal(cpu.pc, 0x0001);
    assert.equal(cpu.cycles, 2);
    assert.equal(cpu.memory[0], 0xea);
  });

  test("accepts NOP in an executeBytes stream", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa9, 0x01, 0xea]);

    assert.equal(cpu.a, 0x01);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 4);
    assert.equal(cpu.memory[2], 0xea);
  });
});

describe("BEQ and BNE", function () {
  test("BEQ taken from $0800 with offset $02", function () {
    const cpu = createCpu();
    cpu.z = true;
    cpu.pc = 0x0800;

    executeBytes(cpu, [0xf0, 0x02]);

    assert.equal(cpu.pc, 0x0804);
    assert.equal(cpu.z, true);
    assert.equal(cpu.cycles, 3);
  });

  test("BEQ not taken from $0800 with offset $02", function () {
    const cpu = createCpu();
    cpu.z = false;
    cpu.pc = 0x0800;

    executeBytes(cpu, [0xf0, 0x02]);

    assert.equal(cpu.pc, 0x0802);
    assert.equal(cpu.cycles, 2);
  });

  test("BNE taken from $0800 with offset $02", function () {
    const cpu = createCpu();
    cpu.z = false;
    cpu.pc = 0x0800;

    executeBytes(cpu, [0xd0, 0x02]);

    assert.equal(cpu.pc, 0x0804);
  });

  test("BNE not taken from $0800 with offset $02", function () {
    const cpu = createCpu();
    cpu.z = true;
    cpu.pc = 0x0800;

    executeBytes(cpu, [0xd0, 0x02]);

    assert.equal(cpu.pc, 0x0802);
  });

  test("BEQ $80 from $0000 wraps to $FF82", function () {
    const cpu = createCpu();
    cpu.z = true;
    cpu.pc = 0x0000;

    executeBytes(cpu, [0xf0, 0x80]);

    assert.equal(cpu.pc, 0xff82);
  });

  test("taken page-crossing BEQ costs four cycles", function () {
    const cpu = createCpu();
    cpu.z = true;
    cpu.pc = 0x00fd;

    executeBytes(cpu, [0xf0, 0x01]);

    assert.equal(cpu.pc, 0x0100);
    assert.equal(cpu.cycles, 4);
  });

  test("leaves the processor unchanged when the operand byte is missing", function () {
    const cpu = createCpu();
    cpu.z = true;
    cpu.pc = 0x0800;

    assert.throws(function () {
      executeBytes(cpu, [0xf0]);
    }, /incomplete BEQ/);
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.z, true);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0x0800], 0);
  });
});

describe("flag branches", function () {
  function from800(setup) {
    const cpu = createCpu();
    cpu.pc = 0x0800;
    setup(cpu);
    return cpu;
  }

  test("BCC taken and skipped from $0800 with offset $02", function () {
    const taken = from800(function (cpu) {
      cpu.c = false;
    });
    executeBytes(taken, [0x90, 0x02]);
    assert.equal(taken.pc, 0x0804);

    const skipped = from800(function (cpu) {
      cpu.c = true;
    });
    executeBytes(skipped, [0x90, 0x02]);
    assert.equal(skipped.pc, 0x0802);
  });

  test("BCS taken and skipped from $0800 with offset $02", function () {
    const taken = from800(function (cpu) {
      cpu.c = true;
    });
    executeBytes(taken, [0xb0, 0x02]);
    assert.equal(taken.pc, 0x0804);

    const skipped = from800(function (cpu) {
      cpu.c = false;
    });
    executeBytes(skipped, [0xb0, 0x02]);
    assert.equal(skipped.pc, 0x0802);
  });

  test("BMI taken and skipped from $0800 with offset $02", function () {
    const taken = from800(function (cpu) {
      cpu.n = true;
    });
    executeBytes(taken, [0x30, 0x02]);
    assert.equal(taken.pc, 0x0804);

    const skipped = from800(function (cpu) {
      cpu.n = false;
    });
    executeBytes(skipped, [0x30, 0x02]);
    assert.equal(skipped.pc, 0x0802);
  });

  test("BPL taken and skipped from $0800 with offset $02", function () {
    const taken = from800(function (cpu) {
      cpu.n = false;
    });
    executeBytes(taken, [0x10, 0x02]);
    assert.equal(taken.pc, 0x0804);

    const skipped = from800(function (cpu) {
      cpu.n = true;
    });
    executeBytes(skipped, [0x10, 0x02]);
    assert.equal(skipped.pc, 0x0802);
  });

  test("BVC taken and skipped from $0800 with offset $02", function () {
    const taken = from800(function (cpu) {
      cpu.v = false;
    });
    executeBytes(taken, [0x50, 0x02]);
    assert.equal(taken.pc, 0x0804);

    const skipped = from800(function (cpu) {
      cpu.v = true;
    });
    executeBytes(skipped, [0x50, 0x02]);
    assert.equal(skipped.pc, 0x0802);
  });

  test("BVS taken and skipped from $0800 with offset $02", function () {
    const taken = from800(function (cpu) {
      cpu.v = true;
    });
    executeBytes(taken, [0x70, 0x02]);
    assert.equal(taken.pc, 0x0804);

    const skipped = from800(function (cpu) {
      cpu.v = false;
    });
    executeBytes(skipped, [0x70, 0x02]);
    assert.equal(skipped.pc, 0x0802);
  });

  test("BCC without operand leaves PC $0800", function () {
    const cpu = createCpu();
    cpu.pc = 0x0800;
    cpu.c = false;

    assert.throws(function () {
      executeBytes(cpu, [0x90]);
    }, /incomplete BCC/);
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.c, false);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0x0800], 0);
  });
});

describe("stack and RTS", function () {
  test("starts with a full stack pointer", function () {
    assert.equal(createCpu().s, 0xff);
  });

  test("RTS pulls a return address and adds six cycles", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    cpu.n = false;
    cpu.z = false;
    cpu.s = 0xfd;
    cpu.memory[0x01fe] = 0xff;
    cpu.memory[0x01ff] = 0x07;

    executeBytes(cpu, [0x60]);

    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.s, 0xff);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, false);
    assert.equal(cpu.cycles, 6);
    assert.equal(cpu.memory[1], 0);
  });
});

describe("index registers", function () {
  test("starts with X and Y clear", function () {
    const cpu = createCpu();
    assert.equal(cpu.x, 0);
    assert.equal(cpu.y, 0);
  });
});

describe("CLD SED CLI and SEI", function () {
  test("SED then CLD toggles D without changing A flags or I", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    cpu.n = true;
    cpu.i = true;

    executeBytes(cpu, [0xf8]);
    assert.equal(cpu.d, true);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.n, true);
    assert.equal(cpu.i, true);
    assert.equal(cpu.pc, 0x0001);
    assert.equal(cpu.cycles, 2);

    executeBytes(cpu, [0xd8]);
    assert.equal(cpu.d, false);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.cycles, 4);
  });

  test("SEI then CLI toggles I without changing D", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0x78]);
    assert.equal(cpu.i, true);
    assert.equal(cpu.d, false);
    assert.equal(cpu.pc, 0x0001);

    executeBytes(cpu, [0x58]);
    assert.equal(cpu.i, false);
  });

  test("ADC stays binary after SED", function () {
    const cpu = createCpu();
    cpu.a = 0x09;

    executeBytes(cpu, [0xf8, 0x69, 0x01]);

    assert.equal(cpu.a, 0x0a);
    assert.equal(cpu.d, true);
    assert.equal(cpu.c, false);
  });
});

describe("register transfers", function () {
  test("TAX copies A to X and sets N", function () {
    const cpu = createCpu();
    cpu.a = 0x80;

    executeBytes(cpu, [0xaa]);

    assert.equal(cpu.x, 0x80);
    assert.equal(cpu.a, 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.pc, 0x0001);
    assert.equal(cpu.cycles, 2);
  });

  test("TXA of zero sets Z and leaves X", function () {
    const cpu = createCpu();
    cpu.x = 0x00;
    cpu.a = 0x01;

    executeBytes(cpu, [0x8a]);

    assert.equal(cpu.a, 0x00);
    assert.equal(cpu.z, true);
    assert.equal(cpu.x, 0x00);
    assert.equal(cpu.cycles, 2);
  });

  test("TAY and TYA copy A and Y", function () {
    const tay = createCpu();
    tay.a = 0x42;
    executeBytes(tay, [0xa8]);
    assert.equal(tay.y, 0x42);
    assert.equal(tay.a, 0x42);

    const tya = createCpu();
    tya.y = 0x80;
    executeBytes(tya, [0x98]);
    assert.equal(tya.a, 0x80);
    assert.equal(tya.n, true);
  });

  test("TSX copies S to X and sets N", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xba]);

    assert.equal(cpu.x, 0xff);
    assert.equal(cpu.n, true);
    assert.equal(cpu.s, 0xff);
    assert.equal(cpu.pc, 0x0001);
    assert.equal(cpu.cycles, 2);
  });

  test("TXS copies X to S without changing flags", function () {
    const cpu = createCpu();
    cpu.x = 0x10;
    cpu.a = 0x80;
    cpu.n = true;

    executeBytes(cpu, [0x9a]);

    assert.equal(cpu.s, 0x10);
    assert.equal(cpu.x, 0x10);
    assert.equal(cpu.a, 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.cycles, 2);
  });
});

describe("LDX and LDY", function () {
  test("LDX immediate of $80 sets N", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa2, 0x80]);

    assert.equal(cpu.x, 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 2);
  });

  test("LDX immediate of zero sets Z", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa2, 0x00]);

    assert.equal(cpu.x, 0x00);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, true);
  });

  test("LDY immediate of $42 clears N and Z", function () {
    const cpu = createCpu();

    executeBytes(cpu, [0xa0, 0x42]);

    assert.equal(cpu.y, 0x42);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, false);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 2);
  });

  test("LDX zero page loads $7F and leaves memory", function () {
    const cpu = createCpu();
    cpu.memory[0x0010] = 0x7f;

    executeBytes(cpu, [0xa6, 0x10]);

    assert.equal(cpu.x, 0x7f);
    assert.equal(cpu.memory[0x0010], 0x7f);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 3);
  });

  test("LDY zero page of $00 from $00FF sets Z", function () {
    const cpu = createCpu();
    cpu.memory[0x00ff] = 0x00;

    executeBytes(cpu, [0xa4, 0xff]);

    assert.equal(cpu.y, 0x00);
    assert.equal(cpu.z, true);
    assert.equal(cpu.n, false);
    assert.equal(cpu.memory[0x00ff], 0x00);
    assert.equal(cpu.cycles, 3);
  });

  test("LDX absolute loads $80 from $2000", function () {
    const cpu = createCpu();
    cpu.memory[0x2000] = 0x80;

    executeBytes(cpu, [0xae, 0x00, 0x20]);

    assert.equal(cpu.x, 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.memory[0x2000], 0x80);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 4);
  });

  test("LDY absolute loads $01 from $2000", function () {
    const cpu = createCpu();
    cpu.memory[0x2000] = 0x01;

    executeBytes(cpu, [0xac, 0x00, 0x20]);

    assert.equal(cpu.y, 0x01);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 4);
  });

  test("LDX absolute wraps instruction bytes at the end of memory", function () {
    const cpu = createCpu();
    cpu.pc = 0xffff;
    cpu.memory[0x2000] = 0x42;

    executeBytes(cpu, [0xae, 0x00, 0x20]);

    assert.equal(cpu.memory[0xffff], 0xae);
    assert.equal(cpu.memory[0x0000], 0x00);
    assert.equal(cpu.memory[0x0001], 0x20);
    assert.equal(cpu.x, 0x42);
    assert.equal(cpu.pc, 0x0002);
  });

  test("leaves the processor unchanged when LDX operands are missing", function () {
    const none = createCpu();
    none.x = 0x11;
    none.pc = 0x0800;
    none.cycles = 2;

    assert.throws(function () {
      executeBytes(none, [0xa2]);
    }, /incomplete LDX #oper/);
    assert.equal(none.x, 0x11);
    assert.equal(none.pc, 0x0800);
    assert.equal(none.cycles, 2);
    assert.equal(none.memory[0x0800], 0);

    const partial = createCpu();
    partial.x = 0x11;
    partial.pc = 0x0800;

    assert.throws(function () {
      executeBytes(partial, [0xae, 0x00]);
    }, /incomplete LDX absolute/);
    assert.equal(partial.x, 0x11);
    assert.equal(partial.pc, 0x0800);
    assert.equal(partial.cycles, 0);
    assert.equal(partial.memory[0x0800], 0);
  });
});

describe("STX and STY", function () {
  test("STX zero page writes X and keeps flags", function () {
    const cpu = createCpu();
    cpu.x = 0x42;
    cpu.n = false;
    cpu.z = false;

    executeBytes(cpu, [0x86, 0x10]);

    assert.equal(cpu.memory[0x0010], 0x42);
    assert.equal(cpu.x, 0x42);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, false);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 3);
  });

  test("STY zero page writes Y", function () {
    const cpu = createCpu();
    cpu.y = 0x99;
    cpu.n = true;
    cpu.z = false;

    executeBytes(cpu, [0x84, 0x20]);

    assert.equal(cpu.memory[0x0020], 0x99);
    assert.equal(cpu.y, 0x99);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.cycles, 3);
  });

  test("STX absolute writes X to $2000", function () {
    const cpu = createCpu();
    cpu.x = 0x42;

    executeBytes(cpu, [0x8e, 0x00, 0x20]);

    assert.equal(cpu.memory[0x2000], 0x42);
    assert.equal(cpu.x, 0x42);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 4);
  });

  test("STY absolute writes Y to $2000", function () {
    const cpu = createCpu();
    cpu.y = 0x11;

    executeBytes(cpu, [0x8c, 0x00, 0x20]);

    assert.equal(cpu.memory[0x2000], 0x11);
    assert.equal(cpu.y, 0x11);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 4);
  });

  test("leaves the processor unchanged when STX absolute operands are missing", function () {
    const cpu = createCpu();
    cpu.x = 0x11;
    cpu.pc = 0x0800;

    assert.throws(function () {
      executeBytes(cpu, [0x8e, 0x00]);
    }, /incomplete STX absolute/);
    assert.equal(cpu.x, 0x11);
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0x0800], 0);
  });
});

describe("zero-page indexed load and store", function () {
  test("LDA zp,X wraps $FF+$01 to $0000", function () {
    const cpu = createCpu();
    cpu.pc = 0x0200;
    cpu.x = 0x01;
    cpu.memory[0x0000] = 0x42;

    executeBytes(cpu, [0xb5, 0xff]);

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0202);
    assert.equal(cpu.cycles, 4);
  });

  test("STX zp,Y writes without changing flags", function () {
    const cpu = createCpu();
    cpu.x = 0x99;
    cpu.y = 0x10;
    cpu.n = true;
    cpu.z = false;

    executeBytes(cpu, [0x96, 0x00]);

    assert.equal(cpu.memory[0x0010], 0x99);
    assert.equal(cpu.x, 0x99);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.cycles, 4);
  });

  test("STY zp,X and LDY zp,X round-trip", function () {
    const cpu = createCpu();
    cpu.y = 0x7f;
    cpu.x = 0x02;

    executeBytes(cpu, [0x94, 0x10]);
    assert.equal(cpu.memory[0x0012], 0x7f);

    cpu.y = 0;
    executeBytes(cpu, [0xb4, 0x10]);
    assert.equal(cpu.y, 0x7f);
  });

  test("STA zp,X and LDX zp,Y", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.x = 0x01;
    executeBytes(cpu, [0x95, 0x20]);
    assert.equal(cpu.memory[0x0021], 0x11);

    cpu.y = 0x01;
    executeBytes(cpu, [0xb6, 0x20]);
    assert.equal(cpu.x, 0x11);
  });

  test("leaves the processor unchanged when LDA zp,X has no operand", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.pc = 0x0800;
    cpu.cycles = 2;

    assert.throws(function () {
      executeBytes(cpu, [0xb5]);
    }, /incomplete LDA zero page,X/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.cycles, 2);
    assert.equal(cpu.memory[0x0800], 0);
  });
});

describe("absolute indexed load and store", function () {
  test("LDA abs,X without a page cross costs four cycles", function () {
    const cpu = createCpu();
    cpu.x = 0x01;
    cpu.memory[0x2001] = 0x80;

    executeBytes(cpu, [0xbd, 0x00, 0x20]);

    assert.equal(cpu.a, 0x80);
    assert.equal(cpu.n, true);
    assert.equal(cpu.z, false);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 4);
  });

  test("LDA abs,Y page cross costs five cycles", function () {
    const cpu = createCpu();
    cpu.y = 0x01;
    cpu.memory[0x2100] = 0x01;

    executeBytes(cpu, [0xb9, 0xff, 0x20]);

    assert.equal(cpu.a, 0x01);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 5);
  });

  test("STA abs,X writes across a page in five cycles", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    cpu.x = 0x01;
    cpu.n = false;
    cpu.z = false;

    executeBytes(cpu, [0x9d, 0xff, 0x20]);

    assert.equal(cpu.memory[0x2100], 0x42);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.n, false);
    assert.equal(cpu.z, false);
    assert.equal(cpu.pc, 0x0003);
    assert.equal(cpu.cycles, 5);
  });

  test("STA abs,Y, LDX abs,Y, and LDY abs,X", function () {
    const cpu = createCpu();
    cpu.a = 0x33;
    cpu.y = 0x02;
    executeBytes(cpu, [0x99, 0x00, 0x30]);
    assert.equal(cpu.memory[0x3002], 0x33);
    assert.equal(cpu.cycles, 5);

    cpu.memory[0x3002] = 0x44;
    executeBytes(cpu, [0xbe, 0x00, 0x30]);
    assert.equal(cpu.x, 0x44);

    cpu.memory[0x3002] = 0x55;
    cpu.x = 0x02;
    executeBytes(cpu, [0xbc, 0x00, 0x30]);
    assert.equal(cpu.y, 0x55);
  });

  test("LDA abs,X wraps instruction bytes at the end of memory", function () {
    const cpu = createCpu();
    cpu.pc = 0xffff;
    cpu.x = 0x00;
    cpu.memory[0x2000] = 0x42;

    executeBytes(cpu, [0xbd, 0x00, 0x20]);

    assert.equal(cpu.memory[0xffff], 0xbd);
    assert.equal(cpu.memory[0x0000], 0x00);
    assert.equal(cpu.memory[0x0001], 0x20);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0002);
  });

  test("leaves the processor unchanged when LDA abs,X operands are missing", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.pc = 0x0800;
    cpu.cycles = 2;

    assert.throws(function () {
      executeBytes(cpu, [0xbd, 0x00]);
    }, /incomplete LDA absolute,X/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.cycles, 2);
    assert.equal(cpu.memory[0x0800], 0);
  });
});

describe("indirect load and store", function () {
  test("LDA (ind,X) wraps the pointer high byte", function () {
    const cpu = createCpu();
    cpu.pc = 0x0200;
    cpu.x = 0x00;
    cpu.memory[0x00ff] = 0x00;
    cpu.memory[0x0000] = 0x20;
    cpu.memory[0x2000] = 0x7f;

    executeBytes(cpu, [0xa1, 0xff]);

    assert.equal(cpu.a, 0x7f);
    assert.equal(cpu.pc, 0x0202);
    assert.equal(cpu.cycles, 6);
  });

  test("STA (ind,X) writes through a zero-page pointer", function () {
    const cpu = createCpu();
    cpu.a = 0xaa;
    cpu.x = 0x04;
    cpu.memory[0x0014] = 0x00;
    cpu.memory[0x0015] = 0x40;

    executeBytes(cpu, [0x81, 0x10]);

    assert.equal(cpu.memory[0x4000], 0xaa);
    assert.equal(cpu.a, 0xaa);
    assert.equal(cpu.cycles, 6);
  });

  test("LDA (ind),Y without a page cross costs five cycles", function () {
    const cpu = createCpu();
    cpu.y = 0x02;
    cpu.memory[0x0010] = 0x00;
    cpu.memory[0x0011] = 0x20;
    cpu.memory[0x2002] = 0x42;

    executeBytes(cpu, [0xb1, 0x10]);

    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0002);
    assert.equal(cpu.cycles, 5);
  });

  test("LDA (ind),Y page cross costs six cycles", function () {
    const cpu = createCpu();
    cpu.y = 0x01;
    cpu.memory[0x0010] = 0xff;
    cpu.memory[0x0011] = 0x20;
    cpu.memory[0x2100] = 0x03;

    executeBytes(cpu, [0xb1, 0x10]);

    assert.equal(cpu.a, 0x03);
    assert.equal(cpu.cycles, 6);
  });

  test("STA (ind),Y writes across a page in six cycles", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.y = 0x01;
    cpu.memory[0x0010] = 0xff;
    cpu.memory[0x0011] = 0x20;

    executeBytes(cpu, [0x91, 0x10]);

    assert.equal(cpu.memory[0x2100], 0x11);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.cycles, 6);
  });

  test("leaves the processor unchanged when LDA (ind,X) has no operand", function () {
    const cpu = createCpu();
    cpu.a = 0x11;
    cpu.pc = 0x0800;

    assert.throws(function () {
      executeBytes(cpu, [0xa1]);
    }, /incomplete LDA \(indirect,X\)/);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.cycles, 0);
    assert.equal(cpu.memory[0x0800], 0);
  });
});

describe("BRK", function () {
  test("steps one byte, charges seven cycles, and leaves the stack", function () {
    const cpu = createCpu();
    cpu.pc = 0x0800;

    executeBytes(cpu, [0x00]);

    assert.equal(cpu.pc, 0x0801);
    assert.equal(cpu.cycles, 7);
    assert.equal(cpu.s, 0xff);
    assert.equal(cpu.a, 0);
    assert.equal(cpu.memory[0x0800], 0x00);
    assert.equal(cpu.memory[0x0801], 0);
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

describe("runFromMemory", function () {
  test("runs a deposited load until RTS restores resume PC", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0xa9;
    cpu.memory[0x0801] = 0x42;
    cpu.memory[0x0802] = 0x60;

    const result = callFromMemory(cpu, 0x0800);

    assert.equal(result.stop, "rts");
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0000);
    assert.equal(cpu.cycles, 8);
  });

  test("stops after BRK with PC past the BRK", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0xa9;
    cpu.memory[0x0801] = 0x42;
    cpu.memory[0x0802] = 0x00;
    cpu.pc = 0x0800;

    const result = runFromMemory(cpu, 0x0000);

    assert.equal(result.stop, "brk");
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0803);
    assert.equal(cpu.cycles, 9);
  });

  test("stops on an unknown opcode without executing it", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0xa9;
    cpu.memory[0x0801] = 0x42;
    cpu.memory[0x0802] = 0x02;
    cpu.pc = 0x0800;

    const result = runFromMemory(cpu, 0x0000);

    assert.equal(result.stop, "unknown");
    assert.equal(result.opcode, 0x02);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.pc, 0x0802);
    assert.equal(cpu.cycles, 2);
    assert.equal(cpu.memory[0x0802], 0x02);
  });

  test("pause returns before executing the opcode at PC", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0xa9;
    cpu.memory[0x0801] = 0x42;
    cpu.pc = 0x0800;

    const result = runFromMemory(cpu, 0x0000, {
      pause: function (state) {
        return state.pc === 0x0800;
      }
    });

    assert.equal(result.stop, "pause");
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.a, 0);
    assert.equal(cpu.memory[0x0800], 0xa9);
  });

  test("break returns before executing the opcode at PC", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0xa9;
    cpu.memory[0x0801] = 0x42;
    cpu.pc = 0x0800;

    const result = runFromMemory(cpu, 0x0000, {
      break: function (state) {
        return state.pc === 0x0800;
      }
    });

    assert.equal(result.stop, "break");
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.a, 0);
  });

  test("slice returns after that many instructions", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0x4c;
    cpu.memory[0x0801] = 0x00;
    cpu.memory[0x0802] = 0x08;
    cpu.pc = 0x0800;

    const result = runFromMemory(cpu, 0x0000, {
      slice: 3
    });

    assert.equal(result.stop, "slice");
    assert.equal(cpu.pc, 0x0800);
    assert.equal(cpu.cycles, 9);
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

describe("JMP", function () {
  test("absolute jump sets PC and costs three cycles", function () {
    const cpu = createCpu();
    executeBytes(cpu, [0x4c, 0x00, 0x20]);
    assert.equal(cpu.pc, 0x2000);
    assert.equal(cpu.s, 0xff);
    assert.equal(cpu.cycles, 3);
  });

  test("leaves the processor unchanged when JMP absolute is incomplete", function () {
    const cpu = createCpu();
    cpu.cycles = 2;
    assert.throws(function () {
      executeBytes(cpu, [0x4c, 0x00]);
    }, /incomplete JMP absolute/);
    assert.equal(cpu.pc, 0);
    assert.equal(cpu.cycles, 2);
  });

  test("indirect jump follows a pointer", function () {
    const cpu = createCpu();
    cpu.memory[0x3000] = 0x00;
    cpu.memory[0x3001] = 0x40;
    executeBytes(cpu, [0x6c, 0x00, 0x30]);
    assert.equal(cpu.pc, 0x4000);
    assert.equal(cpu.cycles, 5);
  });

  test("indirect jump wraps the pointer inside the page", function () {
    const cpu = createCpu();
    cpu.memory[0x30ff] = 0x00;
    cpu.memory[0x3000] = 0x40;
    cpu.memory[0x3100] = 0x99;
    executeBytes(cpu, [0x6c, 0xff, 0x30]);
    assert.equal(cpu.pc, 0x4000);
  });
});

describe("JSR", function () {
  test("pushes the last instruction byte and jumps", function () {
    const cpu = createCpu();
    cpu.pc = 0x0800;
    executeBytes(cpu, [0x20, 0x00, 0x20]);
    assert.equal(cpu.pc, 0x2000);
    assert.equal(cpu.s, 0xfd);
    assert.equal(cpu.memory[0x01ff], 0x08);
    assert.equal(cpu.memory[0x01fe], 0x02);
    assert.equal(cpu.cycles, 6);
  });

  test("RTS after JSR returns to the next instruction", function () {
    const cpu = createCpu();
    cpu.pc = 0x0800;
    executeBytes(cpu, [0x20, 0x00, 0x20]);
    executeBytes(cpu, [0x60]);
    assert.equal(cpu.pc, 0x0803);
    assert.equal(cpu.s, 0xff);
  });

  test("leaves the stack unchanged when JSR is incomplete", function () {
    const cpu = createCpu();
    assert.throws(function () {
      executeBytes(cpu, [0x20, 0x00]);
    }, /incomplete JSR/);
    assert.equal(cpu.s, 0xff);
    assert.equal(cpu.pc, 0);
  });
});

describe("PHA and PLA", function () {
  test("PHA pushes A", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    executeBytes(cpu, [0x48]);
    assert.equal(cpu.memory[0x01ff], 0x42);
    assert.equal(cpu.s, 0xfe);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.cycles, 3);
  });

  test("PLA restores A and N Z", function () {
    const cpu = createCpu();
    cpu.a = 0x42;
    executeBytes(cpu, [0x48, 0xa9, 0x00, 0x68]);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.z, false);
    assert.equal(cpu.s, 0xff);
    assert.equal(cpu.cycles, 9);
  });

  test("PLA costs four cycles", function () {
    const cpu = createCpu();
    cpu.s = 0xfe;
    cpu.memory[0x01ff] = 0x42;
    executeBytes(cpu, [0x68]);
    assert.equal(cpu.a, 0x42);
    assert.equal(cpu.cycles, 4);
  });
});

describe("PHP and PLP", function () {
  test("PHP packs N and C with B and unused set", function () {
    const cpu = createCpu();
    executeBytes(cpu, [0x38, 0xa9, 0x80, 0x08]);
    assert.equal(cpu.memory[0x01ff], 0xb1);
    assert.equal(cpu.s, 0xfe);
    assert.equal(cpu.cycles, 7);
  });

  test("PLP restores C and I and ignores B", function () {
    const cpu = createCpu();
    cpu.s = 0xfe;
    cpu.memory[0x01ff] = 0x05;
    executeBytes(cpu, [0x28]);
    assert.equal(cpu.c, true);
    assert.equal(cpu.i, true);
    assert.equal(cpu.d, false);
    assert.equal(cpu.s, 0xff);
    assert.equal(cpu.cycles, 4);
  });
});

describe("RTI", function () {
  test("pulls status then PC without adding one", function () {
    const cpu = createCpu();
    cpu.s = 0xfc;
    cpu.memory[0x01fd] = 0x01;
    cpu.memory[0x01fe] = 0x00;
    cpu.memory[0x01ff] = 0x20;
    executeBytes(cpu, [0x40]);
    assert.equal(cpu.pc, 0x2000);
    assert.equal(cpu.c, true);
    assert.equal(cpu.s, 0xff);
    assert.equal(cpu.cycles, 6);
  });

  test("does not add one like RTS", function () {
    const cpu = createCpu();
    cpu.s = 0xfc;
    cpu.memory[0x01fd] = 0x00;
    cpu.memory[0x01fe] = 0xff;
    cpu.memory[0x01ff] = 0x07;
    executeBytes(cpu, [0x40]);
    assert.equal(cpu.pc, 0x07ff);
  });
});

describe("formatState", function () {
  test("prints the accumulator, flags, and program counter", function () {
    const cpu = createCpu();
    executeBytes(cpu, [0xa9, 0x00]);

    assert.equal(formatState(cpu), "A=$00 N=0 Z=1 PC=$0002 CYC=2");
  });
});

describe("opcode listing metadata", function () {
  test("every decode-table opcode has a mnemonic and mode", function () {
    const maps = [
      registerOpcodes,
      flagOpcodes,
      branchOpcodes,
      mathOpcodes,
      controlOpcodes
    ];
    maps.forEach(function (part) {
      part.forEach(function (row, opcode) {
        assert.equal(typeof row.mnemonic, "string", hexOpcode(opcode));
        assert.notEqual(row.mnemonic, "", hexOpcode(opcode));
        assert.equal(typeof row.mode, "string", hexOpcode(opcode));
        assert.notEqual(row.mode, "", hexOpcode(opcode));
      });
    });
  });
});

function hexOpcode(opcode) {
  return `$${opcode.toString(16).toUpperCase().padStart(2, "0")}`;
}

describe("disassemble", function () {
  test("lists immediate LDA without executing", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0xa9;
    cpu.memory[0x0801] = 0x42;
    cpu.a = 0x11;
    cpu.pc = 0x0200;
    cpu.cycles = 7;

    const lines = disassemble(cpu, 0x0800, 0x0801);

    assert.deepEqual(lines, ["$0800: A9 42     LDA #$42"]);
    assert.equal(cpu.a, 0x11);
    assert.equal(cpu.pc, 0x0200);
    assert.equal(cpu.cycles, 7);
  });

  test("wraps from $FFFF to $0000", function () {
    const cpu = createCpu();
    cpu.memory[0xffff] = 0xea;
    cpu.memory[0x0000] = 0x60;

    assert.deepEqual(
      disassemble(cpu, 0xffff, 0x0000),
      ["$FFFF: EA        NOP", "$0000: 60        RTS"]
    );
  });

  test("lists an unknown opcode as .BYTE", function () {
    const cpu = createCpu();
    cpu.memory[0x0800] = 0xa9;
    cpu.memory[0x0801] = 0x42;
    cpu.memory[0x0802] = 0x02;
    cpu.memory[0x0803] = 0x60;

    assert.deepEqual(
      disassemble(cpu, 0x0800, 0x0803),
      [
        "$0800: A9 42     LDA #$42",
        "$0802: 02        .BYTE $02",
        "$0803: 60        RTS"
      ]
    );
  });
});
