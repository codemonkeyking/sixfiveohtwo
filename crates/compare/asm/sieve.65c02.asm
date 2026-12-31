; sieve - the primes below 1024, 0 and 1 not counted, as examples/mcc/bench/sieve.c.
; The flags are on four whole pages. STZ needs no 0 in A, so k stays there: the
; inner loop is STZ, ADC, TAX, BCC. Its STZ gets the page written into it.
flags  = $2000
pages  = $20
end_pg = $24
here   = $60 ; the page of flags[i], its low byte stays 0
i      = $64
i_high = $65
result = $C4
* = $0A00
run:
  LDX #$00
  STZ here
  STZ result
  STZ result+1
  STZ i_high
  LDA #$01
fill:
  STA flags,X
  STA flags+$100,X
  STA flags+$200,X
  STA flags+$300,X
  INX
  BNE fill
  LDA #pages
  STA here+1
  LDX #$02
  STX i
next:
  LDY i
  LDA (here),Y
  BEQ skip
  INC result
; k = i + i
  TYA
  ASL A
  TAX
  LDA i_high
  ROL A
  ADC #pages    ; the carry is clear
  CMP #end_pg
  BCS skip
  LDY i_high
  BNE far
  STA clear+2
  TXA
clear:
  STZ flags,X   ; its page is that of k
  ADC i         ; the carry is clear
  TAX
  BCC clear
  LDA clear+2
  INC A
  STA clear+2
  CMP #end_pg
  TXA
  BCC clear
  BRA skip
far:            ; i is 256 or more, so there are one or two of them
  STA wipe+2
  TXA
wipe:
  STZ flags,X
  ADC i
  TAX
  LDA wipe+2
  ADC i_high
  STA wipe+2
  CMP #end_pg
  TXA
  BCC wipe
skip:
  INC i
  BNE next
  INC i_high
  INC here+1
  LDA here+1
  CMP #end_pg
  BNE next
  RTS
end:
