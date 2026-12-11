; lorem.asm — fill 80x24 via CHROUT with palette triples, then RDKEY.
;
; Loads at $0C00. Palettes are fg, bg, cycle. Cycle only when the cycle
; byte is nonzero.

.include "../include/kernal.asm"

ZERO     = 0
ROWS     = 24
PALEND   = $FF
CYCLEMAX = 7

STRPTR   = $10
STRPTRH  = $11
FGCOL    = $30
BGCOL    = $31
CYCLE    = $32
PALIDX   = $33
FGBASE   = $36

* = $0C00
  LDA #ZERO
  STA CURCOL
  STA CURROW
  LDX #ZERO
; Walk palettes until PALEND; each chunk prints lorem.
copy:
  LDA palettes,X
  CMP #PALEND
  BNE copy_ok
  JMP finished
copy_ok:
  STA FGCOL
  STA FGBASE
  INX
  LDA palettes,X
  STA BGCOL
  INX
  LDA palettes,X
  STA CYCLE
  INX
  STX PALIDX
  JSR pack_color
  LDA #<lorem
  STA STRPTR
  LDA #>lorem
  STA STRPTRH
char:
  LDA CURROW
  CMP #ROWS
  BCS finished
  LDY #ZERO
  LDA (STRPTR),Y
  BEQ next_copy
  JSR putc
  INC STRPTR
  BNE char
  INC STRPTRH
  JMP char
next_copy:
  LDX PALIDX
  JMP copy
finished:
  JSR KRDKEY
  RTS

; putc: optional fg cycle, then CHROUT.
putc:
  PHA
  LDA CYCLE
  BEQ putc_go
  LDA FGCOL
  SEC
  SBC FGBASE
  CMP #CYCLEMAX
  BCC putc_pack
  LDA FGBASE
  STA FGCOL
putc_pack:
  JSR pack_color
  INC FGCOL
putc_go:
  PLA
  JSR KCHROUT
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
  .byte 7, 3, 0
  .byte $FF

; lorem: page filler until .byte 0.
lorem:
  .text "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod "
  .text "tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim "
  .text "veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea "
  .text "commodo consequat. Duis aute irure dolor in reprehenderit in voluptate "
  .text "velit esse cillum dolore eu fugiat nulla pariatur."
  .byte 0
