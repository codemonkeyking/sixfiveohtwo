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
      "incomplete CLC"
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
      "incomplete SEC"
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
      "incomplete CLI"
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
      "incomplete SEI"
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
      "incomplete CLV"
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
      "incomplete CLD"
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
      "incomplete SED"
    )
  ]
]);

export {opcodes};
