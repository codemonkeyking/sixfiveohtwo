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
      "incomplete ORA (indirect,X) (01 needs an operand byte)"
    )
  ],
  [
    0x05,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, oraOp),
      "incomplete ORA zero page (05 needs an operand byte)"
    )
  ],
  [
    0x06,
    opcodeRow(
      2,
      5,
      applyRmw("zp", aslByte),
      "incomplete ASL zero page (06 needs an operand byte)"
    )
  ],
  [
    0x09,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, oraOp),
      "incomplete ORA #oper (09 needs an operand byte)"
    )
  ],
  [
    0x0a,
    opcodeRow(1, 2, applyAcc(aslByte), "incomplete ASL A")
  ],
  [
    0x0d,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, oraOp),
      "incomplete ORA absolute (0D needs two operand bytes)"
    )
  ],
  [
    0x0e,
    opcodeRow(
      3,
      6,
      applyRmw("abs", aslByte),
      "incomplete ASL absolute (0E needs two operand bytes)"
    )
  ],
  [
    0x11,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, oraOp),
      "incomplete ORA (indirect),Y (11 needs an operand byte)"
    )
  ],
  [
    0x15,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, oraOp),
      "incomplete ORA zero page,X (15 needs an operand byte)"
    )
  ],
  [
    0x16,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", aslByte),
      "incomplete ASL zero page,X (16 needs an operand byte)"
    )
  ],
  [
    0x19,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, oraOp),
      "incomplete ORA absolute,Y (19 needs two operand bytes)"
    )
  ],
  [
    0x1d,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, oraOp),
      "incomplete ORA absolute,X (1D needs two operand bytes)"
    )
  ],
  [
    0x1e,
    opcodeRow(
      3,
      7,
      applyRmw("absx", aslByte),
      "incomplete ASL absolute,X (1E needs two operand bytes)"
    )
  ],
  [
    0x21,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, andOp),
      "incomplete AND (indirect,X) (21 needs an operand byte)"
    )
  ],
  [
    0x24,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, bitTest),
      "incomplete BIT zero page (24 needs an operand byte)"
    )
  ],
  [
    0x25,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, andOp),
      "incomplete AND zero page (25 needs an operand byte)"
    )
  ],
  [
    0x26,
    opcodeRow(
      2,
      5,
      applyRmw("zp", rolByte),
      "incomplete ROL zero page (26 needs an operand byte)"
    )
  ],
  [
    0x29,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, andOp),
      "incomplete AND #oper (29 needs an operand byte)"
    )
  ],
  [
    0x2a,
    opcodeRow(1, 2, applyAcc(rolByte), "incomplete ROL A")
  ],
  [
    0x2c,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, bitTest),
      "incomplete BIT absolute (2C needs two operand bytes)"
    )
  ],
  [
    0x2d,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, andOp),
      "incomplete AND absolute (2D needs two operand bytes)"
    )
  ],
  [
    0x2e,
    opcodeRow(
      3,
      6,
      applyRmw("abs", rolByte),
      "incomplete ROL absolute (2E needs two operand bytes)"
    )
  ],
  [
    0x31,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, andOp),
      "incomplete AND (indirect),Y (31 needs an operand byte)"
    )
  ],
  [
    0x35,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, andOp),
      "incomplete AND zero page,X (35 needs an operand byte)"
    )
  ],
  [
    0x36,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", rolByte),
      "incomplete ROL zero page,X (36 needs an operand byte)"
    )
  ],
  [
    0x39,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, andOp),
      "incomplete AND absolute,Y (39 needs two operand bytes)"
    )
  ],
  [
    0x3d,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, andOp),
      "incomplete AND absolute,X (3D needs two operand bytes)"
    )
  ],
  [
    0x3e,
    opcodeRow(
      3,
      7,
      applyRmw("absx", rolByte),
      "incomplete ROL absolute,X (3E needs two operand bytes)"
    )
  ],
  [
    0x41,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, eorOp),
      "incomplete EOR (indirect,X) (41 needs an operand byte)"
    )
  ],
  [
    0x45,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, eorOp),
      "incomplete EOR zero page (45 needs an operand byte)"
    )
  ],
  [
    0x46,
    opcodeRow(
      2,
      5,
      applyRmw("zp", lsrByte),
      "incomplete LSR zero page (46 needs an operand byte)"
    )
  ],
  [
    0x49,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, eorOp),
      "incomplete EOR #oper (49 needs an operand byte)"
    )
  ],
  [
    0x4a,
    opcodeRow(1, 2, applyAcc(lsrByte), "incomplete LSR A")
  ],
  [
    0x4d,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, eorOp),
      "incomplete EOR absolute (4D needs two operand bytes)"
    )
  ],
  [
    0x4e,
    opcodeRow(
      3,
      6,
      applyRmw("abs", lsrByte),
      "incomplete LSR absolute (4E needs two operand bytes)"
    )
  ],
  [
    0x51,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, eorOp),
      "incomplete EOR (indirect),Y (51 needs an operand byte)"
    )
  ],
  [
    0x55,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, eorOp),
      "incomplete EOR zero page,X (55 needs an operand byte)"
    )
  ],
  [
    0x56,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", lsrByte),
      "incomplete LSR zero page,X (56 needs an operand byte)"
    )
  ],
  [
    0x59,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, eorOp),
      "incomplete EOR absolute,Y (59 needs two operand bytes)"
    )
  ],
  [
    0x5d,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, eorOp),
      "incomplete EOR absolute,X (5D needs two operand bytes)"
    )
  ],
  [
    0x5e,
    opcodeRow(
      3,
      7,
      applyRmw("absx", lsrByte),
      "incomplete LSR absolute,X (5E needs two operand bytes)"
    )
  ],
  [
    0x61,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, adc),
      "incomplete ADC (indirect,X) (61 needs an operand byte)"
    )
  ],
  [
    0x65,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, adc),
      "incomplete ADC zero page (65 needs an operand byte)"
    )
  ],
  [
    0x66,
    opcodeRow(
      2,
      5,
      applyRmw("zp", rorByte),
      "incomplete ROR zero page (66 needs an operand byte)"
    )
  ],
  [
    0x69,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, adc),
      "incomplete ADC #oper (69 needs an operand byte)"
    )
  ],
  [
    0x6a,
    opcodeRow(1, 2, applyAcc(rorByte), "incomplete ROR A")
  ],
  [
    0x6d,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, adc),
      "incomplete ADC absolute (6D needs two operand bytes)"
    )
  ],
  [
    0x6e,
    opcodeRow(
      3,
      6,
      applyRmw("abs", rorByte),
      "incomplete ROR absolute (6E needs two operand bytes)"
    )
  ],
  [
    0x71,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, adc),
      "incomplete ADC (indirect),Y (71 needs an operand byte)"
    )
  ],
  [
    0x75,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, adc),
      "incomplete ADC zero page,X (75 needs an operand byte)"
    )
  ],
  [
    0x76,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", rorByte),
      "incomplete ROR zero page,X (76 needs an operand byte)"
    )
  ],
  [
    0x79,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, adc),
      "incomplete ADC absolute,Y (79 needs two operand bytes)"
    )
  ],
  [
    0x7d,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, adc),
      "incomplete ADC absolute,X (7D needs two operand bytes)"
    )
  ],
  [
    0x7e,
    opcodeRow(
      3,
      7,
      applyRmw("absx", rorByte),
      "incomplete ROR absolute,X (7E needs two operand bytes)"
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
      "incomplete DEY"
    )
  ],
  [
    0xc0,
    opcodeRow(
      2,
      2,
      applyCompare("y", "imm", false),
      "incomplete CPY #oper (C0 needs an operand byte)"
    )
  ],
  [
    0xc1,
    opcodeRow(
      2,
      6,
      applyCompare("a", "indx", false),
      "incomplete CMP (indirect,X) (C1 needs an operand byte)"
    )
  ],
  [
    0xc4,
    opcodeRow(
      2,
      3,
      applyCompare("y", "zp", false),
      "incomplete CPY zero page (C4 needs an operand byte)"
    )
  ],
  [
    0xc5,
    opcodeRow(
      2,
      3,
      applyCompare("a", "zp", false),
      "incomplete CMP zero page (C5 needs an operand byte)"
    )
  ],
  [
    0xc6,
    opcodeRow(
      2,
      5,
      applyRmw("zp", decByte),
      "incomplete DEC zero page (C6 needs an operand byte)"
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
      "incomplete INY"
    )
  ],
  [
    0xc9,
    opcodeRow(
      2,
      2,
      applyCompare("a", "imm", false),
      "incomplete CMP #oper (C9 needs an operand byte)"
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
      "incomplete DEX"
    )
  ],
  [
    0xcc,
    opcodeRow(
      3,
      4,
      applyCompare("y", "abs", false),
      "incomplete CPY absolute (CC needs two operand bytes)"
    )
  ],
  [
    0xcd,
    opcodeRow(
      3,
      4,
      applyCompare("a", "abs", false),
      "incomplete CMP absolute (CD needs two operand bytes)"
    )
  ],
  [
    0xce,
    opcodeRow(
      3,
      6,
      applyRmw("abs", decByte),
      "incomplete DEC absolute (CE needs two operand bytes)"
    )
  ],
  [
    0xd1,
    opcodeRow(
      2,
      5,
      applyCompare("a", "indy", true),
      "incomplete CMP (indirect),Y (D1 needs an operand byte)"
    )
  ],
  [
    0xd5,
    opcodeRow(
      2,
      4,
      applyCompare("a", "zpx", false),
      "incomplete CMP zero page,X (D5 needs an operand byte)"
    )
  ],
  [
    0xd6,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", decByte),
      "incomplete DEC zero page,X (D6 needs an operand byte)"
    )
  ],
  [
    0xd9,
    opcodeRow(
      3,
      4,
      applyCompare("a", "absy", true),
      "incomplete CMP absolute,Y (D9 needs two operand bytes)"
    )
  ],
  [
    0xdd,
    opcodeRow(
      3,
      4,
      applyCompare("a", "absx", true),
      "incomplete CMP absolute,X (DD needs two operand bytes)"
    )
  ],
  [
    0xde,
    opcodeRow(
      3,
      7,
      applyRmw("absx", decByte),
      "incomplete DEC absolute,X (DE needs two operand bytes)"
    )
  ],
  [
    0xe0,
    opcodeRow(
      2,
      2,
      applyCompare("x", "imm", false),
      "incomplete CPX #oper (E0 needs an operand byte)"
    )
  ],
  [
    0xe1,
    opcodeRow(
      2,
      6,
      applyRead("indx", false, sbc),
      "incomplete SBC (indirect,X) (E1 needs an operand byte)"
    )
  ],
  [
    0xe4,
    opcodeRow(
      2,
      3,
      applyCompare("x", "zp", false),
      "incomplete CPX zero page (E4 needs an operand byte)"
    )
  ],
  [
    0xe5,
    opcodeRow(
      2,
      3,
      applyRead("zp", false, sbc),
      "incomplete SBC zero page (E5 needs an operand byte)"
    )
  ],
  [
    0xe6,
    opcodeRow(
      2,
      5,
      applyRmw("zp", incByte),
      "incomplete INC zero page (E6 needs an operand byte)"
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
      "incomplete INX"
    )
  ],
  [
    0xe9,
    opcodeRow(
      2,
      2,
      applyRead("imm", false, sbc),
      "incomplete SBC #oper (E9 needs an operand byte)"
    )
  ],
  [
    0xec,
    opcodeRow(
      3,
      4,
      applyCompare("x", "abs", false),
      "incomplete CPX absolute (EC needs two operand bytes)"
    )
  ],
  [
    0xed,
    opcodeRow(
      3,
      4,
      applyRead("abs", false, sbc),
      "incomplete SBC absolute (ED needs two operand bytes)"
    )
  ],
  [
    0xee,
    opcodeRow(
      3,
      6,
      applyRmw("abs", incByte),
      "incomplete INC absolute (EE needs two operand bytes)"
    )
  ],
  [
    0xf1,
    opcodeRow(
      2,
      5,
      applyRead("indy", true, sbc),
      "incomplete SBC (indirect),Y (F1 needs an operand byte)"
    )
  ],
  [
    0xf5,
    opcodeRow(
      2,
      4,
      applyRead("zpx", false, sbc),
      "incomplete SBC zero page,X (F5 needs an operand byte)"
    )
  ],
  [
    0xf6,
    opcodeRow(
      2,
      6,
      applyRmw("zpx", incByte),
      "incomplete INC zero page,X (F6 needs an operand byte)"
    )
  ],
  [
    0xf9,
    opcodeRow(
      3,
      4,
      applyRead("absy", true, sbc),
      "incomplete SBC absolute,Y (F9 needs two operand bytes)"
    )
  ],
  [
    0xfd,
    opcodeRow(
      3,
      4,
      applyRead("absx", true, sbc),
      "incomplete SBC absolute,X (FD needs two operand bytes)"
    )
  ],
  [
    0xfe,
    opcodeRow(
      3,
      7,
      applyRmw("absx", incByte),
      "incomplete INC absolute,X (FE needs two operand bytes)"
    )
  ]
]);

export {opcodes};
