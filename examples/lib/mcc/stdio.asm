; stdio.asm - putchar, puts and printf for mini-C (ADR 0086).
;
; Included by the program mcc writes when the source includes <stdio.h>. A
; is the bytes of arguments on entry (see crt.asm); the last argument is at
; MCSP. Output goes through COUT, so > redirection works.

; int putchar(int c)
F_putchar:
  LDY #$00
  LDA (MCSP),Y
  STA MCAC
  LDY #$00
  STY MCACH
  JMP MCPUTC

; int puts(char* s): the string, then a new line.
F_puts:
  LDY #$00
  LDA (MCSP),Y
  STA MCT1
  INY
  LDA (MCSP),Y
  STA MCT1+1
  JSR MCPSTR
  LDA #$0D
  JSR MCOUT
  LDA #$00
  STA MCAC
  STA MCACH
  RTS

; MCPSTR prints the NUL-terminated string at MCT1.
MCPSTR:
  LDY #$00
  LDA (MCT1),Y
  BEQ MCPSTD
  JSR MCPUTC
  INC MCT1
  BNE MCPSTR
  INC MCT1+1
  JMP MCPSTR
MCPSTD:
  RTS

; MCNXT loads the next printf argument, MCT6 bytes (2 or 4), into MCAC and
; MCHI, or 0 when none is left. MCT2 is the offset of the last item taken.
MCNXT:
  LDA MCT2
  CMP MCT6
  BCS MCNXT1
  LDA #$00
  STA MCAC
  STA MCACH
  STA MCHI
  STA MCHI+1
  RTS
MCNXT1:
  SEC
  SBC MCT6
  STA MCT2
  TAY
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  LDA #$00
  STA MCHI
  STA MCHI+1
  LDA MCT6
  CMP #$04
  BNE MCNXT2
  INY
  LDA (MCSP),Y
  STA MCHI
  INY
  LDA (MCSP),Y
  STA MCHI+1
MCNXT2:
  RTS

; MCPDEC prints MCAC as a signed decimal number.
MCPDEC:
  LDA MCACH
  BPL MCPDE1
  LDA #$2D
  JSR MCOUT
  JSR MCNEG
MCPDE1:
  LDA #$00
  STA MCT3
  STA MCT4
MCPDE2:
  LDX MCT3
  LDA #$00
  STA MCT5
MCPDE3:
  SEC
  LDA MCAC
  SBC MCPOW,X
  TAY
  LDA MCACH
  SBC MCPOW+1,X
  BCC MCPDE4
  STA MCACH
  STY MCAC
  INC MCT5
  JMP MCPDE3
MCPDE4:
  LDA MCT5
  BNE MCPDE5
  LDA MCT4
  BNE MCPDE5
  LDA MCT3
  CMP #$08
  BNE MCPDE6
MCPDE5:
  LDA #$01
  STA MCT4
  LDA MCT5
  CLC
  ADC #$30
  JSR MCOUT
MCPDE6:
  INC MCT3
  INC MCT3
  LDA MCT3
  CMP #$0A
  BNE MCPDE2
  RTS
MCPOW:
  .byte $10, $27, $E8, $03, $64, $00, $0A, $00, $01, $00

; MCPLD prints MCAC:MCHI as a signed decimal number, MCPLU as an unsigned one.
MCPLD:
  LDA MCHI+1
  BPL MCPLU
  LDA #$2D
  JSR MCOUT
  JSR MCLNEG
MCPLU:
  LDA MCAC
  STA MCLA
  LDA MCACH
  STA MCLA+1
  LDA MCHI
  STA MCLA+2
  LDA MCHI+1
  STA MCLA+3
  LDA #$00
  STA MCT5
MCPLU1:
  LDA #$0A
  STA MCAC
  LDA #$00
  STA MCACH
  STA MCHI
  STA MCHI+1
  JSR MCLUDV
  LDA MCLC
  CLC
  ADC #$30
  PHA
  INC MCT5
  LDA MCLA
  ORA MCLA+1
  ORA MCLA+2
  ORA MCLA+3
  BNE MCPLU1
MCPLU2:
  PLA
  JSR MCOUT
  DEC MCT5
  BNE MCPLU2
  RTS

; MCPHEX prints MCAC:MCHI in lower-case hexadecimal, without leading zeros.
MCPHEX:
  LDA #$00
  STA MCT5
  LDA #$08
  STA MCT4
MCPHX1:
  LDY #$04
  LDA #$00
MCPHX2:
  ASL MCAC
  ROL MCACH
  ROL MCHI
  ROL MCHI+1
  ROL A
  DEY
  BNE MCPHX2
  CMP #$00
  BNE MCPHX3
  LDY MCT5
  BNE MCPHX3
  LDY MCT4
  CPY #$01
  BNE MCPHX5
MCPHX3:
  LDY #$01
  STY MCT5
  CMP #$0A
  BCC MCPHX4
  ADC #$26
MCPHX4:
  CLC
  ADC #$30
  JSR MCOUT
MCPHX5:
  DEC MCT4
  BNE MCPHX1
  RTS

; int printf(char* fmt, ...): %d %u %x %s %c %%, and %ld %lu %lx. A is the
; bytes of arguments: fmt is the first, so it sits at offset A - 2 from MCSP.
F_printf:
  SEC
  SBC #$02
  STA MCT2
  TAY
  LDA (MCSP),Y
  STA MCT0
  INY
  LDA (MCSP),Y
  STA MCT0+1
MCPF1:
  LDY #$00
  LDA (MCT0),Y
  BEQ MCPFEND
  JSR MCPFADV
  CMP #$25
  BEQ MCPFCV
  JSR MCPUTC
  JMP MCPF1
MCPFEND:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCPFADV:
  INC MCT0
  BNE MCPFAD1
  INC MCT0+1
MCPFAD1:
  RTS
MCPFCV:
  LDY #$00
  LDA (MCT0),Y
  BEQ MCPFEND
  JSR MCPFADV
  LDX #$02
  CMP #$6C
  BNE MCPFCV1
  LDX #$04
  LDY #$00
  LDA (MCT0),Y
  BEQ MCPFEND
  JSR MCPFADV
MCPFCV1:
  STX MCT6
  CMP #$64
  BEQ MCPFD
  CMP #$75
  BEQ MCPFU
  CMP #$78
  BEQ MCPFX
  CMP #$73
  BEQ MCPFS
  CMP #$63
  BEQ MCPFC
  CMP #$25
  BEQ MCPFPC
  PHA
  LDA #$25
  JSR MCPUTC
  PLA
MCPFPC:
  JSR MCPUTC
  JMP MCPF1
MCPFD:
  JSR MCNXT
  LDA MCT6
  CMP #$04
  BEQ MCPFD4
  JSR MCPDEC
  JMP MCPF1
MCPFD4:
  JSR MCPLD
  JMP MCPF1
MCPFU:
  JSR MCNXT
  LDA MCT6
  CMP #$04
  BEQ MCPFU4
  JSR MCPDE1
  JMP MCPF1
MCPFU4:
  JSR MCPLU
  JMP MCPF1
MCPFX:
  JSR MCNXT
  JSR MCPHEX
  JMP MCPF1
MCPFS:
  JSR MCNXT
  LDA MCAC
  STA MCT1
  LDA MCACH
  STA MCT1+1
  JSR MCPSTR
  JMP MCPF1
MCPFC:
  JSR MCNXT
  LDA MCAC
  JSR MCPUTC
  JMP MCPF1
