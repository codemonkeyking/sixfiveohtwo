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
    0xb8,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.v = false;
      },
      "incomplete CLV"
    )
  ]
]);

export {opcodes};
