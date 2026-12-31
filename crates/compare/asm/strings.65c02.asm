; strings - copying, comparing and searching text, as
; examples/mcc/bench/strings.c. Only the zeros differ from the 6502.
text    = $2000
what    = $60
result  = $C4
letter_a = $41
after_z = $5B
* = $0A00
run:
  LDY #$FF
copy:
  INY
  LDA from,Y
  STA text,Y
  BNE copy
  LDA #$7A
  STA text+56
  STZ result
  STZ result+1
  LDA #$6F      ; o, times 100
  LDX #$64
  JSR score
  LDA #$74      ; t, times 10
  LDX #$0A
  JSR score
; one more if the text is above the other
  LDY #$FF
compare:
  INY
  LDA text,Y
  BEQ ended
  CMP from,Y
  BEQ compare
ended:
  CMP from,Y
  BEQ same
  BCC same
  INC result    ; it ends in 0 here
same:
  RTS

; score adds X to the result for each A in the text, or its capital.
score:
  STA what
  STX add+1
  LDY #$00
each:
  LDA text,Y
  BEQ scored
  CMP what
  BEQ add
  CMP #letter_a
  BCC other
  CMP #after_z
  BCS other
  ADC #$20      ; the carry is clear
  CMP what
  BNE other
add:
  LDA #$00      ; the X of score
  CLC
  ADC result
  STA result
  BCC other
  INC result+1
other:
  INY
  BNE each
scored:
  RTS
from:
  .text "The quick brown fox jumps over the lazy dog and runs away"
  .byte $00
end:
