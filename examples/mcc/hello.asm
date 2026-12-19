; mcc/hello.asm, written by mcc (ADR 0086).
.include "/lib/mcc/crt.asm"

F_add:
  LDA #$00
  JSR MCENTER
  LDY #$04
  LDA (MCFP),Y
  STA MCAC
  INY
  LDA (MCFP),Y
  STA MCACH
  JSR MCPUSH
  LDY #$02
  LDA (MCFP),Y
  STA MCAC
  INY
  LDA (MCFP),Y
  STA MCACH
  JSR MCADD
  JMP E_add
E_add:
  LDA #$00
  JMP MCLEAVE

F_main:
  LDA #$02
  JSR MCENTER
  LDA #$28
  STA MCAC
  LDA #$00
  STA MCACH
  JSR MCPUSH
  LDA #$02
  STA MCAC
  LDA #$00
  STA MCACH
  JSR MCPUSH
  LDA #$02
  JSR F_add
  LDA #$04
  JSR MCDROP
  LDY #$00
  LDA MCAC
  STA (MCFP),Y
  INY
  LDA MCACH
  STA (MCFP),Y
  LDA #<S_0
  STA MCAC
  LDA #>S_0
  STA MCACH
  JSR MCPUSH
  LDA #$01
  JSR F_puts
  LDA #$02
  JSR MCDROP
  LDA #<S_1
  STA MCAC
  LDA #>S_1
  STA MCACH
  JSR MCPUSH
  LDA #<S_2
  STA MCAC
  LDA #>S_2
  STA MCACH
  JSR MCPUSH
  LDY #$00
  LDA (MCFP),Y
  STA MCAC
  INY
  LDA (MCFP),Y
  STA MCACH
  JSR MCPUSH
  LDA #$32
  STA MCAC
  LDA #$00
  STA MCACH
  JSR MCSUB
  JSR MCPUSH
  LDA #$78
  STA MCAC
  LDA #$00
  STA MCACH
  JSR MCPUSH
  LDA #$04
  JSR F_printf
  LDA #$08
  JSR MCDROP
  LDA #$00
  STA MCAC
  LDA #$00
  STA MCACH
  JMP E_main
E_main:
  LDA #$02
  JMP MCLEAVE

.include "/lib/mcc/stdio.asm"
S_0:
  .byte $48
  .byte $65
  .byte $6C
  .byte $6C
  .byte $6F
  .byte $2C
  .byte $20
  .byte $57
  .byte $6F
  .byte $72
  .byte $6C
  .byte $64
  .byte $21
  .byte $00
S_1:
  .byte $25
  .byte $73
  .byte $20
  .byte $25
  .byte $64
  .byte $20
  .byte $25
  .byte $63
  .byte $25
  .byte $25
  .byte $0A
  .byte $00
S_2:
  .byte $61
  .byte $6E
  .byte $73
  .byte $77
  .byte $65
  .byte $72
  .byte $3A
  .byte $00
