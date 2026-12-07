/*jslint bitwise, indent2, long, node*/
const MEMORY_SIZE = 0x10000;
const STACK_PAGE = 0x0100;
const GO_LIMIT = 65536;

function loadAccumulator(cpu, value) {
  cpu.a = value & 0xff;
  cpu.n = (cpu.a & 0x80) !== 0;
  cpu.z = cpu.a === 0;
}

function adc(cpu, value) {
  const m = value & 0xff;
  const sum = cpu.a + m + (
    cpu.c
    ? 1
    : 0
  );
  const result = sum & 0xff;
  cpu.v = ((cpu.a ^ result) & (m ^ result) & 0x80) !== 0;
  cpu.c = sum > 0xff;
  loadAccumulator(cpu, result);
}

function sbc(cpu, value) {
  adc(cpu, (~value) & 0xff);
}

function operandFromCopies(copies) {
  if (copies.length < 2) {
    return undefined;
  }
  if (copies.length === 2) {
    return copies[1];
  }
  return copies[1] | (copies[2] << 8);
}

function operandFromMemory(cpu, pc, bytes) {
  if (bytes < 2) {
    return undefined;
  }
  const lo = cpu.memory[(pc + 1) & 0xffff];
  if (bytes === 2) {
    return lo;
  }
  const hi = cpu.memory[(pc + 2) & 0xffff];
  return lo | (hi << 8);
}

function compare(cpu, value) {
  const m = value & 0xff;
  const result = (cpu.a - m) & 0xff;
  cpu.c = cpu.a >= m;
  cpu.n = (result & 0x80) !== 0;
  cpu.z = result === 0;
}

function signedOffset(operand) {
  const byte = operand & 0xff;
  if (byte >= 0x80) {
    return byte - 0x100;
  }
  return byte;
}

function branch(cpu, operand, taken) {
  const next = (cpu.pc + 2) & 0xffff;
  const target = (next + signedOffset(operand)) & 0xffff;
  if (!taken) {
    cpu.pc = next;
    return;
  }
  cpu.pc = target;
  cpu.cycles += 1;
  if ((next >> 8) !== (target >> 8)) {
    cpu.cycles += 1;
  }
}

function pull(cpu) {
  cpu.s = (cpu.s + 1) & 0xff;
  return cpu.memory[STACK_PAGE + cpu.s];
}

function opcodeRow(bytes, cycles, execute, missing, flow) {
  return {
    bytes,
    cycles,
    execute,
    flow: Boolean(flow),
    missing
  };
}

const opcodes = new Map([
  [
    0x00,
    opcodeRow(
      1,
      7,
      function () {
        return;
      },
      "incomplete BRK"
    )
  ],
  [
    0x10,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, !cpu.n);
      },
      "incomplete BPL (10 needs an operand byte)",
      true
    )
  ],
  [
    0x18,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.c = false;
      },
      "incomplete CLC"
    )
  ],
  [
    0x30,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, cpu.n);
      },
      "incomplete BMI (30 needs an operand byte)",
      true
    )
  ],
  [
    0x38,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.c = true;
      },
      "incomplete SEC"
    )
  ],
  [
    0x50,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, !cpu.v);
      },
      "incomplete BVC (50 needs an operand byte)",
      true
    )
  ],
  [
    0x60,
    opcodeRow(
      1,
      6,
      function (cpu) {
        const low = pull(cpu);
        const high = pull(cpu);
        cpu.pc = (((high << 8) | low) + 1) & 0xffff;
      },
      "incomplete RTS",
      true
    )
  ],
  [
    0x65,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        adc(cpu, cpu.memory[operand]);
      },
      "incomplete ADC zero page (65 needs an operand byte)"
    )
  ],
  [
    0x69,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        adc(cpu, operand);
      },
      "incomplete ADC #oper (69 needs an operand byte)"
    )
  ],
  [
    0x6d,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        adc(cpu, cpu.memory[operand & 0xffff]);
      },
      "incomplete ADC absolute (6D needs two operand bytes)"
    )
  ],
  [
    0x70,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, cpu.v);
      },
      "incomplete BVS (70 needs an operand byte)",
      true
    )
  ],
  [
    0x90,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, !cpu.c);
      },
      "incomplete BCC (90 needs an operand byte)",
      true
    )
  ],
  [
    0xa9,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        loadAccumulator(cpu, operand);
      },
      "incomplete LDA #oper (A9 needs an operand byte)"
    )
  ],
  [
    0xa5,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        loadAccumulator(cpu, cpu.memory[operand]);
      },
      "incomplete LDA zero page (A5 needs an operand byte)"
    )
  ],
  [
    0xad,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        loadAccumulator(cpu, cpu.memory[operand & 0xffff]);
      },
      "incomplete LDA absolute (AD needs two operand bytes)"
    )
  ],
  [
    0x85,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        cpu.memory[operand] = cpu.a;
      },
      "incomplete STA zero page (85 needs an operand byte)"
    )
  ],
  [
    0x8d,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        cpu.memory[operand & 0xffff] = cpu.a;
      },
      "incomplete STA absolute (8D needs two operand bytes)"
    )
  ],
  [
    0xc5,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        compare(cpu, cpu.memory[operand]);
      },
      "incomplete CMP zero page (C5 needs an operand byte)"
    )
  ],
  [
    0xc9,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        compare(cpu, operand);
      },
      "incomplete CMP #oper (C9 needs an operand byte)"
    )
  ],
  [
    0xb0,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, cpu.c);
      },
      "incomplete BCS (B0 needs an operand byte)",
      true
    )
  ],
  [
    0xb8,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.v = false;
      },
      "incomplete CLV"
    )
  ],
  [
    0xd0,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, !cpu.z);
      },
      "incomplete BNE (D0 needs an operand byte)",
      true
    )
  ],
  [
    0xe5,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        sbc(cpu, cpu.memory[operand]);
      },
      "incomplete SBC zero page (E5 needs an operand byte)"
    )
  ],
  [
    0xe9,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        sbc(cpu, operand);
      },
      "incomplete SBC #oper (E9 needs an operand byte)"
    )
  ],
  [
    0xed,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        sbc(cpu, cpu.memory[operand & 0xffff]);
      },
      "incomplete SBC absolute (ED needs two operand bytes)"
    )
  ],
  [
    0xf0,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, cpu.z);
      },
      "incomplete BEQ (F0 needs an operand byte)",
      true
    )
  ],
  [
    0xea,
    opcodeRow(
      1,
      2,
      function () {
        return;
      },
      "incomplete NOP"
    )
  ]
]);

function createCpu() {
  return {
    a: 0,
    c: false,
    cycles: 0,
    memory: new Uint8Array(MEMORY_SIZE),
    n: false,
    pc: 0,
    s: 0xff,
    v: false,
    z: false
  };
}

function hexByte(value) {
  return value.toString(16).toUpperCase().padStart(2, "0");
}

function hexWord(value) {
  return value.toString(16).toUpperCase().padStart(4, "0");
}

function formatState(cpu) {
  const negative = (
    cpu.n
    ? 1
    : 0
  );
  const zero = (
    cpu.z
    ? 1
    : 0
  );
  return (
    `A=$${hexByte(cpu.a)} N=${negative} Z=${zero}` +
    ` PC=$${hexWord(cpu.pc)} CYC=${cpu.cycles}`
  );
}

function parseHexBytes(line) {
  const tokens = line.trim().split(/[\s,]+/).filter(Boolean);
  return tokens.map(function (token) {
    let text = token;
    if (text.startsWith("$")) {
      text = text.slice(1);
    } else if (text.toLowerCase().startsWith("0x")) {
      text = text.slice(2);
    }
    if (!(/^[0-9a-fA-F]{1,2}$/).test(text)) {
      throw new Error(`invalid byte: ${token}`);
    }
    return Number.parseInt(text, 16);
  });
}

function decode(bytes) {
  const instructions = [];
  let i = 0;
  while (i < bytes.length) {
    const opcode = bytes[i];
    const row = opcodes.get(opcode);
    if (!row) {
      throw new Error(`unimplemented opcode $${hexByte(opcode)}`);
    }
    if (i + row.bytes > bytes.length) {
      throw new Error(row.missing);
    }
    const copies = bytes.slice(i, i + row.bytes);
    instructions.push({
      copies,
      opcode,
      operand: operandFromCopies(copies),
      row
    });
    i += row.bytes;
  }
  return instructions;
}

function applyInstruction(cpu, row, operand, pc) {
  row.execute(cpu, operand);
  cpu.cycles += row.cycles;
  if (!row.flow) {
    cpu.pc = (pc + row.bytes) & 0xffff;
  }
}

function executeBytes(cpu, bytes) {
  const instructions = decode(bytes);
  instructions.forEach(function (instruction) {
    const pc = cpu.pc;
    instruction.copies.forEach(function (value, index) {
      cpu.memory[(pc + index) & 0xffff] = value;
    });
    applyInstruction(cpu, instruction.row, instruction.operand, pc);
  });
}

function runFromMemory(cpu, resume) {
  const start = cpu.pc;
  let steps = 0;
  while (steps < GO_LIMIT) {
    if (steps > 0 && cpu.pc === resume) {
      return {
        opcode: undefined,
        stop: "rts"
      };
    }
    const pc = cpu.pc;
    const opcode = cpu.memory[pc];
    const row = opcodes.get(opcode);
    if (!row) {
      return {
        opcode,
        stop: "unknown"
      };
    }
    const operand = operandFromMemory(cpu, pc, row.bytes);
    applyInstruction(cpu, row, operand, pc);
    if (opcode === 0x00) {
      return {
        opcode,
        stop: "brk"
      };
    }
    steps += 1;
  }
  throw new Error(`GO did not return: $${hexWord(start)}`);
}

export {
  createCpu,
  executeBytes,
  formatState,
  parseHexBytes,
  runFromMemory
};
