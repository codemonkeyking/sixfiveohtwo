; sprites.asm — two fish and two jellyfish swim across the page (ADR 0119).
;
; Page 2 (BANKSEL 3) keeps the sea, sand and weed. Each frame BCOPY lays it
; over page 1, which wipes the old sprites, and SPRDRAW draws each swimmer in
; its new place. There are only two sprites in bank 1: the second fish and
; jellyfish are the same pictures in another palette row, the fish mirrored
; left to right and the jellyfish top to bottom. The fish cross the left and
; right edges, and the jellyfish the top and bottom ones. The timer sets
; 60 steps a second. BRK shows each frame; a key ends the program with TEXT.

.include "../include/kernal.asm"

ZERO    = 0
ONEVAL  = 1
BANKP1  = 2     ; BANKSEL: hires page 1, shown
BANKP2  = 3     ; hires page 2, the background
JIFLO   = $9A   ; 17050 cycles, 1/60 s at 1,023,000 Hz
JIFHI   = $42
FISHNUM = 0     ; sprite numbers
JELLNUM = 1
SEACOL  = 4
SANDCOL = 3
WEEDCOL = 2
XENDLO  = $3F   ; the last column, 319
XENDHI  = 1
SEAEND  = 179   ; last row of the sea
SANDTOP = 180
PAGEEND = 199
WEEDX0  = 40
WEEDX1  = 44
WEEDX2  = 250
WEEDX3  = 256
WEEDY0  = 130
WEEDY1  = 110
RGBASZ  = 4
PALEND  = 32    ; two rows of four colors
OFFLO   = $F0   ; column -16, just off the left edge
OFFHI   = $FF
PASTLO  = $40   ; column 320, just off the right edge
SWIMSZ  = 7     ; bytes for each swimmer
SWIMEND = 28    ; four of them

SWIMIX  = $40   ; offset of the swimmer being moved
PALIX   = $41   ; offset in the palette table

* = $0A00
  JSR KGRAPH
  JSR colors
  LDA #<fish
  STA LINPTR
  LDA #>fish
  STA LINPTRH
  LDA #FISHNUM
  JSR KSPRPUT
  LDA #<jelly
  STA LINPTR
  LDA #>jelly
  STA LINPTRH
  LDA #JELLNUM
  JSR KSPRPUT
  LDA #BANKP2
  STA BANKSEL
  JSR sea
  LDA #JIFLO
  STA TMRPER
  LDA #JIFHI
  STA TMRPERH
  LDA #TMRRUN
  STA TMRCTL

frame:
  LDA #BANKP2
  STA BANKSEL
  JSR KBCOPY
  LDA #BANKP1
  STA BANKSEL
  LDX #ZERO
swim:
  STX SWIMIX
  JSR drawone
  JSR moveone
  CLC
  LDA SWIMIX
  ADC #SWIMSZ
  TAX
  CPX #SWIMEND
  BNE swim
  STA TMRHALT    ; sleep until the next 1/60 s
  STA TMRSTAT    ; acknowledge, or the next halt returns at once
  BRK
  LDA KEYLAT
  BEQ frame
  LDA #ZERO
  STA KEYLAT
  STA TMRCTL
  JMP KTEXT

; Draw the swimmer at SWIMIX.
drawone:
  LDA swimmers,X
  STA BITX
  LDA swimmers+1,X
  STA BITXH
  LDA swimmers+2,X
  TAY
  LDA swimmers+6,X
  PHA
  LDA swimmers+5,X
  TAX
  PLA
  JMP KSPRDRAW

; Add its steps. A column past either edge starts again at the other. The row
; is one byte and needs no check: 200 to 240 are off the page, and 241 to 255
; are the rows above it.
moveone:
  LDX SWIMIX
  CLC
  LDA swimmers+2,X
  ADC swimmers+4,X
  STA swimmers+2,X
  LDY #ZERO
  LDA swimmers+3,X
  BPL addcol
  DEY
addcol:
  CLC
  ADC swimmers,X
  STA swimmers,X
  TYA
  ADC swimmers+1,X
  STA swimmers+1,X
  BMI atleft
  BEQ moved
  LDA swimmers,X
  CMP #PASTLO
  BCC moved
  LDA #OFFLO
  STA swimmers,X
  LDA #OFFHI
  STA swimmers+1,X
moved:
  RTS
atleft:
  LDA swimmers,X
  CMP #OFFLO
  BCS moved
  LDA #XENDLO
  STA swimmers,X
  LDA #XENDHI
  STA swimmers+1,X
  RTS

; Set colors 1 to 4 of palette rows 1 and 2.
colors:
  LDX #ZERO
nextcol:
  STX PALIX
  TXA
  CLC
  ADC #<shades
  STA PALPTR
  LDA #>shades
  ADC #ZERO
  STA PALPTRH
  TXA
  LSR A
  LSR A
  TAX
  LDA slots,X
  TAX
  JSR KSETPAL
  CLC
  LDA PALIX
  ADC #RGBASZ
  TAX
  CPX #PALEND
  BNE nextcol
  RTS

; The background: blue sea, sand below it, and two blades of weed.
sea:
  LDA #ZERO
  STA BITX
  STA BITXH
  LDA #XENDLO
  STA LINEX1
  LDA #XENDHI
  STA LINEX1H
  LDA #SEAEND
  STA LINEY1
  LDY #ZERO
  LDA #SEACOL
  JSR KFRECT
  LDA #ZERO
  STA BITX
  STA BITXH
  LDA #XENDLO
  STA LINEX1
  LDA #XENDHI
  STA LINEX1H
  LDA #PAGEEND
  STA LINEY1
  LDY #SANDTOP
  LDA #SANDCOL
  JSR KFRECT
  LDA #WEEDX0
  STA BITX
  LDA #ZERO
  STA BITXH
  STA LINEX1H
  LDA #WEEDX1
  STA LINEX1
  LDA #SEAEND
  STA LINEY1
  LDY #WEEDY0
  LDA #WEEDCOL
  JSR KFRECT
  LDA #WEEDX2
  STA BITX
  LDA #ZERO
  STA BITXH
  LDA #<WEEDX3
  STA LINEX1
  LDA #>WEEDX3
  STA LINEX1H
  LDA #SEAEND
  STA LINEY1
  LDY #WEEDY1
  LDA #WEEDCOL
  JMP KFRECT

; Column (low, high), row, column step, row step, palette row and flips,
; sprite number.
swimmers:
  .byte 30, 0, 60, 2, 0, $10, FISHNUM
  .byte $0E, 1, 110, $FF, 0, $21, FISHNUM    ; 270, mirrored
  .byte 90, 0, 150, 0, $FF, $10, JELLNUM
  .byte 200, 0, 20, 0, 1, $22, JELLNUM       ; upside down

; The palette entries set, and their red, green, blue and alpha.
slots:
  .byte $11, $12, $13, $14, $21, $22, $23, $24
shades:
  .byte 255, 130, 30, 255
  .byte 220, 80, 20, 255
  .byte 255, 255, 255, 255
  .byte 0, 0, 0, 255
  .byte 200, 120, 255, 255
  .byte 255, 230, 60, 255
  .byte 255, 240, 160, 255
  .byte 0, 0, 0, 255

; Two pixels a byte; 0 is see-through.
fish:
  .byte $00, $00, $00, $00, $00, $00, $00, $00
  .byte $00, $00, $00, $00, $00, $00, $00, $00
  .byte $00, $00, $00, $22, $20, $00, $00, $00
  .byte $00, $00, $02, $22, $22, $00, $00, $00
  .byte $10, $00, $01, $11, $11, $10, $00, $00
  .byte $11, $00, $11, $11, $31, $11, $00, $00
  .byte $11, $10, $11, $13, $31, $11, $10, $00
  .byte $01, $11, $11, $13, $31, $14, $41, $00
  .byte $01, $11, $11, $13, $31, $14, $31, $00
  .byte $01, $11, $11, $13, $31, $11, $11, $10
  .byte $11, $10, $11, $13, $31, $11, $10, $00
  .byte $11, $00, $11, $11, $31, $11, $00, $00
  .byte $10, $00, $01, $11, $11, $10, $00, $00
  .byte $00, $00, $00, $22, $20, $00, $00, $00
  .byte $00, $00, $00, $02, $20, $00, $00, $00
  .byte $00, $00, $00, $00, $00, $00, $00, $00
jelly:
  .byte $00, $00, $00, $00, $00, $00, $00, $00
  .byte $00, $00, $01, $11, $11, $10, $00, $00
  .byte $00, $01, $13, $33, $31, $11, $10, $00
  .byte $00, $11, $33, $11, $11, $11, $11, $00
  .byte $01, $13, $31, $11, $11, $11, $11, $10
  .byte $01, $13, $11, $11, $11, $11, $11, $10
  .byte $01, $11, $11, $11, $11, $11, $11, $10
  .byte $01, $11, $11, $11, $11, $11, $11, $10
  .byte $02, $22, $22, $22, $22, $22, $22, $20
  .byte $00, $20, $02, $02, $20, $20, $02, $00
  .byte $00, $30, $03, $00, $30, $30, $03, $00
  .byte $00, $03, $03, $03, $00, $30, $30, $00
  .byte $00, $03, $00, $30, $30, $03, $30, $00
  .byte $00, $30, $00, $30, $03, $00, $30, $00
  .byte $00, $30, $03, $00, $03, $00, $30, $00
  .byte $00, $00, $03, $00, $30, $00, $00, $00
