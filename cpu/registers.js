/*jslint bitwise, indent2, long, node*/
import {
  absoluteIndexed,
  loadAccumulator,
  loadRegister,
  opcodeRow,
  readWordZeroPage,
  zeroPageIndexed
} from "./helpers.js";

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
  ],
  [
    0xb5,
    opcodeRow(
      2,
      4,
      function (cpu, operand) {
        loadAccumulator(
          cpu,
          cpu.memory[zeroPageIndexed(operand, cpu.x)]
        );
      },
      "incomplete LDA zero page,X (B5 needs an operand byte)"
    )
  ],
  [
    0x95,
    opcodeRow(
      2,
      4,
      function (cpu, operand) {
        cpu.memory[zeroPageIndexed(operand, cpu.x)] = cpu.a;
      },
      "incomplete STA zero page,X (95 needs an operand byte)"
    )
  ],
  [
    0xb4,
    opcodeRow(
      2,
      4,
      function (cpu, operand) {
        loadRegister(
          cpu,
          "y",
          cpu.memory[zeroPageIndexed(operand, cpu.x)]
        );
      },
      "incomplete LDY zero page,X (B4 needs an operand byte)"
    )
  ],
  [
    0x94,
    opcodeRow(
      2,
      4,
      function (cpu, operand) {
        cpu.memory[zeroPageIndexed(operand, cpu.x)] = cpu.y;
      },
      "incomplete STY zero page,X (94 needs an operand byte)"
    )
  ],
  [
    0xb6,
    opcodeRow(
      2,
      4,
      function (cpu, operand) {
        loadRegister(
          cpu,
          "x",
          cpu.memory[zeroPageIndexed(operand, cpu.y)]
        );
      },
      "incomplete LDX zero page,Y (B6 needs an operand byte)"
    )
  ],
  [
    0x96,
    opcodeRow(
      2,
      4,
      function (cpu, operand) {
        cpu.memory[zeroPageIndexed(operand, cpu.y)] = cpu.x;
      },
      "incomplete STX zero page,Y (96 needs an operand byte)"
    )
  ],
  [
    0xbd,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        const addr = absoluteIndexed(cpu, operand, cpu.x, true);
        loadAccumulator(cpu, cpu.memory[addr]);
      },
      "incomplete LDA absolute,X (BD needs two operand bytes)"
    )
  ],
  [
    0xb9,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        const addr = absoluteIndexed(cpu, operand, cpu.y, true);
        loadAccumulator(cpu, cpu.memory[addr]);
      },
      "incomplete LDA absolute,Y (B9 needs two operand bytes)"
    )
  ],
  [
    0xbe,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        const addr = absoluteIndexed(cpu, operand, cpu.y, true);
        loadRegister(cpu, "x", cpu.memory[addr]);
      },
      "incomplete LDX absolute,Y (BE needs two operand bytes)"
    )
  ],
  [
    0xbc,
    opcodeRow(
      3,
      4,
      function (cpu, operand) {
        const addr = absoluteIndexed(cpu, operand, cpu.x, true);
        loadRegister(cpu, "y", cpu.memory[addr]);
      },
      "incomplete LDY absolute,X (BC needs two operand bytes)"
    )
  ],
  [
    0x9d,
    opcodeRow(
      3,
      5,
      function (cpu, operand) {
        const addr = absoluteIndexed(cpu, operand, cpu.x, false);
        cpu.memory[addr] = cpu.a;
      },
      "incomplete STA absolute,X (9D needs two operand bytes)"
    )
  ],
  [
    0x99,
    opcodeRow(
      3,
      5,
      function (cpu, operand) {
        const addr = absoluteIndexed(cpu, operand, cpu.y, false);
        cpu.memory[addr] = cpu.a;
      },
      "incomplete STA absolute,Y (99 needs two operand bytes)"
    )
  ],
  [
    0xa1,
    opcodeRow(
      2,
      6,
      function (cpu, operand) {
        const addr = readWordZeroPage(
          cpu,
          zeroPageIndexed(operand, cpu.x)
        );
        loadAccumulator(cpu, cpu.memory[addr]);
      },
      "incomplete LDA (indirect,X) (A1 needs an operand byte)"
    )
  ],
  [
    0x81,
    opcodeRow(
      2,
      6,
      function (cpu, operand) {
        const addr = readWordZeroPage(
          cpu,
          zeroPageIndexed(operand, cpu.x)
        );
        cpu.memory[addr] = cpu.a;
      },
      "incomplete STA (indirect,X) (81 needs an operand byte)"
    )
  ],
  [
    0xb1,
    opcodeRow(
      2,
      5,
      function (cpu, operand) {
        const addr = absoluteIndexed(
          cpu,
          readWordZeroPage(cpu, operand),
          cpu.y,
          true
        );
        loadAccumulator(cpu, cpu.memory[addr]);
      },
      "incomplete LDA (indirect),Y (B1 needs an operand byte)"
    )
  ],
  [
    0x91,
    opcodeRow(
      2,
      6,
      function (cpu, operand) {
        const addr = absoluteIndexed(
          cpu,
          readWordZeroPage(cpu, operand),
          cpu.y,
          false
        );
        cpu.memory[addr] = cpu.a;
      },
      "incomplete STA (indirect),Y (91 needs an operand byte)"
    )
  ],
  [
    0x8a,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "a", cpu.x);
      },
      "incomplete TXA"
    )
  ],
  [
    0x98,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "a", cpu.y);
      },
      "incomplete TYA"
    )
  ],
  [
    0x9a,
    opcodeRow(
      1,
      2,
      function (cpu) {
        cpu.s = cpu.x & 0xff;
      },
      "incomplete TXS"
    )
  ],
  [
    0xa8,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "y", cpu.a);
      },
      "incomplete TAY"
    )
  ],
  [
    0xaa,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "x", cpu.a);
      },
      "incomplete TAX"
    )
  ],
  [
    0xba,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "x", cpu.s);
      },
      "incomplete TSX"
    )
  ]
]);

export {opcodes};
