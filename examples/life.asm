; life.asm — Conway's Game of Life on the 80x24 text page.
;
; Loads at $0A00. CLS, SETPAL a dim-green to bright-yellow health ramp,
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

.include "../include/kernal.asm"

ZERO       = 0
ONEVAL     = 1
COLS       = 80
ROWS       = 24
LIFE_W     = 50
LIFE_LASTX = 49
LIFE_FIRST = 1
LIFE_LAST  = 23
; The text page is in aux bank 1 (ADR 0067). Life works on a main-memory
; shadow of the whole page (glyphs then colors, the same layout as the text
; bank) and builds the next generation in a second one. The memory manager
; copies the second over the first and the first to the text bank before each
; BRK. Both hold the panel and the banner, so those are painted only once.
GLYPH      = $4000
COLORRAM   = $4780
NEXTG      = $5000
NEXTC      = $5780
PAGESZ     = 3840
GLYCOLH    = $07   ; high byte of COLORRAM - GLYPH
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
PANELLST   = 77
BANNERX    = 14
BANNERN    = 21
BANNERL    = 34
FGINK      = $80

; Program ZP (kernal PACKCOL/KEYLAT/PALPTR live in the include).
CELLX      = $10
CELLY      = $11
COLX       = $14
DSTGP      = $16
DSTGH      = $17
DSTCP      = $18
DSTCH      = $19
NXTGP      = $1A
NXTGH      = $1B
NXTCP      = $1C
NXTCH      = $1D
NBRP       = $20
NBRH       = $21
GUNPTR     = $30
GUNPTRH    = $31
PREVGP     = $40
PREVGH     = $41
CURGP      = $42
CURGH      = $43
NROWGP     = $44
NROWGH     = $45

; Entry: packed color 0, CLS, SETPAL slots 1-15 from pal, panel, gun, loop.
* = $0A00
  LDA #ZERO
  STA PACKCOL
  JSR KCLS
  LDX #PAL_FIRST
  LDA #<pal
  STA PALPTR
  LDA #>pal
  STA PALPTRH
palloop:
  JSR KSETPAL
  CLC
  LDA PALPTR
  ADC #RGBA
  STA PALPTR
  LDA PALPTRH
  ADC #ZERO
  STA PALPTRH
  INX
  CPX #NPAL
  BNE palloop
  JSR paint_panel
  LDA #<gun
  STA GUNPTR
  LDA #>gun
  STA GUNPTRH
; Copy (col,row) pairs from gun until GUN_END. Each live cell is O, fg 1.
seed:
  LDY #ZERO
  LDA (GUNPTR),Y
  CMP #GUN_END
  BEQ seeded
  STA CELLX
  INY
  LDA (GUNPTR),Y
  STA CELLY
  JSR set_ptrs
  LDY #ZERO
  LDA live
  STA (DSTGP),Y
  LDA #HEALTH1
  STA (DSTCP),Y
  CLC
  LDA GUNPTR
  ADC #GUN_PAIR
  STA GUNPTR
  LDA GUNPTRH
  ADC #ZERO
  STA GUNPTRH
  JMP seed
seeded:
  JSR push
  LDA #>GLYPH     ; the next page gets the panel and the banner once
  LDX #>NEXTG
  JSR copypage
; One painted generation per BRK. Host Fill/TryFill sets KEYLAT to stop.
frame:
  BRK
  LDA KEYLAT
  BNE done
  JSR step
  LDA #>NEXTG
  LDX #>GLYPH
  JSR copypage
  JSR push
  JMP frame
done:
  RTS

; B3/S23 into NEXTG/NEXTC for rows 1-23, cols 0-49. Neighbors off-board
; (row 0, col 50+, page edges) count as dead. Pointers walk one 80-byte
; glyph row at a time.
step:
  LDA #<GLYPH+80
  STA CURGP
  LDA #>GLYPH+80
  STA CURGH
  LDA #<COLORRAM+80
  STA DSTCP
  LDA #>COLORRAM+80
  STA DSTCH
  LDA #<NEXTG+80
  STA NXTGP
  LDA #>NEXTG+80
  STA NXTGH
  LDA #<NEXTC+80
  STA NXTCP
  LDA #>NEXTC+80
  STA NXTCH
  LDA #LIFE_FIRST
  STA CELLY
rowloop:
  LDA CELLY
  CMP #LIFE_FIRST
  BEQ skip_prev
  SEC
  LDA CURGP
  SBC #COLS
  STA PREVGP
  LDA CURGH
  SBC #ZERO
  STA PREVGH
skip_prev:
  LDA CELLY
  CMP #LIFE_LAST
  BEQ skip_nrow
  CLC
  LDA CURGP
  ADC #COLS
  STA NROWGP
  LDA CURGH
  ADC #ZERO
  STA NROWGH
skip_nrow:
  LDY #ZERO
colloop:
  LDA #ZERO
  STA COLX
  LDA CELLY
  CMP #LIFE_FIRST
  BEQ no_prev
  LDA PREVGP
  STA NBRP
  LDA PREVGH
  STA NBRH
  JSR count_three
no_prev:
  JSR count_sides
  LDA CELLY
  CMP #LIFE_LAST
  BEQ no_nrow
  LDA NROWGP
  STA NBRP
  LDA NROWGH
  STA NBRH
  JSR count_three
no_nrow:
  LDA (CURGP),Y
  CMP live
  BEQ was_live
  LDA COLX
  CMP #BIRTH
  BNE die
  LDA live
  STA (NXTGP),Y
  LDA #HEALTH1
  STA (NXTCP),Y
  JMP nextcell
was_live:
  LDA COLX
  CMP #SURVIVE
  BEQ survive
  CMP #BIRTH
  BNE die
survive:
  LDA (DSTCP),Y
  LSR A
  LSR A
  LSR A
  LSR A
  CLC
  ADC #ONEVAL
  CMP #HEALTH1
  BCC health_ok
  LDA #HEALTHMAX
health_ok:
  ASL A
  ASL A
  ASL A
  ASL A
  STA (NXTCP),Y
  LDA live
  STA (NXTGP),Y
  JMP nextcell
die:
  LDA #SPACE
  STA (NXTGP),Y
  LDA #ZERO
  STA (NXTCP),Y
nextcell:
  INY
  CPY #LIFE_W
  BEQ nextrow
  JMP colloop
nextrow:
  CLC
  LDA CURGP
  ADC #COLS
  STA CURGP
  LDA CURGH
  ADC #ZERO
  STA CURGH
  CLC
  LDA DSTCP
  ADC #COLS
  STA DSTCP
  LDA DSTCH
  ADC #ZERO
  STA DSTCH
  CLC
  LDA NXTGP
  ADC #COLS
  STA NXTGP
  LDA NXTGH
  ADC #ZERO
  STA NXTGH
  CLC
  LDA NXTCP
  ADC #COLS
  STA NXTCP
  LDA NXTCH
  ADC #ZERO
  STA NXTCH
  INC CELLY
  LDA CELLY
  CMP #ROWS
  BEQ step_done
  JMP rowloop
step_done:
  RTS

; Add live cells in (NBRP),Y-1 / Y / Y+1 to COLX. Skips Y-1 at col 0 and
; Y+1 at LIFE_LASTX. Used for the row above and the row below.
count_three:
  CPY #ZERO
  BEQ ct_mid
  DEY
  LDA (NBRP),Y
  INY
  CMP live
  BNE ct_mid
  INC COLX
ct_mid:
  LDA (NBRP),Y
  CMP live
  BNE ct_right
  INC COLX
ct_right:
  CPY #LIFE_LASTX
  BEQ ct_done
  INY
  LDA (NBRP),Y
  DEY
  CMP live
  BNE ct_done
  INC COLX
ct_done:
  RTS

; Add live cells in the current glyph row (CURGP),Y-1 and Y+1 to COLX.
count_sides:
  CPY #ZERO
  BEQ cs_right
  DEY
  LDA (CURGP),Y
  INY
  CMP live
  BNE cs_right
  INC COLX
cs_right:
  CPY #LIFE_LASTX
  BEQ cs_done
  INY
  LDA (CURGP),Y
  DEY
  CMP live
  BNE cs_done
  INC COLX
cs_done:
  RTS

; From CELLX=col, CELLY=row, set the glyph and color pointers at that cell:
; row * 80 + col from the start of each half of the shadow page.
set_ptrs:
  LDA CELLY
  STA MULALO
  LDA #COLS
  STA MULBLO
  LDA #ZERO
  STA MULAHI
  STA MULBHI
  JSR KUMUL
  CLC
  LDA PROD0
  ADC CELLX
  STA DSTGP
  LDA PROD1
  ADC #>GLYPH     ; its low byte is 0
  STA DSTGH
  CLC
  LDA DSTGP
  ADC #<COLORRAM
  STA DSTCP
  LDA DSTGH
  ADC #GLYCOLH
  STA DSTCH
  RTS

; Copy the page at NEXTG over the shadow page, or back (A and X are the high
; bytes of source and destination; both pages start at a low byte of 0). The
; memory manager does it in one step, panel and banner included.
copypage:
  STA MMMAIN+1
  STX MMDST+1
  LDA #ZERO
  STA MMMAIN
  STA MMDST
  LDA #<PAGESZ
  STA MMLEN
  LDA #>PAGESZ
  STA MMLEN+1
  LDA #MMMAINM
  STA MMCMD
  RTS

; Once after CLS: WRAP the rules in columns 52-77 and the banner, fetch the page
; into the shadow, then "|" in column 50.
paint_panel:
  LDA #FGINK
  STA PACKCOL
  LDA #<panel
  STA TXTPTR
  LDA #>panel
  STA TXTPTRH
  LDX #PANELCOL
  LDY #ZERO
  LDA #PANELLST
  JSR KWRAP
  JSR paint_banner
  JSR pull
  LDA #<GLYPH
  STA DSTGP
  LDA #>GLYPH
  STA DSTGH
  LDA #<COLORRAM
  STA NXTCP
  LDA #>COLORRAM
  STA NXTCH
  LDX #ROWS
prow:
  LDY #PIPECOL
  LDA pipe
  STA (DSTGP),Y
  LDA #FGINK
  STA (NXTCP),Y
  CLC
  LDA DSTGP
  ADC #COLS
  STA DSTGP
  LDA DSTGH
  ADC #ZERO
  STA DSTGH
  CLC
  LDA NXTCP
  ADC #COLS
  STA NXTCP
  LDA NXTCH
  ADC #ZERO
  STA NXTCH
  DEX
  BEQ pdone
  JMP prow
pdone:
  RTS

; Center "press any key to exit" on row 0 of the Life region (col 14).
paint_banner:
  LDA #FGINK
  STA PACKCOL
  LDA #<banner
  STA TXTPTR
  LDA #>banner
  STA TXTPTRH
  LDX #BANNERX
  LDY #ZERO
  LDA #BANNERL
  JSR KWRAP
  RTS

; Copy the shadow page to the text bank (push) or back (pull): one
; memory-manager stash or fetch of the glyphs and colors together.
push:
  LDA #MMSTASH
  JMP xfer
pull:
  LDA #MMFETCH
xfer:
  PHA
  LDA #<GLYPH
  STA MMMAIN
  LDA #>GLYPH
  STA MMMAIN+1
  LDA #<TXGLYPH
  STA MMOFF
  LDA #>TXGLYPH
  STA MMOFF+1
  LDA #ONEVAL
  STA MMBANK
  LDA #<PAGESZ
  STA MMLEN
  LDA #>PAGESZ
  STA MMLEN+1
  PLA
  STA MMCMD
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
  .byte 0

; Title, blank line, then ConwayLife.com B3/S23 rules; WRAP at 26 columns.
panel:
  .text "Conway's Game of Life"
  .byte $0A, $0A
  .text "Each cell is alive or dead. Neighbours are the eight adjacent cells. "
  .text "A live cell with fewer than two live neighbours dies (underpopulation). "
  .text "A live cell with more than three live neighbours dies (overpopulation). "
  .text "A live cell with two or three live neighbours lives on. "
  .text "A dead cell with exactly three live neighbours is born."
  .byte $0A, $0A
  .text "The O color shows how long a cell has been alive: dim green for "
  .text "newborns, up to bright yellow after 15 generations. Dead cells stay dark."
  .byte 0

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
