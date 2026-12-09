/*jslint bitwise, indent2, long, node*/
const IMPLIED = {
  BRK: 0x00,
  CLC: 0x18,
  CLD: 0xd8,
  CLI: 0x58,
  CLV: 0xb8,
  DEX: 0xca,
  DEY: 0x88,
  INX: 0xe8,
  INY: 0xc8,
  NOP: 0xea,
  PHA: 0x48,
  PHP: 0x08,
  PLA: 0x68,
  PLP: 0x28,
  RTI: 0x40,
  RTS: 0x60,
  SEC: 0x38,
  SED: 0xf8,
  SEI: 0x78,
  TAX: 0xaa,
  TAY: 0xa8,
  TSX: 0xba,
  TXA: 0x8a,
  TXS: 0x9a,
  TYA: 0x98
};

const ACC = {
  ASL: 0x0a,
  LSR: 0x4a,
  ROL: 0x2a,
  ROR: 0x6a
};

const IMM = {
  ADC: 0x69,
  AND: 0x29,
  CMP: 0xc9,
  CPX: 0xe0,
  CPY: 0xc0,
  EOR: 0x49,
  LDA: 0xa9,
  LDX: 0xa2,
  LDY: 0xa0,
  ORA: 0x09,
  SBC: 0xe9
};

const ZP = {
  ADC: 0x65,
  AND: 0x25,
  ASL: 0x06,
  BIT: 0x24,
  CMP: 0xc5,
  CPX: 0xe4,
  CPY: 0xc4,
  DEC: 0xc6,
  EOR: 0x45,
  INC: 0xe6,
  LDA: 0xa5,
  LDX: 0xa6,
  LDY: 0xa4,
  LSR: 0x46,
  ORA: 0x05,
  ROL: 0x26,
  ROR: 0x66,
  SBC: 0xe5,
  STA: 0x85,
  STX: 0x86,
  STY: 0x84
};

const ZPX = {
  ADC: 0x75,
  AND: 0x35,
  ASL: 0x16,
  CMP: 0xd5,
  DEC: 0xd6,
  EOR: 0x55,
  INC: 0xf6,
  LDA: 0xb5,
  LDY: 0xb4,
  LSR: 0x56,
  ORA: 0x15,
  ROL: 0x36,
  ROR: 0x76,
  SBC: 0xf5,
  STA: 0x95,
  STY: 0x94
};

const ZPY = {
  LDX: 0xb6,
  STX: 0x96
};

const ABS = {
  ADC: 0x6d,
  AND: 0x2d,
  ASL: 0x0e,
  BIT: 0x2c,
  CMP: 0xcd,
  CPX: 0xec,
  CPY: 0xcc,
  DEC: 0xce,
  EOR: 0x4d,
  INC: 0xee,
  JMP: 0x4c,
  JSR: 0x20,
  LDA: 0xad,
  LDX: 0xae,
  LDY: 0xac,
  LSR: 0x4e,
  ORA: 0x0d,
  ROL: 0x2e,
  ROR: 0x6e,
  SBC: 0xed,
  STA: 0x8d,
  STX: 0x8e,
  STY: 0x8c
};

const ABSX = {
  ADC: 0x7d,
  AND: 0x3d,
  ASL: 0x1e,
  CMP: 0xdd,
  DEC: 0xde,
  EOR: 0x5d,
  INC: 0xfe,
  LDA: 0xbd,
  LDY: 0xbc,
  LSR: 0x5e,
  ORA: 0x1d,
  ROL: 0x3e,
  ROR: 0x7e,
  SBC: 0xfd,
  STA: 0x9d
};

const ABSY = {
  ADC: 0x79,
  AND: 0x39,
  CMP: 0xd9,
  EOR: 0x59,
  LDA: 0xb9,
  LDX: 0xbe,
  ORA: 0x19,
  SBC: 0xf9,
  STA: 0x99
};

const INDX = {
  ADC: 0x61,
  AND: 0x21,
  CMP: 0xc1,
  EOR: 0x41,
  LDA: 0xa1,
  ORA: 0x01,
  SBC: 0xe1,
  STA: 0x81
};

const INDY = {
  ADC: 0x71,
  AND: 0x31,
  CMP: 0xd1,
  EOR: 0x51,
  LDA: 0xb1,
  ORA: 0x11,
  SBC: 0xf1,
  STA: 0x91
};

const REL = {
  BCC: 0x90,
  BCS: 0xb0,
  BEQ: 0xf0,
  BMI: 0x30,
  BNE: 0xd0,
  BPL: 0x10,
  BVC: 0x50,
  BVS: 0x70
};

function fail(message) {
  throw new Error(message);
}

function stripComment(line) {
  let inQuote = false;
  let i = 0;
  while (i < line.length) {
    const ch = line.charAt(i);
    if (ch === "\"") {
      inQuote = !inQuote;
    } else if (ch === ";" && !inQuote) {
      return line.slice(0, i);
    }
    i += 1;
  }
  return line;
}

function parseNumber(text) {
  if (text.charAt(0) === "$") {
    const hex = parseInt(text.slice(1), 16);
    if (Number.isNaN(hex)) {
      fail(`invalid hex: ${text}`);
    }
    return hex;
  }
  if (/^[0-9]+$/.test(text)) {
    return parseInt(text, 10);
  }
  return undefined;
}

function parseValue(text, labels) {
  let raw = text.trim();
  let mask = 0xffff;
  if (raw.charAt(0) === "<") {
    mask = 0xff;
    raw = raw.slice(1);
  } else if (raw.charAt(0) === ">") {
    mask = 0xff00;
    raw = raw.slice(1);
  }
  const plus = raw.indexOf("+");
  let base = raw;
  let extra = 0;
  if (plus > 0) {
    base = raw.slice(0, plus);
    extra = parseNumber(raw.slice(plus + 1));
    if (extra === undefined) {
      fail(`invalid offset: ${raw}`);
    }
  }
  let value = parseNumber(base);
  if (value === undefined) {
    if (!Object.prototype.hasOwnProperty.call(labels, base)) {
      return undefined;
    }
    value = labels[base];
  }
  value = (value + extra) & 0xffff;
  if (mask === 0xff) {
    return value & 0xff;
  }
  if (mask === 0xff00) {
    return (value >> 8) & 0xff;
  }
  return value;
}

function decodeQuoted(text) {
  const trimmed = text.trim();
  if (trimmed.charAt(0) !== "\"" || trimmed.charAt(trimmed.length - 1) !== "\"") {
    fail(`invalid text: ${text}`);
  }
  return trimmed.slice(1, -1);
}

function classifyOperand(operand) {
  if (operand === undefined || operand === "") {
    return {mode: "implied"};
  }
  const t = operand.replace(/\s+/g, "");
  if (t === "A") {
    return {mode: "acc"};
  }
  if (t.charAt(0) === "#") {
    return {expr: t.slice(1), mode: "imm"};
  }
  const indy = t.match(/^\((.+)\),Y$/i);
  if (indy) {
    return {expr: indy[1], mode: "indy"};
  }
  const indx = t.match(/^\((.+),X\)$/i);
  if (indx) {
    return {expr: indx[1], mode: "indx"};
  }
  const ind = t.match(/^\((.+)\)$/);
  if (ind) {
    return {expr: ind[1], mode: "ind"};
  }
  const idx = t.match(/^(.+),X$/i);
  if (idx) {
    return {expr: idx[1], mode: "x"};
  }
  const idy = t.match(/^(.+),Y$/i);
  if (idy) {
    return {expr: idy[1], mode: "y"};
  }
  return {expr: t, mode: "addr"};
}

function isZp(value) {
  return value !== undefined && value >= 0 && value <= 0xff;
}

function encodeOp(mnem, operand, labels, pc, resolve) {
  const name = mnem.toUpperCase();
  const parts = classifyOperand(operand);
  if (Object.prototype.hasOwnProperty.call(REL, name)) {
    if (!resolve) {
      return {size: 2};
    }
    const target = parseValue(parts.expr || operand, labels);
    if (target === undefined) {
      fail(`undefined label: ${operand}`);
    }
    const offset = target - (pc + 2);
    if (offset < -128 || offset > 127) {
      fail(`branch out of range: ${operand}`);
    }
    return {bytes: [REL[name], offset & 0xff]};
  }
  if (parts.mode === "implied") {
    if (!Object.prototype.hasOwnProperty.call(IMPLIED, name)) {
      fail(`unknown mnemonic: ${mnem}`);
    }
    if (!resolve) {
      return {size: 1};
    }
    return {bytes: [IMPLIED[name]]};
  }
  if (parts.mode === "acc") {
    if (!Object.prototype.hasOwnProperty.call(ACC, name)) {
      fail(`unknown mnemonic: ${mnem}`);
    }
    if (!resolve) {
      return {size: 1};
    }
    return {bytes: [ACC[name]]};
  }
  if (parts.mode === "imm") {
    if (!Object.prototype.hasOwnProperty.call(IMM, name)) {
      fail(`unknown mnemonic: ${mnem}`);
    }
    if (!resolve) {
      return {size: 2};
    }
    const value = parseValue(parts.expr, labels);
    if (value === undefined) {
      fail(`undefined label: ${parts.expr}`);
    }
    return {bytes: [IMM[name], value & 0xff]};
  }
  if (parts.mode === "indx") {
    if (!resolve) {
      return {size: 2};
    }
    const value = parseValue(parts.expr, labels);
    if (value === undefined) {
      fail(`undefined label: ${parts.expr}`);
    }
    return {bytes: [INDX[name], value & 0xff]};
  }
  if (parts.mode === "indy") {
    if (!resolve) {
      return {size: 2};
    }
    const value = parseValue(parts.expr, labels);
    if (value === undefined) {
      fail(`undefined label: ${parts.expr}`);
    }
    return {bytes: [INDY[name], value & 0xff]};
  }
  if (parts.mode === "ind") {
    if (name !== "JMP") {
      fail(`unknown mnemonic: ${mnem}`);
    }
    if (!resolve) {
      return {size: 3};
    }
    const value = parseValue(parts.expr, labels);
    if (value === undefined) {
      fail(`undefined label: ${parts.expr}`);
    }
    return {bytes: [0x6c, value & 0xff, (value >> 8) & 0xff]};
  }
  const expr = parts.expr;
  if (!resolve) {
    let peek = parseNumber(expr);
    if (peek === undefined) {
      peek = parseValue(expr, labels);
    }
    if (parts.mode === "x") {
      if (isZp(peek) && Object.prototype.hasOwnProperty.call(ZPX, name)) {
        return {size: 2};
      }
      return {size: 3};
    }
    if (parts.mode === "y") {
      if (isZp(peek) && Object.prototype.hasOwnProperty.call(ZPY, name)) {
        return {size: 2};
      }
      return {size: 3};
    }
    if (isZp(peek) && Object.prototype.hasOwnProperty.call(ZP, name) && name !== "JMP" && name !== "JSR") {
      return {size: 2};
    }
    return {size: 3};
  }
  const value = parseValue(expr, labels);
  if (value === undefined) {
    fail(`undefined label: ${expr}`);
  }
  if (parts.mode === "x") {
    if (isZp(value) && Object.prototype.hasOwnProperty.call(ZPX, name)) {
      return {bytes: [ZPX[name], value & 0xff]};
    }
    return {bytes: [ABSX[name], value & 0xff, (value >> 8) & 0xff]};
  }
  if (parts.mode === "y") {
    if (isZp(value) && Object.prototype.hasOwnProperty.call(ZPY, name)) {
      return {bytes: [ZPY[name], value & 0xff]};
    }
    return {bytes: [ABSY[name], value & 0xff, (value >> 8) & 0xff]};
  }
  if (isZp(value) && Object.prototype.hasOwnProperty.call(ZP, name) && name !== "JMP" && name !== "JSR") {
    return {bytes: [ZP[name], value & 0xff]};
  }
  if (!Object.prototype.hasOwnProperty.call(ABS, name)) {
    fail(`unknown mnemonic: ${mnem}`);
  }
  return {bytes: [ABS[name], value & 0xff, (value >> 8) & 0xff]};
}

function splitArgs(text) {
  if (!text) {
    return [];
  }
  return text.split(",").map(function (part) {
    return part.trim();
  });
}

function substitute(line, names, values) {
  return line.split(/([^A-Za-z0-9_]+)/).map(function (token) {
    const idx = names.indexOf(token);
    if (idx === -1) {
      return token;
    }
    return values[idx];
  }).join("");
}

function expandMacros(lines) {
  const macros = Object.create(null);
  const out = [];
  let i = 0;
  while (i < lines.length) {
    const trimmed = lines[i].trim();
    const macroHdr = trimmed.match(/^\.macro\s+(\w+)(.*)$/i);
    if (macroHdr) {
      const name = macroHdr[1];
      const params = splitArgs(macroHdr[2].trim());
      const body = [];
      i += 1;
      while (i < lines.length && !(/^\s*\.endmacro\b/i).test(lines[i])) {
        body.push(lines[i]);
        i += 1;
      }
      if (i >= lines.length) {
        fail("missing .endmacro");
      }
      macros[name] = {body, params};
      i += 1;
    } else {
      const invoke = trimmed.match(/^(\w+)(?:\s+(.*))?$/);
      if (invoke && Object.prototype.hasOwnProperty.call(macros, invoke[1])) {
        const values = splitArgs(invoke[2] || "");
        macros[invoke[1]].body.forEach(function (bodyLine) {
          out.push(substitute(bodyLine, macros[invoke[1]].params, values));
        });
      } else {
        out.push(lines[i]);
      }
      i += 1;
    }
  }
  return out;
}

function normalizeLines(source) {
  return source.split(/\n/).map(function (line) {
    return stripComment(line).trim();
  }).filter(function (line) {
    return line.length > 0;
  });
}

function parseOrg(line) {
  const star = line.match(/^\*\s*=\s*(.+)$/);
  if (star) {
    return star[1];
  }
  const org = line.match(/^\.org\s+(.+)$/i);
  if (org) {
    return org[1];
  }
  return undefined;
}

function emitBytes(line, labels, pc, resolve) {
  const orgExpr = parseOrg(line);
  if (orgExpr) {
    const addr = parseValue(orgExpr, labels);
    if (addr === undefined) {
      fail(`invalid origin: ${line}`);
    }
    return {bytes: [], pc: addr};
  }
  const equ = line.match(/^(\w+)\s*=\s*(.+)$/);
  if (equ && !(/^[A-Za-z]{3}$/).test(equ[1])) {
    return {bytes: [], pc};
  }
  const byt = line.match(/^\.byte\s+(.+)$/i);
  if (byt) {
    const parts = splitArgs(byt[1]);
    if (!resolve) {
      return {bytes: [], pc: (pc + parts.length) & 0xffff};
    }
    const bytes = parts.map(function (part) {
      const value = parseValue(part, labels);
      if (value === undefined) {
        fail(`undefined label: ${part}`);
      }
      return value & 0xff;
    });
    return {bytes, pc: (pc + bytes.length) & 0xffff};
  }
  const textDir = line.match(/^\.text\s+(.+)$/i);
  if (textDir) {
    const chars = decodeQuoted(textDir[1]);
    if (!resolve) {
      return {bytes: [], pc: (pc + chars.length) & 0xffff};
    }
    const bytes = [];
    let t = 0;
    while (t < chars.length) {
      bytes.push(chars.charCodeAt(t) & 0xff);
      t += 1;
    }
    return {bytes, pc: (pc + bytes.length) & 0xffff};
  }
  let rest = line;
  const labeled = rest.match(/^(\w+):\s*(.*)$/);
  if (labeled) {
    rest = labeled[2].trim();
    if (rest === "") {
      return {bytes: [], pc};
    }
  }
  const inst = rest.match(/^([A-Za-z]{3})(?:\s+(.*))?$/);
  if (!inst) {
    fail(`unknown mnemonic: ${line}`);
  }
  const encoded = encodeOp(inst[1], inst[2], labels, pc, resolve);
  if (!resolve) {
    return {bytes: [], pc: (pc + encoded.size) & 0xffff};
  }
  return {bytes: encoded.bytes, pc: (pc + encoded.bytes.length) & 0xffff};
}

function assemble(cpu, source) {
  const snapshot = new Uint8Array(cpu.memory);
  const lines = expandMacros(normalizeLines(source));
  const labels = Object.create(null);
  let pc = 0;
  lines.forEach(function (line) {
    const equ = line.match(/^(\w+)\s*=\s*(.+)$/);
    if (equ && parseOrg(line) === undefined && !(/^[A-Za-z]{3}$/).test(equ[1])) {
      const value = parseValue(equ[2], labels);
      if (value === undefined) {
        fail(`invalid constant: ${line}`);
      }
      labels[equ[1]] = value;
      return;
    }
    const labeled = line.match(/^(\w+):/);
    if (labeled) {
      labels[labeled[1]] = pc;
    }
    const step = emitBytes(line, labels, pc, false);
    pc = step.pc;
  });
  pc = 0;
  const writes = [];
  lines.forEach(function (line) {
    const step = emitBytes(line, labels, pc, true);
    if (step.bytes.length > 0) {
      writes.push({addr: pc, bytes: step.bytes});
    }
    pc = step.pc;
  });
  writes.forEach(function (write) {
    let i = 0;
    while (i < write.bytes.length) {
      snapshot[(write.addr + i) & 0xffff] = write.bytes[i];
      i += 1;
    }
  });
  cpu.memory.set(snapshot);
}

export {assemble};
