/*jslint bitwise, indent2, long, node*/
import {adc, compare, opcodeRow, sbc} from "./helpers.js";

const opcodes = new Map([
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
  ]
]);

export {opcodes};
