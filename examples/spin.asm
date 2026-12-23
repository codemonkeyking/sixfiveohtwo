; spin.asm — a ship turns as it flies past a planet (ADR 0120).
;
; The ship is one 16x16 sprite, drawn nose up. Before the first frame SPRTURN
; renders it at 16 headings, which takes over a second; after that TRNDRAW
; draws the picture of the heading it wants. The ship moves a column every
; fourth frame and takes the next heading every eighth one, clockwise, about
; its own center. Page 2 (BANKSEL 3) keeps the stars and the planet, and
; BCOPY lays them over the old ship. The timer sets 60 steps a second. BRK
; shows each frame; a key ends the program with TEXT.

.include "../include/kernal.asm"

ZERO    = 0
BANKP1  = 2     ; BANKSEL: hires page 1, shown
BANKP2  = 3     ; hires page 2, the background
JIFLO   = $9A   ; 17050 cycles, 1/60 s at 1,023,000 Hz
JIFHI   = $42
SHIPNUM = 0     ; sprite number
SHIPROW = 92
SHIPPAL = $10   ; palette row 1
HEADNUM = 16    ; headings, in pictures 0 to 15
HEADEND = 15
GLIDE   = 3     ; a new column when these frame bits are 0
STARCOL = 15
STARSZ  = 3
STAREND = 84    ; 28 stars
PLANCOL = 6
PLANX   = 220
PLANY   = 130
PLANR   = 36
RGBASZ  = 4
PALEND  = 16
OFFLO   = $EC   ; column -20, just off the left edge
OFFHI   = $FF
PASTLO  = $44   ; column 324, just off the right edge
PASTHI  = 1

INDEX   = $40   ; offset or number in a loop
SHIPX   = $41   ; column (2)
SHIPXH  = $42
FRAMES  = $43   ; frames shown

* = $0A00
  JSR KGRAPH
  JSR colors
  LDA #BANKP2
  STA BANKSEL
  JSR sky
  JSR KBCOPY     ; show the sky while the headings are rendered
  JSR render
  LDA #OFFLO
  STA SHIPX
  LDA #OFFHI
  STA SHIPXH
  LDA #ZERO
  STA FRAMES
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
  LDA SHIPX
  STA BITX
  LDA SHIPXH
  STA BITXH
  LDY #SHIPROW
  LDX #SHIPPAL
  LDA FRAMES
  LSR A
  LSR A
  LSR A
  AND #HEADEND
  JSR KTRNDRAW
  JSR move
  STA TMRHALT    ; sleep until the next 1/60 s
  STA TMRSTAT    ; acknowledge, or the next halt returns at once
  BRK
  LDA KEYLAT
  BEQ frame
  LDA #ZERO
  STA KEYLAT
  STA TMRCTL
  JMP KTEXT

; One column right every fourth frame, and back to the left edge after the right one.
move:
  INC FRAMES
  LDA FRAMES
  AND #GLIDE
  BNE moved
  INC SHIPX
  BNE nocarry
  INC SHIPXH
nocarry:
  LDA SHIPX
  CMP #PASTLO
  BNE moved
  LDA SHIPXH
  CMP #PASTHI
  BNE moved
  LDA #OFFLO
  STA SHIPX
  LDA #OFFHI
  STA SHIPXH
moved:
  RTS

; Write the sprite and render it at each heading: picture n is turned by
; n * 16, a sixteenth of a turn each.
render:
  LDA #<ship
  STA LINPTR
  LDA #>ship
  STA LINPTRH
  LDA #SHIPNUM
  JSR KSPRPUT
  LDA #ZERO
  STA INDEX
heading:
  LDA INDEX
  TAX
  ASL A
  ASL A
  ASL A
  ASL A
  TAY
  LDA #SHIPNUM
  JSR KSPRTURN
  INC INDEX
  LDA INDEX
  CMP #HEADNUM
  BNE heading
  RTS

; Stars and a planet.
sky:
  LDX #ZERO
nextstar:
  STX INDEX
  LDA stars,X
  STA BITX
  LDA stars+1,X
  STA BITXH
  LDA stars+2,X
  TAY
  LDA #STARCOL
  JSR KHPLOT
  CLC
  LDA INDEX
  ADC #STARSZ
  TAX
  CPX #STAREND
  BNE nextstar
  LDA #PLANX
  STA BITX
  LDA #ZERO
  STA BITXH
  LDA #PLANR
  STA OVALRX
  STA OVALRY
  LDY #PLANY
  LDA #PLANCOL
  JMP KFOVAL

; Set colors 1 to 4 of palette row 1.
colors:
  LDX #ZERO
nextcol:
  STX INDEX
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
  LDA INDEX
  ADC #RGBASZ
  TAX
  CPX #PALEND
  BNE nextcol
  RTS

; The palette entries set, and their red, green, blue and alpha: hull,
; cockpit, flame and wing.
slots:
  .byte $11, $12, $13, $14
shades:
  .byte 220, 225, 235, 255
  .byte 80, 200, 255, 255
  .byte 255, 150, 40, 255
  .byte 210, 50, 70, 255

; Column (low, high) and row.
stars:
  .byte 134, 0, 193, 187, 0, 180, 19, 1, 11, 242, 0, 67
  .byte 30, 0, 44, 61, 0, 99, 244, 0, 67, 198, 0, 143
  .byte 56, 0, 150, 131, 0, 7, 114, 0, 108, 147, 0, 50
  .byte 203, 0, 44, 40, 0, 39, 231, 0, 36, 71, 0, 4
  .byte 6, 0, 57, 114, 0, 46, 89, 0, 78, 164, 0, 54
  .byte 24, 1, 177, 108, 0, 50, 104, 0, 102, 156, 0, 9
  .byte 188, 0, 110, 88, 0, 41, 139, 0, 20, 173, 0, 81

; Two pixels a byte; 0 is see-through.
ship:
  .byte $00, $00, $00, $01, $10, $00, $00, $00
  .byte $00, $00, $00, $01, $10, $00, $00, $00
  .byte $00, $00, $00, $11, $11, $00, $00, $00
  .byte $00, $00, $00, $12, $21, $00, $00, $00
  .byte $00, $00, $00, $12, $21, $00, $00, $00
  .byte $00, $00, $01, $12, $21, $10, $00, $00
  .byte $00, $00, $01, $11, $11, $10, $00, $00
  .byte $00, $00, $11, $11, $11, $11, $00, $00
  .byte $00, $04, $11, $11, $11, $11, $40, $00
  .byte $00, $44, $11, $11, $11, $11, $44, $00
  .byte $04, $44, $11, $11, $11, $11, $44, $40
  .byte $44, $44, $01, $11, $11, $10, $44, $44
  .byte $44, $00, $01, $11, $11, $10, $00, $44
  .byte $40, $00, $00, $33, $33, $00, $00, $04
  .byte $00, $00, $00, $33, $33, $00, $00, $00
  .byte $00, $00, $00, $03, $30, $00, $00, $00
