; sieve - the primes below 1024, 0 and 1 not counted, as examples/mcc/bench/sieve.c.
; The flags are on four whole pages, so a page number and Y reach each of them.
flags  = $2000
pages  = $20
end_pg = $24
here   = $60 ; the page of flags[i], its low byte stays 0
there  = $62 ; the page of flags[k], the same
i      = $64
i_high = $65
result = $C4
* = $0A00
run:
  LDX #$00
  STX here
  STX there
  STX result
  STX result+1
  STX i_high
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
  TAY
  LDA i_high
  ROL A
  ADC #pages    ; the carry is clear
  CMP #end_pg
  BCS skip
  STA there+1
  LDA i_high
  BNE far
near:           ; i is a byte, and the carry is clear
  LDA #$00
  STA (there),Y
  TYA
  ADC i
  TAY
  BCC near
  INC there+1
  LDA there+1
  CMP #end_pg
  BCC near
  BEQ skip
far:
  LDA #$00
  STA (there),Y
  TYA
  CLC
  ADC i
  TAY
  LDA there+1
  ADC i_high
  STA there+1
  CMP #end_pg
  BCC far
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
