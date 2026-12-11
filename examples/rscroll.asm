; Fill 24 numbered rows, then RSCROLL so the terminal can show the page move down.

* = $0C00
  LDA #$70
  STA $26
  JSR $FFE7
  LDX #0
row:
  STX $25
  LDA #0
  STA $24
  LDA #$52
  JSR $FFD2
  LDA #$4F
  JSR $FFD2
  LDA #$57
  JSR $FFD2
  LDA #$20
  JSR $FFD2
  LDA #$30
  STA $10
  TXA
tens:
  CMP #10
  BCC ones
  SEC
  SBC #10
  INC $10
  JMP tens
ones:
  PHA
  LDA $10
  JSR $FFD2
  PLA
  CLC
  ADC #$30
  JSR $FFD2
  INX
  CPX #24
  BNE row
  BRK
  JSR $FFD5
  BRK
  JSR $FFD5
  BRK
  JSR $FFD5
  JSR $FD0C
  RTS
