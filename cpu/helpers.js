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

export {
  STACK_PAGE,
  absoluteIndexed,
  adc,
  branch,
  compare,
  loadAccumulator,
  loadRegister,
  opcodeRow,
  pull,
  readWordZeroPage,
  sbc,
  signedOffset,
  zeroPageIndexed
};
