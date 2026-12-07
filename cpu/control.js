/*jslint bitwise, indent2, long, node*/
import {opcodeRow, pull} from "./helpers.js";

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
