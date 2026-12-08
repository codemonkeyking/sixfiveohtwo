# Missing 6502 opcodes

This catalog is the official **MOS NMOS 6502** documented (legal) opcode set that `cpu.js` does not execute. It is not a 65C02 list and it does not include undocumented or illegal encodings.

When an opcode is added to `cpu.js`, move it from **Missing** to **Implemented**. `test/missing-opcodes.test.js` fails if the two sections drift from the simulator.

## Implemented

| Opcode | Mnemonic | Mode |
| --- | --- | --- |
| `$00` | BRK | implied |
| `$10` | BPL | rel |
| `$18` | CLC | implied |
| `$30` | BMI | rel |
| `$38` | SEC | implied |
| `$50` | BVC | rel |
| `$60` | RTS | implied |
| `$65` | ADC | zp |
| `$69` | ADC | `#` |
| `$6D` | ADC | abs |
| `$70` | BVS | rel |
| `$81` | STA | `(ind,X)` |
| `$84` | STY | zp |
| `$85` | STA | zp |
| `$86` | STX | zp |
| `$8C` | STY | abs |
| `$8D` | STA | abs |
| `$8E` | STX | abs |
| `$90` | BCC | rel |
| `$91` | STA | `(ind),Y` |
| `$94` | STY | zp,X |
| `$95` | STA | zp,X |
| `$96` | STX | zp,Y |
| `$99` | STA | abs,Y |
| `$9D` | STA | abs,X |
| `$A0` | LDY | `#` |
| `$A1` | LDA | `(ind,X)` |
| `$A2` | LDX | `#` |
| `$A4` | LDY | zp |
| `$A5` | LDA | zp |
| `$A6` | LDX | zp |
| `$A9` | LDA | `#` |
| `$AC` | LDY | abs |
| `$AD` | LDA | abs |
| `$AE` | LDX | abs |
| `$B0` | BCS | rel |
| `$B1` | LDA | `(ind),Y` |
| `$B4` | LDY | zp,X |
| `$B5` | LDA | zp,X |
| `$B6` | LDX | zp,Y |
| `$B8` | CLV | implied |
| `$B9` | LDA | abs,Y |
| `$BC` | LDY | abs,X |
| `$BD` | LDA | abs,X |
| `$BE` | LDX | abs,Y |
| `$C5` | CMP | zp |
| `$C9` | CMP | `#` |
| `$D0` | BNE | rel |
| `$E5` | SBC | zp |
| `$E9` | SBC | `#` |
| `$EA` | NOP | implied |
| `$ED` | SBC | abs |
| `$F0` | BEQ | rel |

## Missing

### ADC

Remaining addressing modes only.

| Opcode | Mode |
| --- | --- |
| `$61` | `(ind,X)` |
| `$71` | `(ind),Y` |
| `$75` | zp,X |
| `$79` | abs,Y |
| `$7D` | abs,X |

### AND

| Opcode | Mode |
| --- | --- |
| `$21` | `(ind,X)` |
| `$25` | zp |
| `$29` | `#` |
| `$2D` | abs |
| `$31` | `(ind),Y` |
| `$35` | zp,X |
| `$39` | abs,Y |
| `$3D` | abs,X |

### ASL

| Opcode | Mode |
| --- | --- |
| `$06` | zp |
| `$0A` | A |
| `$0E` | abs |
| `$16` | zp,X |
| `$1E` | abs,X |

### BIT

| Opcode | Mode |
| --- | --- |
| `$24` | zp |
| `$2C` | abs |

### CLD

| Opcode | Mode |
| --- | --- |
| `$D8` | implied |

### CLI

| Opcode | Mode |
| --- | --- |
| `$58` | implied |

### CMP

Remaining addressing modes only.

| Opcode | Mode |
| --- | --- |
| `$C1` | `(ind,X)` |
| `$CD` | abs |
| `$D1` | `(ind),Y` |
| `$D5` | zp,X |
| `$D9` | abs,Y |
| `$DD` | abs,X |

### CPX

| Opcode | Mode |
| --- | --- |
| `$E0` | `#` |
| `$E4` | zp |
| `$EC` | abs |

### CPY

| Opcode | Mode |
| --- | --- |
| `$C0` | `#` |
| `$C4` | zp |
| `$CC` | abs |

### DEC

| Opcode | Mode |
| --- | --- |
| `$C6` | zp |
| `$CE` | abs |
| `$D6` | zp,X |
| `$DE` | abs,X |

### DEX

| Opcode | Mode |
| --- | --- |
| `$CA` | implied |

### DEY

| Opcode | Mode |
| --- | --- |
| `$88` | implied |

### EOR

| Opcode | Mode |
| --- | --- |
| `$41` | `(ind,X)` |
| `$45` | zp |
| `$49` | `#` |
| `$4D` | abs |
| `$51` | `(ind),Y` |
| `$55` | zp,X |
| `$59` | abs,Y |
| `$5D` | abs,X |

### INC

| Opcode | Mode |
| --- | --- |
| `$E6` | zp |
| `$EE` | abs |
| `$F6` | zp,X |
| `$FE` | abs,X |

### INX

| Opcode | Mode |
| --- | --- |
| `$E8` | implied |

### INY

| Opcode | Mode |
| --- | --- |
| `$C8` | implied |

### JMP

| Opcode | Mode |
| --- | --- |
| `$4C` | abs |
| `$6C` | ind |

### JSR

| Opcode | Mode |
| --- | --- |
| `$20` | abs |

### LSR

| Opcode | Mode |
| --- | --- |
| `$46` | zp |
| `$4A` | A |
| `$4E` | abs |
| `$56` | zp,X |
| `$5E` | abs,X |

### ORA

| Opcode | Mode |
| --- | --- |
| `$01` | `(ind,X)` |
| `$05` | zp |
| `$09` | `#` |
| `$0D` | abs |
| `$11` | `(ind),Y` |
| `$15` | zp,X |
| `$19` | abs,Y |
| `$1D` | abs,X |

### PHA

| Opcode | Mode |
| --- | --- |
| `$48` | implied |

### PHP

| Opcode | Mode |
| --- | --- |
| `$08` | implied |

### PLA

| Opcode | Mode |
| --- | --- |
| `$68` | implied |

### PLP

| Opcode | Mode |
| --- | --- |
| `$28` | implied |

### ROL

| Opcode | Mode |
| --- | --- |
| `$26` | zp |
| `$2A` | A |
| `$2E` | abs |
| `$36` | zp,X |
| `$3E` | abs,X |

### ROR

| Opcode | Mode |
| --- | --- |
| `$66` | zp |
| `$6A` | A |
| `$6E` | abs |
| `$76` | zp,X |
| `$7E` | abs,X |

### RTI

| Opcode | Mode |
| --- | --- |
| `$40` | implied |

### SBC

Remaining addressing modes only.

| Opcode | Mode |
| --- | --- |
| `$E1` | `(ind,X)` |
| `$F1` | `(ind),Y` |
| `$F5` | zp,X |
| `$F9` | abs,Y |
| `$FD` | abs,X |

### SED

| Opcode | Mode |
| --- | --- |
| `$F8` | implied |

### SEI

| Opcode | Mode |
| --- | --- |
| `$78` | implied |

### TAX

| Opcode | Mode |
| --- | --- |
| `$AA` | implied |

### TAY

| Opcode | Mode |
| --- | --- |
| `$A8` | implied |

### TSX

| Opcode | Mode |
| --- | --- |
| `$BA` | implied |

### TXA

| Opcode | Mode |
| --- | --- |
| `$8A` | implied |

### TXS

| Opcode | Mode |
| --- | --- |
| `$9A` | implied |

### TYA

| Opcode | Mode |
| --- | --- |
| `$98` | implied |
