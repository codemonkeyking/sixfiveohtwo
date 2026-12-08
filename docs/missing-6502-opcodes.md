# Missing 6502 opcodes

This catalog is the official **MOS NMOS 6502** documented (legal) opcode set that `cpu.js` does not execute. It is not a 65C02 list and it does not include undocumented or illegal encodings.

When an opcode is added to `cpu.js`, move it from **Missing** to **Implemented**. `test/missing-opcodes.test.js` fails if the two sections drift from the simulator.

## Implemented

| Opcode | Mnemonic | Mode |
| --- | --- | --- |
| `$00` | BRK | implied |
| `$01` | ORA | `(ind,X)` |
| `$05` | ORA | zp |
| `$06` | ASL | zp |
| `$09` | ORA | `#` |
| `$0A` | ASL | A |
| `$0D` | ORA | abs |
| `$0E` | ASL | abs |
| `$10` | BPL | rel |
| `$11` | ORA | `(ind),Y` |
| `$15` | ORA | zp,X |
| `$16` | ASL | zp,X |
| `$18` | CLC | implied |
| `$19` | ORA | abs,Y |
| `$1D` | ORA | abs,X |
| `$1E` | ASL | abs,X |
| `$21` | AND | `(ind,X)` |
| `$24` | BIT | zp |
| `$25` | AND | zp |
| `$26` | ROL | zp |
| `$29` | AND | `#` |
| `$2A` | ROL | A |
| `$2C` | BIT | abs |
| `$2D` | AND | abs |
| `$2E` | ROL | abs |
| `$30` | BMI | rel |
| `$31` | AND | `(ind),Y` |
| `$35` | AND | zp,X |
| `$36` | ROL | zp,X |
| `$38` | SEC | implied |
| `$39` | AND | abs,Y |
| `$3D` | AND | abs,X |
| `$3E` | ROL | abs,X |
| `$41` | EOR | `(ind,X)` |
| `$45` | EOR | zp |
| `$46` | LSR | zp |
| `$49` | EOR | `#` |
| `$4A` | LSR | A |
| `$4D` | EOR | abs |
| `$4E` | LSR | abs |
| `$50` | BVC | rel |
| `$51` | EOR | `(ind),Y` |
| `$55` | EOR | zp,X |
| `$56` | LSR | zp,X |
| `$59` | EOR | abs,Y |
| `$5D` | EOR | abs,X |
| `$5E` | LSR | abs,X |
| `$60` | RTS | implied |
| `$61` | ADC | `(ind,X)` |
| `$65` | ADC | zp |
| `$66` | ROR | zp |
| `$69` | ADC | `#` |
| `$6A` | ROR | A |
| `$6D` | ADC | abs |
| `$6E` | ROR | abs |
| `$70` | BVS | rel |
| `$71` | ADC | `(ind),Y` |
| `$75` | ADC | zp,X |
| `$76` | ROR | zp,X |
| `$79` | ADC | abs,Y |
| `$7D` | ADC | abs,X |
| `$7E` | ROR | abs,X |
| `$81` | STA | `(ind,X)` |
| `$84` | STY | zp |
| `$85` | STA | zp |
| `$86` | STX | zp |
| `$88` | DEY | implied |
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
| `$C0` | CPY | `#` |
| `$C1` | CMP | `(ind,X)` |
| `$C4` | CPY | zp |
| `$C5` | CMP | zp |
| `$C6` | DEC | zp |
| `$C8` | INY | implied |
| `$C9` | CMP | `#` |
| `$CA` | DEX | implied |
| `$CC` | CPY | abs |
| `$CD` | CMP | abs |
| `$CE` | DEC | abs |
| `$D0` | BNE | rel |
| `$D1` | CMP | `(ind),Y` |
| `$D5` | CMP | zp,X |
| `$D6` | DEC | zp,X |
| `$D9` | CMP | abs,Y |
| `$DD` | CMP | abs,X |
| `$DE` | DEC | abs,X |
| `$E0` | CPX | `#` |
| `$E1` | SBC | `(ind,X)` |
| `$E4` | CPX | zp |
| `$E5` | SBC | zp |
| `$E6` | INC | zp |
| `$E8` | INX | implied |
| `$E9` | SBC | `#` |
| `$EA` | NOP | implied |
| `$EC` | CPX | abs |
| `$ED` | SBC | abs |
| `$EE` | INC | abs |
| `$F0` | BEQ | rel |
| `$F1` | SBC | `(ind),Y` |
| `$F5` | SBC | zp,X |
| `$F6` | INC | zp,X |
| `$F9` | SBC | abs,Y |
| `$FD` | SBC | abs,X |
| `$FE` | INC | abs,X |

## Missing

### CLD

| Opcode | Mode |
| --- | --- |
| `$D8` | implied |

### CLI

| Opcode | Mode |
| --- | --- |
| `$58` | implied |

### JMP

| Opcode | Mode |
| --- | --- |
| `$4C` | abs |
| `$6C` | ind |

### JSR

| Opcode | Mode |
| --- | --- |
| `$20` | abs |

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

### RTI

| Opcode | Mode |
| --- | --- |
| `$40` | implied |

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
