; stdio.asm - putchar, puts and printf for mini-C (ADR 0086).
;
; Included by the program mcc writes when the source includes <stdio.h>. A
; is the argument count on entry (see crt.asm); argument i of n is at
; MCSP + 2 * (n - 1 - i). Output goes through COUT, so > redirection works.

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

; MCNXT loads the next printf argument into MCAC, or 0 when none is left.
MCNXT:
  LDA MCT2
  BNE MCNXT1
  STA MCAC
  STA MCACH
  RTS
MCNXT1:
  SEC
  SBC #$02
  STA MCT2
  TAY
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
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

; int printf(char* fmt, ...): %d %s %c %%.
F_printf:
  ASL A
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
  CMP #$64
  BEQ MCPFD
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
  JSR MCPDEC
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
