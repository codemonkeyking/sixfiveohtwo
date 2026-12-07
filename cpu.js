/*jslint bitwise, indent2, long, node*/
const MEMORY_SIZE = 0x10000;

function loadAccumulator(cpu, value) {
  cpu.a = value & 0xff;
  cpu.n = (cpu.a & 0x80) !== 0;
  cpu.z = cpu.a === 0;
}

function opcodeRow(bytes, cycles, execute, missing) {
  return {
    bytes,
    cycles,
    execute,
    missing
  };
}

const opcodes = new Map([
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
    0x85,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        cpu.memory[operand] = cpu.a;
      },
      "incomplete STA zero page (85 needs an operand byte)"
    )
  ]
]);

function createCpu() {
  return {
    a: 0,
    cycles: 0,
    memory: new Uint8Array(MEMORY_SIZE),
    n: false,
    pc: 0,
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
    instructions.push({
      opcode,
      operand: bytes[i + 1],
      row
    });
    i += row.bytes;
  }
  return instructions;
}

function executeBytes(cpu, bytes) {
  const instructions = decode(bytes);
  instructions.forEach(function (instruction) {
    const pc = cpu.pc;
    cpu.memory[pc] = instruction.opcode;
    cpu.memory[(pc + 1) & 0xffff] = instruction.operand;
    instruction.row.execute(cpu, instruction.operand);
    cpu.cycles += instruction.row.cycles;
    cpu.pc = (pc + instruction.row.bytes) & 0xffff;
  });
}

export {
  createCpu,
  executeBytes,
  formatState,
  parseHexBytes
};
