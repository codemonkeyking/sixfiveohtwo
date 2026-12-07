/*jslint bitwise, indent2, long, node*/
import {loadAccumulator, opcodeRow} from "./helpers.js";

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
  ]
]);

export {opcodes};
