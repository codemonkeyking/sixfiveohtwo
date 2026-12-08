/*jslint bitwise, indent2, long, node*/
import {loadAccumulator, loadRegister, opcodeRow} from "./helpers.js";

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
    0xa2,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        loadRegister(cpu, "x", operand);
      },
      "incomplete LDX #oper (A2 needs an operand byte)"
    )
  ],
  [
    0xa6,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        loadRegister(cpu, "x", cpu.memory[operand]);
      },
      "incomplete LDX zero page (A6 needs an operand byte)"
    )
  ],
  [
    0xae,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        loadRegister(cpu, "x", cpu.memory[operand & 0xffff]);
      },
      "incomplete LDX absolute (AE needs two operand bytes)"
    )
  ],
  [
    0xa0,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        loadRegister(cpu, "y", operand);
      },
      "incomplete LDY #oper (A0 needs an operand byte)"
    )
  ],
  [
    0xa4,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        loadRegister(cpu, "y", cpu.memory[operand]);
      },
      "incomplete LDY zero page (A4 needs an operand byte)"
    )
  ],
  [
    0xac,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        loadRegister(cpu, "y", cpu.memory[operand & 0xffff]);
      },
      "incomplete LDY absolute (AC needs two operand bytes)"
    )
  ],
  [
    0x86,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        cpu.memory[operand] = cpu.x;
      },
      "incomplete STX zero page (86 needs an operand byte)"
    )
  ],
  [
    0x8e,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        cpu.memory[operand & 0xffff] = cpu.x;
      },
      "incomplete STX absolute (8E needs two operand bytes)"
    )
  ],
  [
    0x84,
    opcodeRow(
      2,
      3,
      function (cpu, operand) {
        cpu.memory[operand] = cpu.y;
      },
      "incomplete STY zero page (84 needs an operand byte)"
    )
  ],
  [
    0x8c,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        cpu.memory[operand & 0xffff] = cpu.y;
      },
      "incomplete STY absolute (8C needs two operand bytes)"
    )
  ]
]);

export {opcodes};
