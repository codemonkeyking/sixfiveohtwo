/*jslint bitwise, indent2, long, node*/
import {opcodes as branchOpcodes} from "./cpu/branches.js";
import {opcodes as controlOpcodes} from "./cpu/control.js";
import {opcodes as flagOpcodes} from "./cpu/flags.js";
import {push} from "./cpu/helpers.js";
import {opcodes as mathOpcodes} from "./cpu/math.js";
import {opcodes as registerOpcodes} from "./cpu/registers.js";

const MEMORY_SIZE = 0x10000;
const GO_LIMIT = 1048576;

function hexByte(value) {
  return value.toString(16).toUpperCase().padStart(2, "0");
}

function hexWord(value) {
  return value.toString(16).toUpperCase().padStart(4, "0");
}

function mergeOpcodeMaps(maps) {
  const merged = new Map();
  maps.forEach(function (part) {
    part.forEach(function (row, opcode) {
      if (merged.has(opcode)) {
        throw new Error(`duplicate opcode $${hexByte(opcode)}`);
      }
      merged.set(opcode, row);
    });
  });
  return merged;
}

const opcodes = mergeOpcodeMaps([
  registerOpcodes,
  flagOpcodes,
  branchOpcodes,
  mathOpcodes,
  controlOpcodes
]);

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

function createCpu() {
  return {
    a: 0,
    c: false,
    cycles: 0,
    d: false,
    i: false,
    memory: new Uint8Array(MEMORY_SIZE),
    n: false,
    pc: 0,
    s: 0xff,
    v: false,
    x: 0,
    y: 0,
    z: false
  };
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

function hexOperand(value, width) {
  const hex = (
    width > 2
    ? hexWord(value)
    : hexByte(value)
  );
  return `$${hex}`;
}

function formatOperand(mode, operand, pc, bytes) {
  if (mode === "imp") {
    return "";
  }
  if (mode === "acc") {
    return " A";
  }
  if (mode === "imm") {
    return ` #${hexOperand(operand, 2)}`;
  }
  if (mode === "zp") {
    return ` ${hexOperand(operand, 2)}`;
  }
  if (mode === "zpx") {
    return ` ${hexOperand(operand, 2)},X`;
  }
  if (mode === "zpy") {
    return ` ${hexOperand(operand, 2)},Y`;
  }
  if (mode === "abs") {
    return ` ${hexOperand(operand, 4)}`;
  }
  if (mode === "absx") {
    return ` ${hexOperand(operand, 4)},X`;
  }
  if (mode === "absy") {
    return ` ${hexOperand(operand, 4)},Y`;
  }
  if (mode === "indx") {
    return ` (${hexOperand(operand, 2)},X)`;
  }
  if (mode === "indy") {
    return ` (${hexOperand(operand, 2)}),Y`;
  }
  if (mode === "ind") {
    return ` (${hexOperand(operand, 4)})`;
  }
  if (mode === "rel") {
    const offset = (
      operand < 0x80
      ? operand
      : operand - 256
    );
    const target = (pc + bytes + offset) & 0xffff;
    return ` ${hexOperand(target, 4)}`;
  }
  return "";
}

function listingBytes(copies) {
  const hex = copies.map(function (value) {
    return hexByte(value);
  }).join(" ");
  return hex.padEnd(10, " ");
}

function listingLine(addr, copies, text) {
  return `$${hexWord(addr)}: ${listingBytes(copies)}${text}`;
}

function dataLine(cpu, addr) {
  const value = cpu.memory[addr];
  return listingLine(addr, [value], `.BYTE $${hexByte(value)}`);
}

function inListingRange(addr, start, end) {
  if (start <= end) {
    return addr >= start && addr <= end;
  }
  return addr >= start || addr <= end;
}

function disassemble(cpu, start, end) {
  const origin = start & 0xffff;
  const last = end & 0xffff;
  const lines = [];
  let addr = origin;
  let steps = 0;
  while (inListingRange(addr, origin, last) && steps < MEMORY_SIZE) {
    const opcode = cpu.memory[addr];
    const row = opcodes.get(opcode);
    if (!row || !row.mnemonic || !row.mode) {
      lines.push(dataLine(cpu, addr));
      addr = (addr + 1) & 0xffff;
    } else {
      const copies = [];
      let i = 0;
      while (i < row.bytes) {
        copies.push(cpu.memory[(addr + i) & 0xffff]);
        i += 1;
      }
      const operand = operandFromCopies(copies);
      const text = row.mnemonic + formatOperand(row.mode, operand, addr, row.bytes);
      lines.push(listingLine(addr, copies, text));
      addr = (addr + row.bytes) & 0xffff;
    }
    steps += 1;
    if (addr === origin) {
      break;
    }
  }
  return lines;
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

function callFromMemory(cpu, addr, options) {
  const resume = cpu.pc;
  const ret = (resume - 1) & 0xffff;
  push(cpu, (ret >> 8) & 0xff);
  push(cpu, ret & 0xff);
  cpu.pc = addr & 0xffff;
  return runFromMemory(cpu, resume, options);
}

function runFromMemory(cpu, resume, options) {
  const settings = options || {};
  const limit = (
    settings.limit === undefined
    ? GO_LIMIT
    : settings.limit
  );
  const start = cpu.pc;
  let steps = 0;
  while (steps < limit) {
    if (steps > 0 && cpu.pc === resume) {
      return {
        opcode: undefined,
        stop: "rts"
      };
    }
    const pc = cpu.pc;
    if (settings.break && settings.break(cpu)) {
      return {
        opcode: cpu.memory[pc],
        stop: "break"
      };
    }
    if (settings.pause && settings.pause(cpu)) {
      return {
        opcode: cpu.memory[pc],
        stop: "pause"
      };
    }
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
    if (settings.slice !== undefined && steps >= settings.slice) {
      return {
        opcode: undefined,
        stop: "slice"
      };
    }
  }
  throw new Error(`GO did not return: $${hexWord(start)}`);
}

export {
  callFromMemory,
  createCpu,
  disassemble,
  executeBytes,
  formatState,
  parseHexBytes,
  runFromMemory
};
