; crc - a CRC of 16 bits over 64 bytes, as examples/mcc/bench/crc.c. The high
; byte of the sum stays in A. The 65C02 has nothing that makes this shorter.
data   = $2000
high   = $60
result = $C4 ; the low byte of the sum
* = $0A00
run:
  LDX #$3F
fill:
  TXA
  EOR #$5A
  STA data,X
  DEX
  BPL fill
  LDA #$FF
  STA result
  LDY #$00
byte:
  EOR data,Y
  LDX #$08
bit:
  ASL result
  ROL A
  BCC even
  EOR #$10
  STA high
  LDA result
  EOR #$21
  STA result
  LDA high
even:
  DEX
  BNE bit
  INY
  CPY #$40
  BNE byte
  STA result+1
  RTS
end:
