/*jslint indent2, long, node*/
import {opcodeRow} from "./helpers.js";

const opcodes = new Map([
  [
    0x18,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.c = false;
      },
      "incomplete CLC",
      false,
      "CLC",
      "imp"
    )
  ],
  [
    0x38,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.c = true;
      },
      "incomplete SEC",
      false,
      "SEC",
      "imp"
    )
  ],
  [
    0x58,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.i = false;
      },
      "incomplete CLI",
      false,
      "CLI",
      "imp"
    )
  ],
  [
    0x78,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.i = true;
      },
      "incomplete SEI",
      false,
      "SEI",
      "imp"
    )
  ],
  [
    0xb8,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.v = false;
      },
      "incomplete CLV",
      false,
      "CLV",
      "imp"
    )
  ],
  [
    0xd8,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.d = false;
      },
      "incomplete CLD",
      false,
      "CLD",
      "imp"
    )
  ],
  [
    0xf8,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.d = true;
      },
      "incomplete SED",
      false,
      "SED",
      "imp"
    )
  ]
]);

export {opcodes};
