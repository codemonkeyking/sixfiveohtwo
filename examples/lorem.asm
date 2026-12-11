; lorem.asm — fill 80x24 via WRAP with palette triples, then RDKEY.
;
; Loads at $0C00. Palettes are fg, bg, cycle (cycle is unused once WRAP
; prints a whole chunk). Each chunk word-wraps lorem from the current row.

.include "../include/kernal.asm"

ZERO     = 0
ROWS     = 24
PALEND   = $FF
LASTCOL  = 0

FGCOL    = $30
BGCOL    = $31
CYCLE    = $32
PALIDX   = $33

* = $0C00
  LDA #ZERO
  STA CURCOL
  STA CURROW
  LDX #ZERO
; Walk palettes until PALEND; each chunk WRAP-prints lorem from CURROW.
copy:
  LDA palettes,X
  CMP #PALEND
  BNE copy_ok
  JMP finished
copy_ok:
  STA FGCOL
  INX
  LDA palettes,X
  STA BGCOL
  INX
  LDA palettes,X
  STA CYCLE
  INX
  STX PALIDX
  JSR pack_color
  LDA CURROW
  CMP #ROWS
  BCS finished
  LDA #<lorem
  STA TXTPTR
  LDA #>lorem
  STA TXTPTRH
  LDX #ZERO
  LDY CURROW
  LDA #LASTCOL
  JSR KWRAP
  LDX PALIDX
  JMP copy
finished:
  JSR KRDKEY
  RTS

; pack_color: PACKCOL = (FGCOL << 4) | BGCOL.
pack_color:
  LDA FGCOL
  ASL A
  ASL A
  ASL A
  ASL A
  ORA BGCOL
  STA PACKCOL
  RTS

; palettes: fg, bg, cycle-flag triples; PALEND terminator.
palettes:
  .byte 7, 4, 0
  .byte 7, 1, 0
  .byte 8, 0, 1
  .byte 7, 5, 0
  .byte 11, 2, 0
  .byte $FF

; lorem: page filler until .byte 0.
lorem:
  .text "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod "
  .text "tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim "
  .text "veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea "
  .text "commodo consequat. Duis aute irure dolor in reprehenderit in voluptate "
  .text "velit esse cillum dolore eu fugiat nulla pariatur."
  .byte 0
