; hello-world.asm — Lorem fill, SCROLL it off, then print Hello, World!
;
; Loads at $0A00. Paints lorem via CHROUT with cycling palettes, scrolls
; the page off, PLOTs Hello, World!, RSCROLLs, then RDKEY.

.include "../include/kernal.asm"

ZERO     = 0
ROWS     = 24
PALEND   = $FF
SPACE    = $20
HELLOX   = 33
HELLOY   = 11
DOWNN    = 12
CYCLEMAX = 7

; Program ZP (kernal CURCOL/CURROW/PACKCOL are in the include).
STRPTR   = $10
STRPTRH  = $11
FGCOL    = $30
BGCOL    = $31
CYCLE    = $32
PALIDX   = $33
COUNT    = $34
FGBASE   = $36

* = $0A00
  LDA #ZERO
  STA CURCOL
  STA CURROW
  LDX #ZERO
; Walk palettes triples until PALEND; each chunk prints lorem.
copy:
  LDA palettes,X
  CMP #PALEND
  BNE copy_ok
  JMP scroll_off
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
  BCS scroll_off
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

; Blank PACKCOL, SCROLL ROWS times, PLOT Hello, World!, RSCROLL, RDKEY.
scroll_off:
  LDA #SPACE
  STA PACKCOL
  BRK
  LDA #ROWS
  STA COUNT
off:
  JSR KSCROLL
  BRK
  DEC COUNT
  BNE off
  LDX #HELLOX
  LDY #HELLOY
  JSR KPLOT
  LDA #<hello
  STA STRPTR
  LDA #>hello
  STA STRPTRH
hello_char:
  LDY #ZERO
  LDA (STRPTR),Y
  BEQ hello_done
  JSR KCHROUT
  INC STRPTR
  BNE hello_char
  INC STRPTRH
  JMP hello_char
hello_done:
  LDA #DOWNN
  STA COUNT
down:
  JSR KRSCROLL
  BRK
  DEC COUNT
  BNE down
  JSR KRDKEY
  RTS

; putc: optional fg cycle when CYCLE is nonzero, then CHROUT.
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

; lorem: filler copy until .byte 0.
lorem:
  .text "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod "
  .text "tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim "
  .text "veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea "
  .text "commodo consequat. Duis aute irure dolor in reprehenderit in voluptate "
  .text "velit esse cillum dolore eu fugiat nulla pariatur."
  .byte 0

; hello: greeting after the page is cleared.
hello:
  .text "Hello, World!"
  .byte 0
