; splash.asm — the startup screen (ADR 0129), after the first page of the
; status deck: a neon grid under an orange horizon and a glowing title.
;
; `six -root` types "splash" as the shell's first line when it opens a window.
; The page is drawn while every color it uses is still the ground color, and
; then fades in through the palette. A key, or five seconds, ends it, and the
; screen, the bitmap and the palette are left as they were at boot.
;
; The letters are lists of bars. Each is filled three times: grown by 3 pixels
; for the halo, by 1 for the inner glow, and at its own size.

.include "../../include/kernal.asm"

SLGROUND = 16   ; palette slots, 16 of them; the rest stay at their gray
SLRISE   = 17   ; eight bands that get lighter to the bottom of the page
SLGRID   = 25
SLHORIZ  = 26
SLHALO   = 27
SLGLOW   = 28
SLCYAN   = 29
SLSOFT   = 30
SLORANGE = 31
SLEND    = 32
OPAQUE   = $FF
PAGEBANK = 2    ; hires page 1
LISTEND  = $FF
CENTER   = 160  ; the column the rays run to
RAYTOP   = 138  ; the row below the horizon
FULL     = 16   ; steps of the fade
JIFLO    = $9A  ; 17050 cycles, 1/60 s at 1,023,000 Hz
JIFHI    = $42
SHOWN    = 5    ; seconds
SECOND   = 60   ; ticks
CHARW    = 8

LISTP    = $40  ; the list being read, and its high byte
LISTPH   = $41
STEP     = $42  ; of the fade, 0 to FULL
SLOT     = $43
GROW     = $44  ; pixels added around a bar
INK      = $45
LETX     = $46  ; left column of the letter, and its high byte
LETXH    = $47
LETIX    = $48  ; offset in title
RAYIX    = $49  ; offset in rays
DIFF     = $4A  ; a color channel, less the ground's
FACTOR   = $4B
PRODLO   = $4C
PRODHI   = $4D
SAVEDSP  = $4E  ; the stack when the program began, for a key at any depth
TEXTY    = $4F  ; row of the text
BITS     = $50
CHAN     = $51  ; 0 red, 1 green, 2 blue

* = $0A00
splash:
  TSX
  STX SAVEDSP
  LDA #0
  STA KEYLAT
  JSR colors      ; step 0: every slot is the ground
  LDA #PAGEBANK
  STA BANKSEL
  STA PAGE1SW
  JSR ground
  JSR KGRAPH
  LDA #<scene
  LDX #>scene
  JSR bars
  JSR grid
  LDA #<tags
  LDX #>tags
  JSR bars
  JSR letters
  JSR words

  LDA #JIFLO
  STA TMRPER
  LDA #JIFHI
  STA TMRPERH
  LDA #TMRRUN
  STA TMRCTL
fade:
  JSR tick
  JSR tick
  INC STEP
  JSR colors
  LDA STEP
  CMP #FULL
  BNE fade
  LDA #SHOWN
  STA STEP
sp_sec:
  LDA #SECOND
  STA SLOT
sp_tick:
  JSR tick
  DEC SLOT
  BNE sp_tick
  DEC STEP
  BNE sp_sec

; The end, also for a key: back to the text page and the colors of the boot.
finish:
  LDX SAVEDSP
  TXS
  LDA #0
  STA TMRCTL
  JSR KTEXT
  JSR KBCLS
  JSR first
gray:
  STA rgba
  STA rgba+1
  STA rgba+2
  TAX
  JSR KSETPAL
  INC SLOT
  LDA SLOT
  CMP #SLEND
  BNE gray
  JSR KCLS
  LDA #0
  STA KEYLAT      ; the key is not for the shell
  RTS

; Sleep until the next 1/60 s, then look for a key.
tick:
  STA TMRHALT
  STA TMRSTAT
; Show the page and latch a key. One ends the program from any depth.
look:
  BRK
  LDA KEYLAT
  BMI finish
  RTS

; Point PALPTR at rgba and return the first slot in A and SLOT.
first:
  LDA #<rgba
  STA PALPTR
  LDA #>rgba
  STA PALPTRH
  LDA #SLGROUND
  STA SLOT
  RTS

; Set each slot to the ground plus STEP/16 of the way to its own color.
colors:
  JSR first
  LDY #0
co_slot:
  LDX #0
co_chan:
  STX CHAN
  SEC
  LDA hues,Y
  SBC hues,X
  STA DIFF
  LDA STEP
  ASL A
  ASL A
  ASL A
  STA FACTOR      ; its 5 bits, from the top
  LDA #5
  STA BITS
  LDA #0
  STA PRODLO
  STA PRODHI
co_bit:
  ASL PRODLO
  ROL PRODHI
  ASL FACTOR
  BCC co_next
  CLC
  LDA PRODLO
  ADC DIFF
  STA PRODLO
  BCC co_next
  INC PRODHI
co_next:
  DEC BITS
  BNE co_bit
  LDX #4
co_div:
  LSR PRODHI
  ROR PRODLO
  DEX
  BNE co_div
  LDX CHAN
  LDA PRODLO
  CLC
  ADC hues,X
  STA rgba,X
  INY
  INX
  CPX #3
  BNE co_chan
  TYA
  PHA
  LDX SLOT
  JSR KSETPAL
  PLA
  TAY
  INC SLOT
  LDA SLOT
  CMP #SLEND
  BNE co_slot
  RTS

; The whole page in the ground color.
ground:
  LDA #0
  STA BITX
  STA BITXH
  LDA #<319
  STA LINEX1
  LDA #>319
  STA LINEX1H
  LDA #199
  STA LINEY1
  LDY #0
  LDA #SLGROUND
  JMP KFRECT

; Fill the bars of the list at A (low) and X: left, right (2 bytes), top,
; bottom, slot.
bars:
  STA LISTP
  STX LISTPH
ba_next:
  LDY #0
  LDA (LISTP),Y
  CMP #LISTEND
  BEQ ba_done
  STA BITX
  STY BITXH
  INY
  LDA (LISTP),Y
  STA LINEX1
  INY
  LDA (LISTP),Y
  STA LINEX1H
  INY
  LDA (LISTP),Y
  TAX
  INY
  LDA (LISTP),Y
  STA LINEY1
  INY
  LDA (LISTP),Y
  PHA
  TXA
  TAY
  PLA
  JSR KFRECT
  LDA #6
  JSR skip
  JMP ba_next
ba_done:
  JMP look

; Move LISTP on by A bytes.
skip:
  CLC
  ADC LISTP
  STA LISTP
  BCC sk_done
  INC LISTPH
sk_done:
  RTS

; The rays, each with its mirror image.
grid:
  LDX #0
gr_next:
  STX RAYIX
  LDA rays,X
  CMP #LISTEND
  BEQ gr_done
  CLC
  ADC #CENTER
  STA BITX
  LDA #0
  ADC #0
  STA BITXH
  CLC
  LDA rays+1,X
  ADC #CENTER
  STA LINEX1
  LDA #0
  ADC #0
  STA LINEX1H
  JSR ray
  LDX RAYIX
  SEC
  LDA #CENTER
  SBC rays,X
  STA BITX
  SEC
  LDA #CENTER
  SBC rays+1,X
  STA LINEX1
  LDA #0
  STA BITXH
  STA LINEX1H
  JSR ray
  CLC
  LDA RAYIX
  ADC #3
  TAX
  BNE gr_next
gr_done:
  RTS
ray:
  LDA rays+2,X
  STA LINEY1
  LDY #RAYTOP
  LDA #SLGRID
  JSR KLINE
  JMP look

; The title: halo, inner glow, letters.
letters:
  LDX #2
le_pass:
  STX STEP
  LDA grows,X
  STA GROW
  LDA inks,X
  STA INK
  LDX #0
le_next:
  STX LETIX
  LDA title,X
  STA LETX
  LDA title+1,X
  STA LETXH
  LDA title+2,X
  STA LISTP
  LDA title+3,X
  STA LISTPH
  BEQ le_done
  JSR letter
  JSR look
  CLC
  LDA LETIX
  ADC #4
  TAX
  BNE le_next
le_done:
  LDX STEP
  DEX
  BPL le_pass
  LDA #0
  STA STEP
  RTS

; The bars at LISTP, grown on every side by GROW, in INK.
letter:
  LDY #0
  LDA (LISTP),Y
  CMP #LISTEND
  BEQ lt_done
  CLC
  ADC LETX
  STA BITX
  TYA
  ADC LETXH
  STA BITXH
  SEC
  LDA BITX
  SBC GROW
  STA BITX
  BCS lt_top
  DEC BITXH
lt_top:
  INY
  SEC
  LDA (LISTP),Y
  SBC GROW
  TAX
  INY
  CLC
  LDA (LISTP),Y
  ADC GROW        ; at most 35
  ADC LETX
  STA LINEX1
  LDA #0
  ADC LETXH
  STA LINEX1H
  INY
  CLC
  LDA (LISTP),Y
  ADC GROW
  STA LINEY1
  TXA
  TAY
  LDA INK
  JSR KFRECT
  LDA #4
  JSR skip
  JMP letter
lt_done:
  RTS

; Every text: left, row, slot, characters, 0.
words:
  LDA #0
  STA HCHFLAG
  LDA #<texts
  STA LISTP
  LDA #>texts
  STA LISTPH
wo_next:
  LDY #0
  LDA (LISTP),Y
  CMP #LISTEND
  BEQ wo_done
  STA BITX
  STY BITXH
  INY
  LDA (LISTP),Y
  STA TEXTY
  INY
  LDA (LISTP),Y
  STA HCHINK
  LDA #3
  JSR skip
wo_char:
  LDY #0
  LDA (LISTP),Y
  BEQ wo_end
  LDY TEXTY
  JSR KHCHAR
  CLC
  LDA BITX
  ADC #CHARW
  STA BITX
  BCC wo_step
  INC BITXH
wo_step:
  LDA #1
  JSR skip
  JMP wo_char
wo_end:
  LDA #1
  JSR skip
  JSR look
  JMP wo_next
wo_done:
  RTS

; What KSETPAL copies.
rgba:
  .byte 0, 0, 0, OPAQUE

; Red, green and blue of slots SLGROUND on, mixed with the ground where the
; slide has a color that is not opaque.
hues:
  .byte $06, $0A, $13 ; SLGROUND
  .byte $06, $0C, $15 ; the rise to the bottom of the page
  .byte $07, $11, $1A
  .byte $08, $15, $1E
  .byte $09, $19, $23
  .byte $09, $1E, $27
  .byte $0A, $22, $2C
  .byte $0B, $27, $30
  .byte $0C, $2B, $34
  .byte $11, $48, $51 ; SLGRID
  .byte $CD, $7D, $34 ; SLHORIZ
  .byte $0D, $32, $3B ; SLHALO
  .byte $17, $6D, $77 ; SLGLOW
  .byte $2C, $E6, $F2 ; SLCYAN
  .byte $9D, $B5, $C2 ; SLSOFT
  .byte $FF, $9A, $3C ; SLORANGE

; By pass, the last first.
grows:
  .byte 0, 1, 3
inks:
  .byte SLCYAN, SLGLOW, SLHALO

; Bars: left, right low and high, top, bottom, slot.
scene:
  .byte 0, <319, >319, 124, 133, SLRISE+0
  .byte 0, <319, >319, 134, 142, SLRISE+1
  .byte 0, <319, >319, 143, 151, SLRISE+2
  .byte 0, <319, >319, 152, 161, SLRISE+3
  .byte 0, <319, >319, 162, 171, SLRISE+4
  .byte 0, <319, >319, 172, 180, SLRISE+5
  .byte 0, <319, >319, 181, 189, SLRISE+6
  .byte 0, <319, >319, 190, 199, SLRISE+7
  .byte 0, <319, >319, 140, 140, SLGRID
  .byte 0, <319, >319, 144, 144, SLGRID
  .byte 0, <319, >319, 151, 151, SLGRID
  .byte 0, <319, >319, 159, 159, SLGRID
  .byte 0, <319, >319, 171, 171, SLGRID
  .byte 0, <319, >319, 188, 188, SLGRID
  .byte 0, <319, >319, 137, 137, SLHORIZ
  .byte LISTEND
tags:
  .byte 16, <71, >71, 177, 188, SLCYAN
  .byte 78, <141, >141, 177, 188, SLCYAN
  .byte 148, <171, >171, 177, 188, SLCYAN
  .byte 178, <233, >233, 177, 188, SLCYAN
  .byte 240, <303, >303, 177, 188, SLORANGE
  .byte LISTEND

texts:
  .byte 40, 14, SLCYAN
  .text "64 KB - 320 X 200 - 256 COLORS"
  .byte 0
  .byte 12, 88, SLSOFT
  .text "An NMOS 6502 simulator in Rust with a"
  .byte 0
  .byte 24, 100, SLSOFT
  .text "kernal, a hex monitor, a vi editor"
  .byte 0
  .byte 28, 112, SLSOFT
  .text "and a small OS, all in 6502 code."
  .byte 0
  .byte 20, 179, SLGROUND
  .text "kernal"
  .byte 0
  .byte 82, 179, SLGROUND
  .text "monitor"
  .byte 0
  .byte 152, 179, SLGROUND
  .text "vi"
  .byte 0
  .byte 182, 179, SLGROUND
  .text "mini-C"
  .byte 0
  .byte 244, 179, SLGROUND
  .text "mini OS"
  .byte 0
  .byte LISTEND

; The title: each letter's left column and its strokes.
title:
  .byte <17, >17, <let_s, >let_s
  .byte <45, >45, <let_i, >let_i
  .byte <53, >53, <let_x, >let_x
  .byte <81, >81, <let_f, >let_f
  .byte <102, >102, <let_i, >let_i
  .byte <110, >110, <let_v, >let_v
  .byte <138, >138, <let_e, >let_e
  .byte <166, >166, <let_o, >let_o
  .byte <194, >194, <let_h, >let_h
  .byte <222, >222, <let_t, >let_t
  .byte <243, >243, <let_w, >let_w
  .byte <279, >279, <let_o, >let_o
  .byte 0, 0, 0, 0

; The strokes of a letter: left, top, right and bottom, with columns from its
; own left and rows of the page. x and v are stacks of short bars.
let_s:
  .byte 2, 48, 23, 48
  .byte 1, 49, 23, 51
  .byte 0, 50, 3, 58
  .byte 1, 57, 22, 60
  .byte 20, 59, 23, 67
  .byte 0, 66, 22, 68
  .byte 0, 69, 21, 69
  .byte LISTEND
let_i:
  .byte 0, 41, 3, 44
  .byte 0, 48, 3, 69
  .byte LISTEND
let_x:
  .byte 0, 48, 4, 48
  .byte 1, 49, 5, 49
  .byte 2, 50, 6, 50
  .byte 3, 51, 7, 51
  .byte 4, 52, 8, 52
  .byte 5, 53, 9, 54
  .byte 6, 55, 10, 55
  .byte 7, 56, 11, 56
  .byte 8, 57, 12, 57
  .byte 9, 58, 13, 58
  .byte 10, 59, 14, 59
  .byte 11, 60, 15, 60
  .byte 12, 61, 16, 61
  .byte 13, 62, 17, 62
  .byte 14, 63, 18, 64
  .byte 15, 65, 19, 65
  .byte 16, 66, 20, 66
  .byte 17, 67, 21, 67
  .byte 18, 68, 22, 68
  .byte 19, 69, 23, 69
  .byte 19, 48, 23, 48
  .byte 18, 49, 22, 49
  .byte 17, 50, 21, 50
  .byte 16, 51, 20, 51
  .byte 15, 52, 19, 52
  .byte 14, 53, 18, 54
  .byte 13, 55, 17, 55
  .byte 12, 56, 16, 56
  .byte 11, 57, 15, 57
  .byte 10, 58, 14, 58
  .byte 9, 59, 13, 59
  .byte 8, 60, 12, 60
  .byte 7, 61, 11, 61
  .byte 6, 62, 10, 62
  .byte 5, 63, 9, 64
  .byte 4, 65, 8, 65
  .byte 3, 66, 7, 66
  .byte 2, 67, 6, 67
  .byte 1, 68, 5, 68
  .byte 0, 69, 4, 69
  .byte LISTEND
let_f:
  .byte 2, 40, 16, 40
  .byte 1, 41, 16, 43
  .byte 0, 42, 3, 69
  .byte 0, 48, 14, 51
  .byte LISTEND
let_v:
  .byte 0, 48, 4, 49
  .byte 1, 50, 5, 51
  .byte 2, 52, 6, 53
  .byte 3, 54, 7, 55
  .byte 4, 56, 8, 57
  .byte 5, 58, 9, 60
  .byte 6, 61, 10, 62
  .byte 7, 63, 11, 64
  .byte 8, 65, 12, 66
  .byte 9, 67, 13, 68
  .byte 10, 69, 14, 69
  .byte 19, 48, 23, 49
  .byte 18, 50, 22, 51
  .byte 17, 52, 21, 53
  .byte 16, 54, 20, 55
  .byte 15, 56, 19, 57
  .byte 14, 58, 18, 60
  .byte 13, 61, 17, 62
  .byte 12, 63, 16, 64
  .byte 11, 65, 15, 66
  .byte 10, 67, 14, 68
  .byte 9, 69, 13, 69
  .byte LISTEND
let_e:
  .byte 2, 48, 21, 48
  .byte 1, 49, 22, 51
  .byte 0, 50, 3, 67
  .byte 20, 50, 23, 60
  .byte 0, 57, 23, 60
  .byte 1, 66, 23, 68
  .byte 2, 69, 23, 69
  .byte LISTEND
let_o:
  .byte 2, 48, 21, 48
  .byte 1, 49, 22, 51
  .byte 0, 50, 3, 67
  .byte 20, 50, 23, 67
  .byte 1, 66, 22, 68
  .byte 2, 69, 21, 69
  .byte LISTEND
let_h:
  .byte 0, 40, 3, 69
  .byte 0, 48, 21, 48
  .byte 0, 49, 22, 51
  .byte 20, 50, 23, 69
  .byte LISTEND
let_t:
  .byte 0, 42, 3, 67
  .byte 0, 48, 14, 51
  .byte 1, 66, 16, 68
  .byte 2, 69, 16, 69
  .byte LISTEND
let_w:
  .byte 0, 48, 3, 67
  .byte 14, 48, 17, 69
  .byte 28, 48, 31, 67
  .byte 1, 66, 30, 68
  .byte 2, 69, 29, 69
  .byte LISTEND

; The rays right of column 160: columns from it at the horizon and at the end,
; and the last row. Those that leave the page end at its edge.
rays:
  .byte 0, 0, 199
  .byte 10, 40, 199
  .byte 21, 79, 199
  .byte 31, 119, 199
  .byte 41, 158, 199
  .byte 51, 159, 183
  .byte 62, 157, 171
  .byte 72, 159, 164
  .byte 82, 159, 158
  .byte 92, 157, 153
  .byte 103, 155, 149
  .byte 113, 155, 146
  .byte 123, 158, 144
  .byte 133, 158, 142
  .byte 144, 157, 140
  .byte LISTEND
