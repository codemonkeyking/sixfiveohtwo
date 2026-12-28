; num8_test.asm - print8 of ../lib/bin/num8.asm, which ls and wc use.
;
; num8.asm prints through TCOUT, which tool.asm has. Here that is a routine that
; keeps what comes.

.include "../lib/test/test.asm"
.include "../lib/bin/num8.asm"

tests:
  test "prints a zero"
  LDA #0
  LDX #0
  LDY #0
  JSR print
  want_s caught, "       0"

  test "has zeros inside a number"
  LDA #<10070
  LDX #>10070
  LDY #0
  JSR print
  want_s caught, "   10070"

  test "fills eight columns"
  LDA #$FF
  LDX #$FF
  LDY #$FF
  JSR print
  want_s caught, "16777215"
  want_x 8

  test "takes a byte from each place"
  LDA #$01
  LDX #$02
  LDY #$03
  JSR print
  want_s caught, "  197121"
  RTS

; Print A, X and Y, the lowest first, into caught.
print:
  STA NUMB
  STX NUMB+1
  STY NUMB+2
  LDA #0
  STA length
  JMP print8

TCOUT:
  STY saved
  LDY length
  STA caught,Y
  INY
  LDA #0
  STA caught,Y
  STY length
  LDY saved
  RTS

length:
  .byte 0
saved:
  .byte 0
caught:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
