; shapes.asm — every hires shape, filled above and outlined below.
;
; GRAPH and BCLS, then two passes over the same tables: ovals (a disk, an
; ellipse, and a disk that the right edge cuts off), rectangles (a square and
; a tall one) and a five-pointed star. The first pass fills them with FOVAL,
; FRECT and FPOLY. The second draws OVAL, RECT and POLY outlines 100 rows
; lower. The filled star has a hole: its sides cross, and the middle is
; outside by the even-odd rule. RDKEY waits for a key, then TEXT.

.include "../include/kernal.asm"

ZERO    = 0
ONEVAL  = 1
LOWER   = 100   ; rows from the filled shapes to the outlines
OVALSZ  = 6     ; bytes for each oval
OVALEND = 18    ; three of them
RECTSZ  = 7     ; bytes for each rectangle
RECTEND = 14    ; two of them
STARPTS = 5
STARCOL = 7
STARWRK = $3000 ; FPOLY's work area, 16 bytes a point

PASS    = $40   ; 0 fills, 1 outlines
YOFF    = $41   ; rows added to every shape
TABIX   = $42   ; offset in the table being drawn

* = $0A00
  JSR KGRAPH
  JSR KBCLS
  LDA #ZERO
  STA PASS
  STA YOFF
  JSR ovals
  JSR rects
  JSR stars
  LDA #ONEVAL
  STA PASS
  LDA #LOWER
  STA YOFF
  JSR ovals
  JSR rects
  JSR stars
  JSR KRDKEY
  JMP KTEXT

ovals:
  LDX #ZERO
ovnext:
  STX TABIX
  LDA ovtab,X
  STA BITX
  LDA ovtab+1,X
  STA BITXH
  CLC
  LDA ovtab+2,X
  ADC YOFF
  TAY
  LDA ovtab+3,X
  STA OVALRX
  LDA ovtab+4,X
  STA OVALRY
  LDA ovtab+5,X
  LDX PASS
  BNE ovline
  JSR KFOVAL
  JMP ovstep
ovline:
  JSR KOVAL
ovstep:
  CLC
  LDA TABIX
  ADC #OVALSZ
  TAX
  CPX #OVALEND
  BNE ovnext
  RTS

rects:
  LDX #ZERO
rcnext:
  STX TABIX
  LDA rctab,X
  STA BITX
  LDA rctab+1,X
  STA BITXH
  CLC
  LDA rctab+2,X
  ADC YOFF
  TAY
  LDA rctab+3,X
  STA LINEX1
  LDA rctab+4,X
  STA LINEX1H
  CLC
  LDA rctab+5,X
  ADC YOFF
  STA LINEY1
  LDA rctab+6,X
  LDX PASS
  BNE rcline
  JSR KFRECT
  JMP rcstep
rcline:
  JSR KRECT
rcstep:
  CLC
  LDA TABIX
  ADC #RECTSZ
  TAX
  CPX #RECTEND
  BNE rcnext
  RTS

; The outlined star has its own points, since a table holds the rows.
stars:
  LDA PASS
  BNE stline
  LDA #<sttop
  STA POLYPTR
  LDA #>sttop
  STA POLYPTRH
  LDA #<STARWRK
  STA POLYWRK
  LDA #>STARWRK
  STA POLYWRKH
  LDY #STARPTS
  LDA #STARCOL
  JMP KFPOLY
stline:
  LDA #<stlow
  STA POLYPTR
  LDA #>stlow
  STA POLYPTRH
  LDY #STARPTS
  LDA #STARCOL
  JMP KPOLY

; Center X (low, high) and row, radii across and down, color.
ovtab:
  .byte 35, 0, 50, 28, 28, 1
  .byte 105, 0, 50, 32, 18, 2
  .byte $3F, 1, 50, 26, 26, 11
; Corner X (low, high) and row, the other corner's, color.
rctab:
  .byte 145, 0, 25, 195, 0, 75, 3
  .byte 205, 0, 10, 230, 0, 90, 8
; Points: X (low, high), then Y (low, high). Each side skips a point of the
; star, so the five sides cross.
sttop:
  .byte $09, 1, 25, 0   ; 265, 25
  .byte $18, 1, 70, 0   ; 280, 70
  .byte $F1, 0, 42, 0   ; 241, 42
  .byte $21, 1, 42, 0   ; 289, 42
  .byte $FA, 0, 70, 0   ; 250, 70
stlow:
  .byte $09, 1, 125, 0
  .byte $18, 1, 170, 0
  .byte $F1, 0, 142, 0
  .byte $21, 1, 142, 0
  .byte $FA, 0, 170, 0
