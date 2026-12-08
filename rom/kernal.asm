; Text kernal: CHROUT at $FFD2, COUT at $FDED.
; Cursor col $24, row $25, packed color $26. Scratch $00-$05.
; RGBA slots $E000-$E03F are video firmware (host default); CHROUT does not write them.

* = $F800
chrout:
  PHA
  LDA $25
  CMP #24
  BCS chrout_abort
  LDA #0
  STA $01
  LDA $25
  STA $00
  ASL $00
  ROL $01
  ASL $00
  ROL $01
  ASL $00
  ROL $01
  ASL $00
  ROL $01
  LDA $00
  STA $04
  LDA $01
  STA $05
  ASL $00
  ROL $01
  ASL $00
  ROL $01
  CLC
  LDA $00
  ADC $04
  STA $00
  LDA $01
  ADC $05
  STA $01
  CLC
  LDA $00
  ADC $24
  STA $00
  LDA $01
  ADC #0
  STA $01
  CLC
  LDA $00
  STA $02
  LDA $01
  ADC #$04
  STA $03
  CLC
  LDA $02
  STA $04
  LDA $03
  ADC #$D4
  STA $05
  PLA
  LDY #0
  STA ($02),Y
  LDA $26
  STA ($04),Y
  INC $24
  LDA $24
  CMP #80
  BCC chrout_out
  LDA #0
  STA $24
  INC $25
chrout_out:
  RTS
chrout_abort:
  PLA
  RTS

* = $FFD2
  JMP chrout

* = $FDED
  JMP chrout
