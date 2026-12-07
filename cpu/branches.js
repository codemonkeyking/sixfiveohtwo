/*jslint indent2, long, node*/
import {branch, opcodeRow} from "./helpers.js";

const opcodes = new Map([
  [
    0x10,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, !cpu.n);
      },
      "incomplete BPL (10 needs an operand byte)",
      true
    )
  ],
  [
    0x30,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, cpu.n);
      },
      "incomplete BMI (30 needs an operand byte)",
      true
    )
  ],
  [
    0x50,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, !cpu.v);
      },
      "incomplete BVC (50 needs an operand byte)",
      true
    )
  ],
  [
    0x70,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, cpu.v);
      },
      "incomplete BVS (70 needs an operand byte)",
      true
    )
  ],
  [
    0x90,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, !cpu.c);
      },
      "incomplete BCC (90 needs an operand byte)",
      true
    )
  ],
  [
    0xb0,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, cpu.c);
      },
      "incomplete BCS (B0 needs an operand byte)",
      true
    )
  ],
  [
    0xd0,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, !cpu.z);
      },
      "incomplete BNE (D0 needs an operand byte)",
      true
    )
  ],
  [
    0xf0,
    opcodeRow(
      2,
      2,
      function (cpu, operand) {
        branch(cpu, operand, cpu.z);
      },
      "incomplete BEQ (F0 needs an operand byte)",
      true
    )
  ]
]);

export {opcodes};
