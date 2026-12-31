; matrix - the product of two matrices of 8 by 8 words, as
; examples/mcc/bench/matrix.c. A row has 16 bytes, so an index reaches all.
a_low   = $2000
a_high  = $2001
b_low   = $2080
b_high  = $2081
c_low   = $2100
c_high  = $2101
row     = $60 ; a number, and later 16 times that
column  = $61 ; a number, and later twice that
left    = $62
right   = $64
sum     = $66
count   = $68
result  = $C4
* = $0A00
run:
  LDX #$00
  STX row
fill_row:
  LDA #$00
  STA column
fill:
  CLC
  LDA row
  ADC column
  STA a_low,X
  LDA #$00
  STA a_high,X
  SEC
  LDA row
  SBC column
  STA b_low,X
  LDA #$00
  SBC #$00
  STA b_high,X
  INX
  INX
  INC column
  LDA column
  CMP #$08
  BNE fill
  INC row
  LDA row
  CMP #$08
  BNE fill_row

  LDA #$00
  STA row
each_row:
  LDA #$00
  STA column
each:
  LDA #$00
  STA sum
  STA sum+1
  LDA #$08
  STA count
  LDX row
  LDY column
term:
  LDA a_low,X
  STA left
  LDA a_high,X
  STA left+1
  LDA b_low,Y
  STA right
  LDA b_high,Y
  STA right+1
; add left times right to the sum, a bit of left at a time until none is set
  JMP times
shift:
  ASL right
  ROL right+1
times:
  LSR left+1
  ROR left
  BCC no_add
  CLC
  LDA sum
  ADC right
  STA sum
  LDA sum+1
  ADC right+1
  STA sum+1
no_add:
  LDA left
  ORA left+1
  BNE shift
  INX
  INX
  TYA
  CLC
  ADC #$10
  TAY
  DEC count
  BNE term
  LDA row
  CLC
  ADC column
  TAX
  LDA sum
  STA c_low,X
  LDA sum+1
  STA c_high,X
  INC column
  INC column
  LDA column
  CMP #$10
  BNE each
  LDA row
  CLC
  ADC #$10
  STA row
  CMP #$80
  BNE each_row
; c[3][5] + c[7][0]
  CLC
  LDA c_low+58
  ADC c_low+112
  STA result
  LDA c_high+58
  ADC c_high+112
  STA result+1
  RTS
end:
