/*jslint bitwise, indent2, long, node*/
import {
  loadAccumulator,
  opcodeRow,
  packStatus,
  pull,
  push,
  readWordSamePage,
  unpackStatus
} from "./helpers.js";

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
    0x08,
    opcodeRow(
      1,
      3,
      function (cpu) {
        push(cpu, packStatus(cpu));
      },
      "incomplete PHP"
    )
  ],
  [
    0x20,
    opcodeRow(
      3,
      6,
      function (cpu, operand) {
        const ret = (cpu.pc + 2) & 0xffff;
        push(cpu, (ret >> 8) & 0xff);
        push(cpu, ret & 0xff);
        cpu.pc = operand & 0xffff;
      },
      "incomplete JSR",
      true
    )
  ],
  [
    0x28,
    opcodeRow(
      1,
      4,
      function (cpu) {
        unpackStatus(cpu, pull(cpu));
      },
      "incomplete PLP"
    )
  ],
  [
    0x40,
    opcodeRow(
      1,
      6,
      function (cpu) {
        unpackStatus(cpu, pull(cpu));
        const low = pull(cpu);
        const high = pull(cpu);
        cpu.pc = ((high << 8) | low) & 0xffff;
      },
      "incomplete RTI",
      true
    )
  ],
  [
    0x48,
    opcodeRow(
      1,
      3,
      function (cpu) {
        push(cpu, cpu.a);
      },
      "incomplete PHA"
    )
  ],
  [
    0x4c,
    opcodeRow(
      3,
      3,
      function (cpu, operand) {
        cpu.pc = operand & 0xffff;
      },
      "incomplete JMP absolute",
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
    0x68,
    opcodeRow(
      1,
      4,
      function (cpu) {
        loadAccumulator(cpu, pull(cpu));
      },
      "incomplete PLA"
    )
  ],
  [
    0x6c,
    opcodeRow(
      3,
      5,
      function (cpu, operand) {
        cpu.pc = readWordSamePage(cpu, operand);
      },
      "incomplete JMP indirect",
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

export {opcodes};
