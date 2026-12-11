; life.asm — Conway's Game of Life on the 80x24 text page.
;
; Loads at $0C00. CLS, SETPAL a dim-green to bright-yellow health ramp,
; paint a static rules panel, seed a Gosper glider gun of O, then BRK
; each generation until $27 is set (any key or window close).
;
; Layout: columns 0-49 are Life (row 0 is the exit banner, rows 1-23
; the board). Column 50 is "|", 51 is a space, 52-77 a 26-column panel,
; 78-79 unused. Live cells are "O"; the foreground nibble is how many
; generations that cell has stayed alive, 1-15. Edges do not wrap.
;
; Panel copy is a short wrap of the B3/S23 rules as given on
;   https://conwaylife.com/
; (underpopulation, overpopulation, survival, birth), plus a line on
; the health colors. That page is the source for the description, not
; a verbatim reprint.

; Kernal jump table and ZP (CLS is a 3-letter name the assembler rejects).
KCLS    = $FFE7
SETPAL  = $FFDE
PACKCOL = $26
KEYLAT  = $27
PALPTR  = $0A

COLS       = 80
ROWS       = 24
LIFE_W     = 50
LIFE_LASTX = 49
LIFE_FIRST = 1
LIFE_LAST  = 23
GLYPH      = $0400
COLORRAM   = $D800
NEXTG      = $2000
NEXTC      = $2800
SPACE      = $20
HEALTH1    = $10
HEALTHMAX  = $0F
BIRTH      = 3
SURVIVE    = 2
GUN_END    = $FF
GUN_PAIR   = 2
RGBA       = 4
NPAL       = 16
PAL_FIRST  = 1
PIPECOL    = 50
PANELCOL   = 52
PANELW     = 26
COLOREND   = 78
BANNERX    = 14
BANNERN    = 21
FGINK      = $80

; Entry: packed color 0, CLS, SETPAL slots 1-15 from pal, panel, gun, loop.
* = $0C00
  LDA #0
  STA PACKCOL
  JSR KCLS
  LDX #PAL_FIRST
  LDA #<pal
  STA PALPTR
  LDA #>pal
  STA PALPTR+1
palloop:
  JSR SETPAL
  CLC
  LDA PALPTR
  ADC #RGBA
  STA PALPTR
  LDA PALPTR+1
  ADC #0
  STA PALPTR+1
  INX
  CPX #NPAL
  BNE palloop
  JSR paint_panel
  LDA #<gun
  STA $30
  LDA #>gun
  STA $31
; Copy (col,row) pairs from gun until GUN_END. Each live cell is O, fg 1.
seed:
  LDY #0
  LDA ($30),Y
  CMP #GUN_END
  BEQ seeded
  STA $10
  INY
  LDA ($30),Y
  STA $11
  JSR set_ptrs
  LDY #0
  LDA live
  STA ($16),Y
  LDA #HEALTH1
  STA ($18),Y
  CLC
  LDA $30
  ADC #GUN_PAIR
  STA $30
  LDA $31
  ADC #0
  STA $31
  JMP seed
seeded:
  JSR paint_banner
; One painted generation per BRK. Host Fill/TryFill sets KEYLAT to stop.
frame:
  BRK
  LDA KEYLAT
  BNE done
  JSR step
  JSR blit
  JSR paint_banner
  JMP frame
done:
  RTS

; B3/S23 into NEXTG/NEXTC for rows 1-23, cols 0-49. Neighbors off-board
; (row 0, col 50+, page edges) count as dead. Pointers walk one 80-byte
; glyph row at a time.
step:
  LDA #<GLYPH+80
  STA $42
  LDA #>GLYPH+80
  STA $43
  LDA #<COLORRAM+80
  STA $18
  LDA #>COLORRAM+80
  STA $19
  LDA #<NEXTG+80
  STA $1A
  LDA #>NEXTG+80
  STA $1B
  LDA #<NEXTC+80
  STA $1C
  LDA #>NEXTC+80
  STA $1D
  LDA #LIFE_FIRST
  STA $11
rowloop:
  LDA $11
  CMP #LIFE_FIRST
  BEQ skip_prev
  SEC
  LDA $42
  SBC #COLS
  STA $40
  LDA $43
  SBC #0
  STA $41
skip_prev:
  LDA $11
  CMP #LIFE_LAST
  BEQ skip_nrow
  CLC
  LDA $42
  ADC #COLS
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
  CMP #LIFE_FIRST
  BEQ no_prev
  LDA $40
  STA $20
  LDA $41
  STA $21
  JSR count_three
no_prev:
  JSR count_sides
  LDA $11
  CMP #LIFE_LAST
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
  CMP #BIRTH
  BNE die
  LDA live
  STA ($1A),Y
  LDA #HEALTH1
  STA ($1C),Y
  JMP nextcell
was_live:
  LDA $14
  CMP #SURVIVE
  BEQ survive
  CMP #BIRTH
  BNE die
survive:
  LDA ($18),Y
  LSR A
  LSR A
  LSR A
  LSR A
  CLC
  ADC #1
  CMP #HEALTH1
  BCC health_ok
  LDA #HEALTHMAX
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
  LDA #SPACE
  STA ($1A),Y
  LDA #0
  STA ($1C),Y
nextcell:
  INY
  CPY #LIFE_W
  BEQ nextrow
  JMP colloop
nextrow:
  CLC
  LDA $42
  ADC #COLS
  STA $42
  LDA $43
  ADC #0
  STA $43
  CLC
  LDA $18
  ADC #COLS
  STA $18
  LDA $19
  ADC #0
  STA $19
  CLC
  LDA $1A
  ADC #COLS
  STA $1A
  LDA $1B
  ADC #0
  STA $1B
  CLC
  LDA $1C
  ADC #COLS
  STA $1C
  LDA $1D
  ADC #0
  STA $1D
  INC $11
  LDA $11
  CMP #ROWS
  BEQ step_done
  JMP rowloop
step_done:
  RTS

; Add live cells in ($20),Y-1 / Y / Y+1 to $14. Skips Y-1 at col 0 and
; Y+1 at LIFE_LASTX. Used for the row above and the row below.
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
  CPY #LIFE_LASTX
  BEQ ct_done
  INY
  LDA ($20),Y
  DEY
  CMP live
  BNE ct_done
  INC $14
ct_done:
  RTS

; Add live cells in the current glyph row ($42),Y-1 and Y+1 to $14.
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
  CPY #LIFE_LASTX
  BEQ cs_done
  INY
  LDA ($42),Y
  DEY
  CMP live
  BNE cs_done
  INC $14
cs_done:
  RTS

; From $10=col, $11=row, set glyph/color/scratch pointers at that cell.
set_ptrs:
  JSR index
  CLC
  LDA $1E
  ADC #<GLYPH
  STA $16
  LDA $1F
  ADC #>GLYPH
  STA $17
  CLC
  LDA $1E
  ADC #<COLORRAM
  STA $18
  LDA $1F
  ADC #>COLORRAM
  STA $19
  CLC
  LDA $1E
  ADC #<NEXTG
  STA $1A
  LDA $1F
  ADC #>NEXTG
  STA $1B
  CLC
  LDA $1E
  ADC #<NEXTC
  STA $1C
  LDA $1F
  ADC #>NEXTC
  STA $1D
  RTS

; $1E/$1F := row ($11) * 80 + col ($10). 80 = 64 + 16.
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

; Copy 50 columns of NEXTG/NEXTC onto glyph/color RAM for rows 1-23.
; Leaves row 0 and columns 50-79 alone.
blit:
  LDA #<NEXTG+80
  STA $16
  LDA #>NEXTG+80
  STA $17
  LDA #<GLYPH+80
  STA $18
  LDA #>GLYPH+80
  STA $19
  LDA #<NEXTC+80
  STA $1A
  LDA #>NEXTC+80
  STA $1B
  LDA #<COLORRAM+80
  STA $1C
  LDA #>COLORRAM+80
  STA $1D
  LDX #LIFE_LAST
blitrow:
  LDY #0
blitcol:
  LDA ($16),Y
  STA ($18),Y
  LDA ($1A),Y
  STA ($1C),Y
  INY
  CPY #LIFE_W
  BNE blitcol
  CLC
  LDA $16
  ADC #COLS
  STA $16
  LDA $17
  ADC #0
  STA $17
  CLC
  LDA $18
  ADC #COLS
  STA $18
  LDA $19
  ADC #0
  STA $19
  CLC
  LDA $1A
  ADC #COLS
  STA $1A
  LDA $1B
  ADC #0
  STA $1B
  CLC
  LDA $1C
  ADC #COLS
  STA $1C
  LDA $1D
  ADC #0
  STA $1D
  DEX
  BEQ blit_done
  JMP blitrow
blit_done:
  RTS

; Once after CLS: "|" in column 50, 26-byte panel lines in 52-77, fg FGINK.
paint_panel:
  LDA #<GLYPH
  STA $16
  LDA #>GLYPH
  STA $17
  LDA #<COLORRAM
  STA $1C
  LDA #>COLORRAM
  STA $1D
  LDA #<panel
  STA $1A
  LDA #>panel
  STA $1B
  LDX #ROWS
prow:
  LDY #PIPECOL
  LDA pipe
  STA ($16),Y
  CLC
  LDA $16
  ADC #PANELCOL
  STA $18
  LDA $17
  ADC #0
  STA $19
  LDY #0
pcol:
  LDA ($1A),Y
  STA ($18),Y
  INY
  CPY #PANELW
  BNE pcol
  LDY #PIPECOL
pcolr:
  LDA #FGINK
  STA ($1C),Y
  INY
  CPY #COLOREND
  BNE pcolr
  CLC
  LDA $1A
  ADC #PANELW
  STA $1A
  LDA $1B
  ADC #0
  STA $1B
  CLC
  LDA $16
  ADC #COLS
  STA $16
  LDA $17
  ADC #0
  STA $17
  CLC
  LDA $1C
  ADC #COLS
  STA $1C
  LDA $1D
  ADC #0
  STA $1D
  DEX
  BEQ pdone
  JMP prow
pdone:
  RTS

; Center "press any key to exit" on row 0 of the Life region (col 14).
paint_banner:
  LDA #<GLYPH+14
  STA $16
  LDA #>GLYPH+14
  STA $17
  LDA #<COLORRAM+14
  STA $1C
  LDA #>COLORRAM+14
  STA $1D
  LDA #<banner
  STA $1A
  LDA #>banner
  STA $1B
  LDY #0
bcol:
  LDA ($1A),Y
  STA ($16),Y
  LDA #FGINK
  STA ($1C),Y
  INY
  CPY #BANNERN
  BNE bcol
  RTS

; Live glyph.
live:
  .text "O"

; Splitter between the board and the rules panel.
pipe:
  .text "|"

; 21-character exit hint (centered in 50 columns).
banner:
  .text "press any key to exit"

; 24 lines of 26 characters: title, blank, ConwayLife.com rules, colors.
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

; Classic Gosper glider gun as (col, row) pairs, shifted to col 6 row 2.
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
  .byte GUN_END

; RGBA for palette slots 1-15: dim green through bright yellow (health).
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
