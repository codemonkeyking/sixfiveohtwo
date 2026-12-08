/*jslint indent2, long, node*/
import assert from "node:assert/strict";
import {describe, test} from "node:test";
import {createCpu, executeBytes, formatState, parseHexBytes, runFromMemory} from "../cpu.js";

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

describe("status flags and NOP", function () {
  test("starts with overflow clear", function () {
    assert.equal(createCpu().v, false);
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
    cpu.memory[0x01ff] = 0xff;
    cpu.memory[0x01fe] = 0xff;
    cpu.s = 0xfd;
    cpu.pc = 0x0800;

    const result = runFromMemory(cpu, 0x0000);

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
