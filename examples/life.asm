; Conway Life on 50x23 (row 0 is the exit banner) plus rules panel.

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
  JSR paint_panel
  LDA #<gun
  STA $30
  LDA #>gun
  STA $31
seed:
  LDY #0
  LDA ($30),Y
  CMP #$FF
  BEQ seeded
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
seeded:
  JSR paint_banner
frame:
  BRK
  LDA $27
  BNE done
  JSR step
  JSR blit
  JSR paint_banner
  JMP frame
done:
  RTS

step:
  LDA #$50
  STA $42
  LDA #$04
  STA $43
  LDA #$50
  STA $18
  LDA #$D8
  STA $19
  LDA #$50
  STA $1A
  LDA #$20
  STA $1B
  LDA #$50
  STA $1C
  LDA #$28
  STA $1D
  LDA #1
  STA $11
rowloop:
  LDA $11
  CMP #1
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
  CMP #1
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
  CPY #50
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
  CPY #49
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
  CPY #49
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
  LDA #$50
  STA $16
  LDA #$20
  STA $17
  LDA #$50
  STA $18
  LDA #$04
  STA $19
  LDA #$50
  STA $1A
  LDA #$28
  STA $1B
  LDA #$50
  STA $1C
  LDA #$D8
  STA $1D
  LDX #23
blitrow:
  LDY #0
blitcol:
  LDA ($16),Y
  STA ($18),Y
  LDA ($1A),Y
  STA ($1C),Y
  INY
  CPY #50
  BNE blitcol
  CLC
  LDA $16
  ADC #80
  STA $16
  LDA $17
  ADC #0
  STA $17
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
  DEX
  BEQ blit_done
  JMP blitrow
blit_done:
  RTS

paint_panel:
  LDA #$00
  STA $16
  LDA #$04
  STA $17
  LDA #$00
  STA $1C
  LDA #$D8
  STA $1D
  LDA #<panel
  STA $1A
  LDA #>panel
  STA $1B
  LDX #24
prow:
  LDY #50
  LDA pipe
  STA ($16),Y
  CLC
  LDA $16
  ADC #52
  STA $18
  LDA $17
  ADC #0
  STA $19
  LDY #0
pcol:
  LDA ($1A),Y
  STA ($18),Y
  INY
  CPY #26
  BNE pcol
  LDY #50
pcolr:
  LDA #$80
  STA ($1C),Y
  INY
  CPY #78
  BNE pcolr
  CLC
  LDA $1A
  ADC #26
  STA $1A
  LDA $1B
  ADC #0
  STA $1B
  CLC
  LDA $16
  ADC #80
  STA $16
  LDA $17
  ADC #0
  STA $17
  CLC
  LDA $1C
  ADC #80
  STA $1C
  LDA $1D
  ADC #0
  STA $1D
  DEX
  BEQ pdone
  JMP prow
pdone:
  RTS

paint_banner:
  LDA #$0E
  STA $16
  LDA #$04
  STA $17
  LDA #$0E
  STA $1C
  LDA #$D8
  STA $1D
  LDA #<banner
  STA $1A
  LDA #>banner
  STA $1B
  LDY #0
bcol:
  LDA ($1A),Y
  STA ($16),Y
  LDA #$80
  STA ($1C),Y
  INY
  CPY #21
  BNE bcol
  RTS

live:
  .text "O"

pipe:
  .text "|"

banner:
  .text "press any key to exit"

panel:
  .text "Conway's Game of Life     "
  .text "                          "
  .text "Each cell is alive or     "
  .text "dead. Neighbours are the  "
  .text "eight adjacent cells. A   "
  .text "live cell with fewer than "
  .text "two live neighbours dies  "
  .text "(underpopulation). A live "
  .text "cell with more than three "
  .text "live neighbours dies      "
  .text "(overpopulation). A live  "
  .text "cell with two or three    "
  .text "live neighbours lives on. "
  .text "A dead cell with exactly  "
  .text "three live neighbours is  "
  .text "born.                     "
  .text "                          "
  .text "The O color shows how     "
  .text "long a cell has been      "
  .text "alive: dim green for      "
  .text "newborns, up to bright    "
  .text "yellow after 15           "
  .text "generations. Dead cells   "
  .text "stay dark.                "

; Gosper gun at column 6, row 2 (col, row), $FF end.
gun:
  .byte 30, 2
  .byte 28, 3, 30, 3
  .byte 18, 4, 19, 4, 26, 4, 27, 4, 40, 4, 41, 4
  .byte 17, 5, 21, 5, 26, 5, 27, 5, 40, 5, 41, 5
  .byte 6, 6, 7, 6, 16, 6, 22, 6, 26, 6, 27, 6
  .byte 6, 7, 7, 7, 16, 7, 20, 7, 22, 7, 23, 7, 28, 7, 30, 7
  .byte 16, 8, 22, 8, 30, 8
  .byte 17, 9, 21, 9
  .byte 18, 10, 19, 10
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
