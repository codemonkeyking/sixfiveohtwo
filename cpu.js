const MEMORY_SIZE = 0x10000;

function loadAccumulator(cpu, value) {
  cpu.a = value & 0xff;
  cpu.n = (cpu.a & 0x80) !== 0;
  cpu.z = cpu.a === 0;
}

const opcodes = {
  0xa9: {
    bytes: 2,
    cycles: 2,
    missing: "incomplete LDA #oper (A9 needs an operand byte)",
    execute(cpu, operand) {
      loadAccumulator(cpu, operand);
    },
  },
  0xa5: {
    bytes: 2,
    cycles: 3,
    missing: "incomplete LDA zero page (A5 needs an operand byte)",
    execute(cpu, operand) {
      loadAccumulator(cpu, cpu.memory[operand]);
    },
  },
  0x85: {
    bytes: 2,
    cycles: 3,
    missing: "incomplete STA zero page (85 needs an operand byte)",
    execute(cpu, operand) {
      cpu.memory[operand] = cpu.a;
    },
  },
};

export function createCpu() {
  return {
    a: 0,
    pc: 0,
    n: false,
    z: false,
    cycles: 0,
    memory: new Uint8Array(MEMORY_SIZE),
  };
}

function hexByte(value) {
  return value.toString(16).toUpperCase().padStart(2, "0");
}

function hexWord(value) {
  return value.toString(16).toUpperCase().padStart(4, "0");
}

export function formatState(cpu) {
  return `A=$${hexByte(cpu.a)} N=${cpu.n ? 1 : 0} Z=${cpu.z ? 1 : 0} PC=$${hexWord(cpu.pc)} CYC=${cpu.cycles}`;
}

export function parseHexBytes(line) {
  const tokens = line.trim().split(/[\s,]+/).filter(Boolean);
  return tokens.map((token) => {
    let text = token;
    if (text.startsWith("$")) text = text.slice(1);
    else if (text.toLowerCase().startsWith("0x")) text = text.slice(2);
    if (!/^[0-9a-fA-F]{1,2}$/.test(text)) {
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
    const row = opcodes[opcode];
    if (!row) {
      throw new Error(`unimplemented opcode $${hexByte(opcode)}`);
    }
    if (i + row.bytes > bytes.length) {
      throw new Error(row.missing);
    }
    instructions.push({
      opcode,
      operand: bytes[i + 1],
      row,
    });
    i += row.bytes;
  }
  return instructions;
}

export function executeBytes(cpu, bytes) {
  const instructions = decode(bytes);
  for (const instruction of instructions) {
    const pc = cpu.pc;
    cpu.memory[pc] = instruction.opcode;
    cpu.memory[(pc + 1) & 0xffff] = instruction.operand;
    instruction.row.execute(cpu, instruction.operand);
    cpu.cycles += instruction.row.cycles;
    cpu.pc = (pc + instruction.row.bytes) & 0xffff;
  }
}
