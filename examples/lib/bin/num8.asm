; num8.asm - print a number in eight columns, for ls and wc (ADR 0153).
;
; Include it after tool.asm. Like that one it has code.

NUMB     = $42 ; 24-bit number ($42-$44)
DIGF     = $45 ; a digit was printed
DIGC     = $46
NUMR     = $47
NUMT     = $48
NUMX     = $49

; print8: print the 24-bit number NUMB as eight right-aligned decimal columns.
; Clobbers A, X, NUMB and $45-$49.
print8:
  LDX #0
  STX DIGF
n_dig:
  LDA #0
  STA DIGC
n_sub:
  SEC
  LDA NUMB
  SBC p10lo,X
  STA NUMR
  LDA NUMB+1
  SBC p10md,X
  STA NUMT
  LDA NUMB+2
  SBC p10hi,X
  BCC n_put
  STA NUMB+2
  LDA NUMT
  STA NUMB+1
  LDA NUMR
  STA NUMB
  INC DIGC
  JMP n_sub
n_put:
  LDA DIGC
  ORA DIGF
  BNE n_digit
  CPX #7
  BEQ n_digit
  LDA #$20
  BNE n_out
n_digit:
  LDA #1
  STA DIGF
  LDA DIGC
  ORA #$30
n_out:
  STX NUMX
  JSR TCOUT
  LDX NUMX
  INX
  CPX #8
  BNE n_dig
  RTS
; Powers of ten 10^7 .. 10^0, 24-bit.
p10lo:
  .byte $80, $40, $A0, $10, $E8, $64, $0A, $01
p10md:
  .byte $96, $42, $86, $27, $03, $00, $00, $00
p10hi:
  .byte $98, $0F, $01, $00, $00, $00, $00, $00
