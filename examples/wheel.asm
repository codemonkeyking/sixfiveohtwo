; Fill 80×24 with packed color $00, then SETPAL slot 0 around a hue wheel until $27.

* = $0C00
  LDA #0
  STA $26
  JSR $FFE7
  LDA #0
  STA $30
frame:
  LDA $30
  ASL A
  ASL A
  CLC
  ADC #<wheel
  STA $0A
  LDA #0
  ADC #>wheel
  STA $0B
  LDX #0
  JSR $FFDE
  BRK
  LDA $27
  BNE done
  INC $30
  LDA $30
  CMP #24
  BCC frame
  LDA #0
  STA $30
  JMP frame
done:
  RTS

wheel:
  .byte 0, 0, 0, 255
  .byte 255, 0, 0, 255
  .byte 255, 85, 0, 255
  .byte 255, 170, 0, 255
  .byte 255, 255, 0, 255
  .byte 170, 255, 0, 255
  .byte 85, 255, 0, 255
  .byte 0, 255, 0, 255
  .byte 0, 255, 85, 255
  .byte 0, 255, 170, 255
  .byte 0, 255, 255, 255
  .byte 0, 170, 255, 255
  .byte 0, 85, 255, 255
  .byte 0, 0, 255, 255
  .byte 85, 0, 255, 255
  .byte 170, 0, 255, 255
  .byte 255, 0, 255, 255
  .byte 255, 0, 170, 255
  .byte 255, 0, 85, 255
  .byte 255, 0, 0, 255
  .byte 170, 0, 0, 255
  .byte 85, 0, 0, 255
  .byte 0, 0, 0, 255
  .byte 85, 0, 0, 255
