; Conway Life on 80x24. Gosper glider gun of O; fg nibble is health.

* = $0C00
  LDA #0
  STA $26
  JSR $FFE7
  LDX #1
  LDA #<pal
  STA $0A
  LDA #>pal
  STA $0B
palloop:
  JSR $FFDE
  CLC
  LDA $0A
  ADC #4
  STA $0A
  LDA $0B
  ADC #0
  STA $0B
  INX
  CPX #16
  BNE palloop
  LDA #<gun
  STA $30
  LDA #>gun
  STA $31
seed:
  LDY #0
  LDA ($30),Y
  CMP #$FF
  BEQ frame
  STA $10
  INY
  LDA ($30),Y
  STA $11
  JSR set_ptrs
  LDY #0
  LDA live
  STA ($16),Y
  LDA #$10
  STA ($18),Y
  CLC
  LDA $30
  ADC #2
  STA $30
  LDA $31
  ADC #0
  STA $31
  JMP seed
frame:
  BRK
  LDA $27
  BNE done
  JSR step
  JSR blit
  JMP frame
done:
  RTS

step:
  LDA #$00
  STA $42
  LDA #$04
  STA $43
  LDA #$00
  STA $18
  LDA #$D8
  STA $19
  LDA #$00
  STA $1A
  LDA #$20
  STA $1B
  LDA #$00
  STA $1C
  LDA #$28
  STA $1D
  LDA #0
  STA $11
rowloop:
  LDA $11
  BEQ skip_prev
  SEC
  LDA $42
  SBC #80
  STA $40
  LDA $43
  SBC #0
  STA $41
skip_prev:
  LDA $11
  CMP #23
  BEQ skip_nrow
  CLC
  LDA $42
  ADC #80
  STA $44
  LDA $43
  ADC #0
  STA $45
skip_nrow:
  LDY #0
colloop:
  LDA #0
  STA $14
  LDA $11
  BEQ no_prev
  LDA $40
  STA $20
  LDA $41
  STA $21
  JSR count_three
no_prev:
  JSR count_sides
  LDA $11
  CMP #23
  BEQ no_nrow
  LDA $44
  STA $20
  LDA $45
  STA $21
  JSR count_three
no_nrow:
  LDA ($42),Y
  CMP live
  BEQ was_live
  LDA $14
  CMP #3
  BNE die
  LDA live
  STA ($1A),Y
  LDA #$10
  STA ($1C),Y
  JMP nextcell
was_live:
  LDA $14
  CMP #2
  BEQ survive
  CMP #3
  BNE die
survive:
  LDA ($18),Y
  LSR A
  LSR A
  LSR A
  LSR A
  CLC
  ADC #1
  CMP #$10
  BCC health_ok
  LDA #$0F
health_ok:
  ASL A
  ASL A
  ASL A
  ASL A
  STA ($1C),Y
  LDA live
  STA ($1A),Y
  JMP nextcell
die:
  LDA #$20
  STA ($1A),Y
  LDA #0
  STA ($1C),Y
nextcell:
  INY
  CPY #80
  BEQ nextrow
  JMP colloop
nextrow:
  CLC
  LDA $42
  ADC #80
  STA $42
  LDA $43
  ADC #0
  STA $43
  CLC
  LDA $18
  ADC #80
  STA $18
  LDA $19
  ADC #0
  STA $19
  CLC
  LDA $1A
  ADC #80
  STA $1A
  LDA $1B
  ADC #0
  STA $1B
  CLC
  LDA $1C
  ADC #80
  STA $1C
  LDA $1D
  ADC #0
  STA $1D
  INC $11
  LDA $11
  CMP #24
  BEQ step_done
  JMP rowloop
step_done:
  RTS

count_three:
  CPY #0
  BEQ ct_mid
  DEY
  LDA ($20),Y
  INY
  CMP live
  BNE ct_mid
  INC $14
ct_mid:
  LDA ($20),Y
  CMP live
  BNE ct_right
  INC $14
ct_right:
  CPY #79
  BEQ ct_done
  INY
  LDA ($20),Y
  DEY
  CMP live
  BNE ct_done
  INC $14
ct_done:
  RTS

count_sides:
  CPY #0
  BEQ cs_right
  DEY
  LDA ($42),Y
  INY
  CMP live
  BNE cs_right
  INC $14
cs_right:
  CPY #79
  BEQ cs_done
  INY
  LDA ($42),Y
  DEY
  CMP live
  BNE cs_done
  INC $14
cs_done:
  RTS

set_ptrs:
  JSR index
  CLC
  LDA $1E
  ADC #$00
  STA $16
  LDA $1F
  ADC #$04
  STA $17
  CLC
  LDA $1E
  ADC #$00
  STA $18
  LDA $1F
  ADC #$D8
  STA $19
  CLC
  LDA $1E
  ADC #$00
  STA $1A
  LDA $1F
  ADC #$20
  STA $1B
  CLC
  LDA $1E
  ADC #$00
  STA $1C
  LDA $1F
  ADC #$28
  STA $1D
  RTS

index:
  LDA #0
  STA $1F
  LDA $11
  STA $1E
  ASL $1E
  ROL $1F
  ASL $1E
  ROL $1F
  ASL $1E
  ROL $1F
  ASL $1E
  ROL $1F
  LDA $1E
  STA $22
  LDA $1F
  STA $23
  ASL $1E
  ROL $1F
  ASL $1E
  ROL $1F
  CLC
  LDA $1E
  ADC $22
  STA $1E
  LDA $1F
  ADC $23
  STA $1F
  CLC
  LDA $1E
  ADC $10
  STA $1E
  LDA $1F
  ADC #0
  STA $1F
  RTS

blit:
  LDA #$00
  STA $16
  LDA #$20
  STA $17
  LDA #$00
  STA $18
  LDA #$04
  STA $19
  LDA #$00
  STA $1A
  LDA #$28
  STA $1B
  LDA #$00
  STA $1C
  LDA #$D8
  STA $1D
  LDX #7
  LDY #0
copy256:
  LDA ($16),Y
  STA ($18),Y
  LDA ($1A),Y
  STA ($1C),Y
  INY
  BNE copy256
  INC $17
  INC $19
  INC $1B
  INC $1D
  DEX
  BNE copy256
  LDY #0
copyrest:
  LDA ($16),Y
  STA ($18),Y
  LDA ($1A),Y
  STA ($1C),Y
  INY
  CPY #128
  BNE copyrest
  RTS

live:
  .text "O"

; Gosper gun at column 1, row 5 (col, row), $FF end.
gun:
  .byte 25, 5
  .byte 23, 6, 25, 6
  .byte 13, 7, 14, 7, 21, 7, 22, 7, 35, 7, 36, 7
  .byte 12, 8, 16, 8, 21, 8, 22, 8, 35, 8, 36, 8
  .byte 1, 9, 2, 9, 11, 9, 17, 9, 21, 9, 22, 9
  .byte 1, 10, 2, 10, 11, 10, 15, 10, 17, 10, 18, 10, 23, 10, 25, 10
  .byte 11, 11, 17, 11, 25, 11
  .byte 12, 12, 16, 12
  .byte 13, 13, 14, 13
  .byte $FF

pal:
  .byte 0, 48, 0, 255
  .byte 0, 80, 0, 255
  .byte 0, 112, 0, 255
  .byte 16, 144, 0, 255
  .byte 40, 176, 0, 255
  .byte 72, 200, 0, 255
  .byte 112, 220, 0, 255
  .byte 160, 232, 0, 255
  .byte 200, 240, 20, 255
  .byte 220, 248, 40, 255
  .byte 236, 252, 64, 255
  .byte 248, 255, 96, 255
  .byte 255, 255, 140, 255
  .byte 255, 255, 190, 255
  .byte 255, 255, 230, 255
