/*jslint bitwise, indent2, long, node*/
const STACK_PAGE = 0x0100;

function loadRegister(cpu, name, value) {
  const byte = value & 0xff;
  if (name === "a") {
    cpu.a = byte;
  } else if (name === "x") {
    cpu.x = byte;
  } else {
    cpu.y = byte;
  }
  cpu.n = (byte & 0x80) !== 0;
  cpu.z = byte === 0;
}

function loadAccumulator(cpu, value) {
  loadRegister(cpu, "a", value);
}

function zeroPageIndexed(operand, index) {
  return (operand + index) & 0xff;
}

function absoluteIndexed(cpu, base, index, extraOnCross) {
  const start = base & 0xffff;
  const addr = (start + (index & 0xff)) & 0xffff;
  if (extraOnCross && (start >> 8) !== (addr >> 8)) {
    cpu.cycles += 1;
  }
  return addr;
}

function readWordZeroPage(cpu, addr) {
  const loAddr = addr & 0xff;
  const hiAddr = (loAddr + 1) & 0xff;
  return cpu.memory[loAddr] | (cpu.memory[hiAddr] << 8);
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

function compare(cpu, left, value) {
  const l = left & 0xff;
  const m = value & 0xff;
  const result = (l - m) & 0xff;
  cpu.c = l >= m;
  cpu.n = (result & 0x80) !== 0;
  cpu.z = result === 0;
}

function aluAddress(cpu, operand, mode, extraOnCross) {
  if (mode === "zp") {
    return operand & 0xff;
  }
  if (mode === "zpx") {
    return zeroPageIndexed(operand, cpu.x);
  }
  if (mode === "abs") {
    return operand & 0xffff;
  }
  if (mode === "absx") {
    return absoluteIndexed(cpu, operand, cpu.x, extraOnCross);
  }
  if (mode === "absy") {
    return absoluteIndexed(cpu, operand, cpu.y, extraOnCross);
  }
  if (mode === "indx") {
    return readWordZeroPage(cpu, zeroPageIndexed(operand, cpu.x));
  }
  return absoluteIndexed(
    cpu,
    readWordZeroPage(cpu, operand),
    cpu.y,
    extraOnCross
  );
}

function readAlu(cpu, operand, mode, extraOnCross) {
  if (mode === "imm") {
    return operand & 0xff;
  }
  return cpu.memory[aluAddress(cpu, operand, mode, extraOnCross)];
}

function readModifyWrite(cpu, operand, mode, transform) {
  const addr = aluAddress(cpu, operand, mode, false);
  const result = transform(cpu, cpu.memory[addr]) & 0xff;
  cpu.memory[addr] = result;
  return result;
}

function setNZ(cpu, value) {
  const byte = value & 0xff;
  cpu.n = (byte & 0x80) !== 0;
  cpu.z = byte === 0;
  return byte;
}

function andOp(cpu, value) {
  loadAccumulator(cpu, cpu.a & value);
}

function oraOp(cpu, value) {
  loadAccumulator(cpu, cpu.a | value);
}

function eorOp(cpu, value) {
  loadAccumulator(cpu, cpu.a ^ value);
}

function bitTest(cpu, value) {
  const m = value & 0xff;
  cpu.n = (m & 0x80) !== 0;
  cpu.v = (m & 0x40) !== 0;
  cpu.z = (cpu.a & m) === 0;
}

function aslByte(cpu, value) {
  const m = value & 0xff;
  cpu.c = (m & 0x80) !== 0;
  return setNZ(cpu, m << 1);
}

function lsrByte(cpu, value) {
  const m = value & 0xff;
  cpu.c = (m & 0x01) !== 0;
  return setNZ(cpu, m >> 1);
}

function rolByte(cpu, value) {
  const m = value & 0xff;
  const carryIn = (
    cpu.c
    ? 1
    : 0
  );
  cpu.c = (m & 0x80) !== 0;
  return setNZ(cpu, (m << 1) | carryIn);
}

function rorByte(cpu, value) {
  const m = value & 0xff;
  const carryIn = (
    cpu.c
    ? 0x80
    : 0
  );
  cpu.c = (m & 0x01) !== 0;
  return setNZ(cpu, (m >> 1) | carryIn);
}

function incByte(cpu, value) {
  return setNZ(cpu, (value + 1) & 0xff);
}

function decByte(cpu, value) {
  return setNZ(cpu, (value - 1) & 0xff);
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

function push(cpu, value) {
  cpu.memory[STACK_PAGE + cpu.s] = value & 0xff;
  cpu.s = (cpu.s - 1) & 0xff;
}

function pull(cpu) {
  cpu.s = (cpu.s + 1) & 0xff;
  return cpu.memory[STACK_PAGE + cpu.s];
}

function packStatus(cpu) {
  let status = 0x30;
  if (cpu.c) {
    status |= 0x01;
  }
  if (cpu.z) {
    status |= 0x02;
  }
  if (cpu.i) {
    status |= 0x04;
  }
  if (cpu.d) {
    status |= 0x08;
  }
  if (cpu.v) {
    status |= 0x40;
  }
  if (cpu.n) {
    status |= 0x80;
  }
  return status;
}

function unpackStatus(cpu, value) {
  const byte = value & 0xff;
  cpu.c = (byte & 0x01) !== 0;
  cpu.z = (byte & 0x02) !== 0;
  cpu.i = (byte & 0x04) !== 0;
  cpu.d = (byte & 0x08) !== 0;
  cpu.v = (byte & 0x40) !== 0;
  cpu.n = (byte & 0x80) !== 0;
}

function readWordSamePage(cpu, addr) {
  const start = addr & 0xffff;
  const highAddr = (start & 0xff00) | ((start + 1) & 0xff);
  return cpu.memory[start] | (cpu.memory[highAddr] << 8);
}

function opcodeRow(bytes, cycles, execute, missing, flow, mnemonic, mode) {
  return {
    bytes,
    cycles,
    execute,
    flow: Boolean(flow),
    missing,
    mnemonic,
    mode
  };
}

export {
  STACK_PAGE,
  absoluteIndexed,
  adc,
  aluAddress,
  andOp,
  aslByte,
  bitTest,
  branch,
  compare,
  decByte,
  eorOp,
  incByte,
  loadAccumulator,
  loadRegister,
  lsrByte,
  opcodeRow,
  oraOp,
  packStatus,
  pull,
  push,
  readAlu,
  readModifyWrite,
  readWordSamePage,
  readWordZeroPage,
  rolByte,
  rorByte,
  sbc,
  signedOffset,
  unpackStatus,
  zeroPageIndexed
};
