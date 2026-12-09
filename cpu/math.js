/*jslint bitwise, indent2, long, node*/
import {
  adc,
  andOp,
  aslByte,
  bitTest,
  compare,
  decByte,
  eorOp,
  incByte,
  loadRegister,
  lsrByte,
  opcodeRow,
  oraOp,
  readAlu,
  readModifyWrite,
  rolByte,
  rorByte,
  sbc
} from "./helpers.js";

function applyRead(mode, extra, apply) {
  return function (cpu, operand) {
    apply(cpu, readAlu(cpu, operand, mode, extra));
  };
}

function applyCompare(register, mode, extra) {
  return function (cpu, operand) {
    const left = (
      register === "x"
      ? cpu.x
      : (
        register === "y"
        ? cpu.y
        : cpu.a
      )
    );
    compare(cpu, left, readAlu(cpu, operand, mode, extra));
  };
}

function applyRmw(mode, transform) {
  return function (cpu, operand) {
    readModifyWrite(cpu, operand, mode, transform);
  };
}

function applyAcc(transform) {
  return function (cpu) {
    cpu.a = transform(cpu, cpu.a);
  };
}

const opcodes = new Map([
  [
    0x01,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, oraOp),
      "incomplete ORA (indirect,X) (01 needs an operand byte)",
      false,
      "ORA",
      "indx"
    )
  ],
  [
    0x05,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, oraOp),
      "incomplete ORA zero page (05 needs an operand byte)",
      false,
      "ORA",
      "zp"
    )
  ],
  [
    0x06,
    opcodeRow(
      2,
      5,
      applyRmw("zp", aslByte),
      "incomplete ASL zero page (06 needs an operand byte)",
      false,
      "ASL",
      "zp"
    )
  ],
  [
    0x09,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, oraOp),
      "incomplete ORA #oper (09 needs an operand byte)",
      false,
      "ORA",
      "imm"
    )
  ],
  [
    0x0a,
    opcodeRow(1, 2, applyAcc(aslByte), "incomplete ASL A", false, "ASL", "acc")
  ],
  [
    0x0d,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, oraOp),
      "incomplete ORA absolute (0D needs two operand bytes)",
      false,
      "ORA",
      "abs"
    )
  ],
  [
    0x0e,
    opcodeRow(
      3,
      6,
      applyRmw("abs", aslByte),
      "incomplete ASL absolute (0E needs two operand bytes)",
      false,
      "ASL",
      "abs"
    )
  ],
  [
    0x11,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, oraOp),
      "incomplete ORA (indirect),Y (11 needs an operand byte)",
      false,
      "ORA",
      "indy"
    )
  ],
  [
    0x15,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, oraOp),
      "incomplete ORA zero page,X (15 needs an operand byte)",
      false,
      "ORA",
      "zpx"
    )
  ],
  [
    0x16,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", aslByte),
      "incomplete ASL zero page,X (16 needs an operand byte)",
      false,
      "ASL",
      "zpx"
    )
  ],
  [
    0x19,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, oraOp),
      "incomplete ORA absolute,Y (19 needs two operand bytes)",
      false,
      "ORA",
      "absy"
    )
  ],
  [
    0x1d,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, oraOp),
      "incomplete ORA absolute,X (1D needs two operand bytes)",
      false,
      "ORA",
      "absx"
    )
  ],
  [
    0x1e,
    opcodeRow(
      3,
      7,
      applyRmw("absx", aslByte),
      "incomplete ASL absolute,X (1E needs two operand bytes)",
      false,
      "ASL",
      "absx"
    )
  ],
  [
    0x21,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, andOp),
      "incomplete AND (indirect,X) (21 needs an operand byte)",
      false,
      "AND",
      "indx"
    )
  ],
  [
    0x24,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, bitTest),
      "incomplete BIT zero page (24 needs an operand byte)",
      false,
      "BIT",
      "zp"
    )
  ],
  [
    0x25,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, andOp),
      "incomplete AND zero page (25 needs an operand byte)",
      false,
      "AND",
      "zp"
    )
  ],
  [
    0x26,
    opcodeRow(
      2,
      5,
      applyRmw("zp", rolByte),
      "incomplete ROL zero page (26 needs an operand byte)",
      false,
      "ROL",
      "zp"
    )
  ],
  [
    0x29,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, andOp),
      "incomplete AND #oper (29 needs an operand byte)",
      false,
      "AND",
      "imm"
    )
  ],
  [
    0x2a,
    opcodeRow(1, 2, applyAcc(rolByte), "incomplete ROL A", false, "ROL", "acc")
  ],
  [
    0x2c,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, bitTest),
      "incomplete BIT absolute (2C needs two operand bytes)",
      false,
      "BIT",
      "abs"
    )
  ],
  [
    0x2d,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, andOp),
      "incomplete AND absolute (2D needs two operand bytes)",
      false,
      "AND",
      "abs"
    )
  ],
  [
    0x2e,
    opcodeRow(
      3,
      6,
      applyRmw("abs", rolByte),
      "incomplete ROL absolute (2E needs two operand bytes)",
      false,
      "ROL",
      "abs"
    )
  ],
  [
    0x31,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, andOp),
      "incomplete AND (indirect),Y (31 needs an operand byte)",
      false,
      "AND",
      "indy"
    )
  ],
  [
    0x35,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, andOp),
      "incomplete AND zero page,X (35 needs an operand byte)",
      false,
      "AND",
      "zpx"
    )
  ],
  [
    0x36,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", rolByte),
      "incomplete ROL zero page,X (36 needs an operand byte)",
      false,
      "ROL",
      "zpx"
    )
  ],
  [
    0x39,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, andOp),
      "incomplete AND absolute,Y (39 needs two operand bytes)",
      false,
      "AND",
      "absy"
    )
  ],
  [
    0x3d,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, andOp),
      "incomplete AND absolute,X (3D needs two operand bytes)",
      false,
      "AND",
      "absx"
    )
  ],
  [
    0x3e,
    opcodeRow(
      3,
      7,
      applyRmw("absx", rolByte),
      "incomplete ROL absolute,X (3E needs two operand bytes)",
      false,
      "ROL",
      "absx"
    )
  ],
  [
    0x41,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, eorOp),
      "incomplete EOR (indirect,X) (41 needs an operand byte)",
      false,
      "EOR",
      "indx"
    )
  ],
  [
    0x45,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, eorOp),
      "incomplete EOR zero page (45 needs an operand byte)",
      false,
      "EOR",
      "zp"
    )
  ],
  [
    0x46,
    opcodeRow(
      2,
      5,
      applyRmw("zp", lsrByte),
      "incomplete LSR zero page (46 needs an operand byte)",
      false,
      "LSR",
      "zp"
    )
  ],
  [
    0x49,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, eorOp),
      "incomplete EOR #oper (49 needs an operand byte)",
      false,
      "EOR",
      "imm"
    )
  ],
  [
    0x4a,
    opcodeRow(1, 2, applyAcc(lsrByte), "incomplete LSR A", false, "LSR", "acc")
  ],
  [
    0x4d,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, eorOp),
      "incomplete EOR absolute (4D needs two operand bytes)",
      false,
      "EOR",
      "abs"
    )
  ],
  [
    0x4e,
    opcodeRow(
      3,
      6,
      applyRmw("abs", lsrByte),
      "incomplete LSR absolute (4E needs two operand bytes)",
      false,
      "LSR",
      "abs"
    )
  ],
  [
    0x51,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, eorOp),
      "incomplete EOR (indirect),Y (51 needs an operand byte)",
      false,
      "EOR",
      "indy"
    )
  ],
  [
    0x55,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, eorOp),
      "incomplete EOR zero page,X (55 needs an operand byte)",
      false,
      "EOR",
      "zpx"
    )
  ],
  [
    0x56,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", lsrByte),
      "incomplete LSR zero page,X (56 needs an operand byte)",
      false,
      "LSR",
      "zpx"
    )
  ],
  [
    0x59,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, eorOp),
      "incomplete EOR absolute,Y (59 needs two operand bytes)",
      false,
      "EOR",
      "absy"
    )
  ],
  [
    0x5d,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, eorOp),
      "incomplete EOR absolute,X (5D needs two operand bytes)",
      false,
      "EOR",
      "absx"
    )
  ],
  [
    0x5e,
    opcodeRow(
      3,
      7,
      applyRmw("absx", lsrByte),
      "incomplete LSR absolute,X (5E needs two operand bytes)",
      false,
      "LSR",
      "absx"
    )
  ],
  [
    0x61,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, adc),
      "incomplete ADC (indirect,X) (61 needs an operand byte)",
      false,
      "ADC",
      "indx"
    )
  ],
  [
    0x65,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, adc),
      "incomplete ADC zero page (65 needs an operand byte)",
      false,
      "ADC",
      "zp"
    )
  ],
  [
    0x66,
    opcodeRow(
      2,
      5,
      applyRmw("zp", rorByte),
      "incomplete ROR zero page (66 needs an operand byte)",
      false,
      "ROR",
      "zp"
    )
  ],
  [
    0x69,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, adc),
      "incomplete ADC #oper (69 needs an operand byte)",
      false,
      "ADC",
      "imm"
    )
  ],
  [
    0x6a,
    opcodeRow(1, 2, applyAcc(rorByte), "incomplete ROR A", false, "ROR", "acc")
  ],
  [
    0x6d,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, adc),
      "incomplete ADC absolute (6D needs two operand bytes)",
      false,
      "ADC",
      "abs"
    )
  ],
  [
    0x6e,
    opcodeRow(
      3,
      6,
      applyRmw("abs", rorByte),
      "incomplete ROR absolute (6E needs two operand bytes)",
      false,
      "ROR",
      "abs"
    )
  ],
  [
    0x71,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, adc),
      "incomplete ADC (indirect),Y (71 needs an operand byte)",
      false,
      "ADC",
      "indy"
    )
  ],
  [
    0x75,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, adc),
      "incomplete ADC zero page,X (75 needs an operand byte)",
      false,
      "ADC",
      "zpx"
    )
  ],
  [
    0x76,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", rorByte),
      "incomplete ROR zero page,X (76 needs an operand byte)",
      false,
      "ROR",
      "zpx"
    )
  ],
  [
    0x79,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, adc),
      "incomplete ADC absolute,Y (79 needs two operand bytes)",
      false,
      "ADC",
      "absy"
    )
  ],
  [
    0x7d,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, adc),
      "incomplete ADC absolute,X (7D needs two operand bytes)",
      false,
      "ADC",
      "absx"
    )
  ],
  [
    0x7e,
    opcodeRow(
      3,
      7,
      applyRmw("absx", rorByte),
      "incomplete ROR absolute,X (7E needs two operand bytes)",
      false,
      "ROR",
      "absx"
    )
  ],
  [
    0x88,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "y", cpu.y - 1);
      },
      "incomplete DEY",
      false,
      "DEY",
      "imp"
    )
  ],
  [
    0xc0,
    opcodeRow(
      2,
      2,
      applyCompare("y", "imm", false),
      "incomplete CPY #oper (C0 needs an operand byte)",
      false,
      "CPY",
      "imm"
    )
  ],
  [
    0xc1,
    opcodeRow(
      2,
      6,
      applyCompare("a", "indx", false),
      "incomplete CMP (indirect,X) (C1 needs an operand byte)",
      false,
      "CMP",
      "indx"
    )
  ],
  [
    0xc4,
    opcodeRow(
      2,
      3,
      applyCompare("y", "zp", false),
      "incomplete CPY zero page (C4 needs an operand byte)",
      false,
      "CPY",
      "zp"
    )
  ],
  [
    0xc5,
    opcodeRow(
      2,
      3,
      applyCompare("a", "zp", false),
      "incomplete CMP zero page (C5 needs an operand byte)",
      false,
      "CMP",
      "zp"
    )
  ],
  [
    0xc6,
    opcodeRow(
      2,
      5,
      applyRmw("zp", decByte),
      "incomplete DEC zero page (C6 needs an operand byte)",
      false,
      "DEC",
      "zp"
    )
  ],
  [
    0xc8,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "y", cpu.y + 1);
      },
      "incomplete INY",
      false,
      "INY",
      "imp"
    )
  ],
  [
    0xc9,
    opcodeRow(
      2,
      2,
      applyCompare("a", "imm", false),
      "incomplete CMP #oper (C9 needs an operand byte)",
      false,
      "CMP",
      "imm"
    )
  ],
  [
    0xca,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "x", cpu.x - 1);
      },
      "incomplete DEX",
      false,
      "DEX",
      "imp"
    )
  ],
  [
    0xcc,
    opcodeRow(
      3,
      4,
      applyCompare("y", "abs", false),
      "incomplete CPY absolute (CC needs two operand bytes)",
      false,
      "CPY",
      "abs"
    )
  ],
  [
    0xcd,
    opcodeRow(
      3,
      4,
      applyCompare("a", "abs", false),
      "incomplete CMP absolute (CD needs two operand bytes)",
      false,
      "CMP",
      "abs"
    )
  ],
  [
    0xce,
    opcodeRow(
      3,
      6,
      applyRmw("abs", decByte),
      "incomplete DEC absolute (CE needs two operand bytes)",
      false,
      "DEC",
      "abs"
    )
  ],
  [
    0xd1,
    opcodeRow(
      2,
      5,
      applyCompare("a", "indy", true),
      "incomplete CMP (indirect),Y (D1 needs an operand byte)",
      false,
      "CMP",
      "indy"
    )
  ],
  [
    0xd5,
    opcodeRow(
      2,
      4,
      applyCompare("a", "zpx", false),
      "incomplete CMP zero page,X (D5 needs an operand byte)",
      false,
      "CMP",
      "zpx"
    )
  ],
  [
    0xd6,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", decByte),
      "incomplete DEC zero page,X (D6 needs an operand byte)",
      false,
      "DEC",
      "zpx"
    )
  ],
  [
    0xd9,
    opcodeRow(
      3,
      4,
      applyCompare("a", "absy", true),
      "incomplete CMP absolute,Y (D9 needs two operand bytes)",
      false,
      "CMP",
      "absy"
    )
  ],
  [
    0xdd,
    opcodeRow(
      3,
      4,
      applyCompare("a", "absx", true),
      "incomplete CMP absolute,X (DD needs two operand bytes)",
      false,
      "CMP",
      "absx"
    )
  ],
  [
    0xde,
    opcodeRow(
      3,
      7,
      applyRmw("absx", decByte),
      "incomplete DEC absolute,X (DE needs two operand bytes)",
      false,
      "DEC",
      "absx"
    )
  ],
  [
    0xe0,
    opcodeRow(
      2,
      2,
      applyCompare("x", "imm", false),
      "incomplete CPX #oper (E0 needs an operand byte)",
      false,
      "CPX",
      "imm"
    )
  ],
  [
    0xe1,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, sbc),
      "incomplete SBC (indirect,X) (E1 needs an operand byte)",
      false,
      "SBC",
      "indx"
    )
  ],
  [
    0xe4,
    opcodeRow(
      2,
      3,
      applyCompare("x", "zp", false),
      "incomplete CPX zero page (E4 needs an operand byte)",
      false,
      "CPX",
      "zp"
    )
  ],
  [
    0xe5,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, sbc),
      "incomplete SBC zero page (E5 needs an operand byte)",
      false,
      "SBC",
      "zp"
    )
  ],
  [
    0xe6,
    opcodeRow(
      2,
      5,
      applyRmw("zp", incByte),
      "incomplete INC zero page (E6 needs an operand byte)",
      false,
      "INC",
      "zp"
    )
  ],
  [
    0xe8,
    opcodeRow(
      1,
      2,
      function (cpu) {
        loadRegister(cpu, "x", cpu.x + 1);
      },
      "incomplete INX",
      false,
      "INX",
      "imp"
    )
  ],
  [
    0xe9,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, sbc),
      "incomplete SBC #oper (E9 needs an operand byte)",
      false,
      "SBC",
      "imm"
    )
  ],
  [
    0xec,
    opcodeRow(
      3,
      4,
      applyCompare("x", "abs", false),
      "incomplete CPX absolute (EC needs two operand bytes)",
      false,
      "CPX",
      "abs"
    )
  ],
  [
    0xed,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, sbc),
      "incomplete SBC absolute (ED needs two operand bytes)",
      false,
      "SBC",
      "abs"
    )
  ],
  [
    0xee,
    opcodeRow(
      3,
      6,
      applyRmw("abs", incByte),
      "incomplete INC absolute (EE needs two operand bytes)",
      false,
      "INC",
      "abs"
    )
  ],
  [
    0xf1,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, sbc),
      "incomplete SBC (indirect),Y (F1 needs an operand byte)",
      false,
      "SBC",
      "indy"
    )
  ],
  [
    0xf5,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, sbc),
      "incomplete SBC zero page,X (F5 needs an operand byte)",
      false,
      "SBC",
      "zpx"
    )
  ],
  [
    0xf6,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", incByte),
      "incomplete INC zero page,X (F6 needs an operand byte)",
      false,
      "INC",
      "zpx"
    )
  ],
  [
    0xf9,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, sbc),
      "incomplete SBC absolute,Y (F9 needs two operand bytes)",
      false,
      "SBC",
      "absy"
    )
  ],
  [
    0xfd,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, sbc),
      "incomplete SBC absolute,X (FD needs two operand bytes)",
      false,
      "SBC",
      "absx"
    )
  ],
  [
    0xfe,
    opcodeRow(
      3,
      7,
      applyRmw("absx", incByte),
      "incomplete INC absolute,X (FE needs two operand bytes)",
      false,
      "INC",
      "absx"
    )
  ]
]);

export {opcodes};
