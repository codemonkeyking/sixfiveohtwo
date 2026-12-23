; PRINT $E400 PRINTN $E403 MCOPY $E406 MFILL $E409 (block entries, ADR 0116).
; TEXT $FFC0 GRAPH $FFC3 BCLS $FFC6 HPLOT $FFC9 HLINE $FFCC WRAP $FFCF CHROUT $FFD2
; RSCROLL $FFD5 SETCOL $FFD8 GETCOL $FFDB SETPAL $FFDE GETPAL $FFE1 RND $FFE4
; COUT $FDED CLS $FFE7 SCROLL $FFEA PLOT $FFED UMUL $FFB0 SMUL $FFB3 UDIV $FFB6
; SDIV $FFB9 USQRT $FFBC FOVAL $FF00 RDKEY $FD0C BCOPY $FFF0 HCHAR $FFF3 (body $EF00) LINE $FFF6 (body $EE00) WAIT $FCA8.

* = $F800
; The text page lives in aux bank 1 (ADR 0067): glyphs at offset $0400,
; colors at $0B80, palette at $1300. The kernal reaches it only through the
; memory manager at $0880, so it never changes RAMRD, RAMWRT, PAGE2, or
; BANKSEL.
MMMAIN = $0880
MMOFF  = $0882
MMBANK = $0884
MMLEN  = $0885
MMCMD  = $0887
MMFILL = $0888
MMDST  = $0889
MMDBANK = $088B
; Rectangles (ADR 0116).
MMROWS = $0860
MMKEY  = $0865
BANKSEL = $0870
; Standard-I/O port (ADR 0068): bit 7 of STDSTAT routes CHROUT/COUT to
; STDPUT, bit 6 routes RDKEY to STDGET.
STDSTAT = $08A0
STDPUT  = $08A1
STDGET  = $08A2

chrout:
  BIT STDSTAT
  BPL chrout_scr
  STA STDPUT
  RTS
; CHROUT keeps X and Y.
chrout_scr:
  STA $02
  STX $03
  LDX $25
  CPX #24
  BCS chrout_sc
chrout_go:
  CLC
  LDA rowlo,X
  ADC $24
  STA MMOFF
  LDA rowhi,X
  ADC #0
  STA MMOFF+1
  LDA #1
  STA MMBANK
  STA MMLEN
  LDX #$02
  STX MMMAIN
  LDA #0
  STA MMLEN+1
  STA MMMAIN+1
  STA MMCMD
  LDX #$26
  STX MMMAIN
  CLC
  LDA MMOFF
  ADC #$80
  STA MMOFF
  LDA MMOFF+1
  ADC #$07
  STA MMOFF+1
  LDA #0
  STA MMCMD
  LDX $03
  INC $24
  LDA $24
  CMP #80
  BCC chrout_out
  LDA #0
  STA $24
  INC $25
chrout_out:
  RTS
chrout_sc:
  JSR scroll
  LDX #23
  STX $25
  BNE chrout_go

; Text bank offset of each row's first glyph. The colors are $0780 further.
rowlo:
  .byte $00, $50, $A0, $F0, $40, $90, $E0, $30
  .byte $80, $D0, $20, $70, $C0, $10, $60, $B0
  .byte $00, $50, $A0, $F0, $40, $90, $E0, $30
rowhi:
  .byte $04, $04, $04, $04, $05, $05, $05, $06
  .byte $06, $06, $07, $07, $07, $08, $08, $08
  .byte $09, $09, $09, $09, $0A, $0A, $0A, $0B

; mmop runs the 7-byte table entry at mmtab+X in bank 1: offset (2), length
; (2), destination (2), command. The caller sets MMFILL for a fill. X ends
; at the next entry.
mmop:
  LDA #1
  STA MMBANK
  LDA mmtab,X
  STA MMOFF
  LDA mmtab+1,X
  STA MMOFF+1
  LDA mmtab+2,X
  STA MMLEN
  LDA mmtab+3,X
  STA MMLEN+1
  LDA mmtab+4,X
  STA MMDST
  LDA mmtab+5,X
  STA MMDST+1
  LDA mmtab+6,X
  STA MMCMD
  TXA
  CLC
  ADC #7
  TAX
  RTS

; mmrows runs two moves (glyphs, colors) then fills a row's glyphs with
; spaces and its colors with $26, from table entry X.
mmrows:
  JSR mmop
  JSR mmop
mmfill2:
  LDA #$20
  STA MMFILL
  JSR mmop
  LDA $26
  STA MMFILL
  JMP mmop

; SCROLL, RSCROLL, and CLS keep X.
scroll:
  TXA
  PHA
  LDX #0
  JSR mmrows
  PLA
  TAX
  RTS

rscroll:
  TXA
  PHA
  LDX #28
  JSR mmrows
  PLA
  TAX
  RTS

cls:
  TXA
  PHA
  LDA #0
  STA $24
  STA $25
  LDX #56
  JSR mmfill2
  PLA
  TAX
  RTS

mmtab:
  .byte $50, $04, $30, $07, $00, $04, $03
  .byte $D0, $0B, $30, $07, $80, $0B, $03
  .byte $30, $0B, $50, $00, $00, $00, $02
  .byte $B0, $12, $50, $00, $00, $00, $02
  .byte $00, $04, $30, $07, $50, $04, $03
  .byte $80, $0B, $30, $07, $D0, $0B, $03
  .byte $00, $04, $50, $00, $00, $00, $02
  .byte $80, $0B, $50, $00, $00, $00, $02
  .byte $00, $04, $80, $07, $00, $00, $02
  .byte $80, $0B, $80, $07, $00, $00, $02

plot:
  CPX #80
  BCS plot_out
  CPY #24
  BCS plot_out
  STX $24
  STY $25
plot_out:
  RTS

setcol:
  STA $26
  RTS

getcol:
  LDA $26
  RTS

; SETPAL stashes, GETPAL fetches, 4 bytes between ($0A) and palette slot X.
setpal:
  LDA #0
  BEQ palop
getpal:
  LDA #1
palop:
  PHA
  TXA
  STA $08
  LDA #0
  STA $09
  ASL $08
  ROL $09
  ASL $08
  ROL $09
  LDA $08
  STA MMOFF
  CLC
  LDA $09
  ADC #$13
  STA MMOFF+1
  LDA $0A
  STA MMMAIN
  LDA $0B
  STA MMMAIN+1
  LDA #1
  STA MMBANK
  LDA #4
  STA MMLEN
  LDA #0
  STA MMLEN+1
  PLA
  STA MMCMD
  RTS

rnd:
  LDA $0C
  ORA $0D
  BNE rnd_xs
  INC $0C
rnd_xs:
  LDA $0C
  STA $08
  LDA $0D
  STA $09
  LDY #7
rnd_l7:
  ASL $08
  ROL $09
  DEY
  BNE rnd_l7
  LDA $0C
  EOR $08
  STA $0C
  LDA $0D
  EOR $09
  STA $0D
  LDA $0C
  STA $08
  LDA $0D
  STA $09
  LDY #9
rnd_r9:
  LSR $09
  ROR $08
  DEY
  BNE rnd_r9
  LDA $0C
  EOR $08
  STA $0C
  LDA $0D
  EOR $09
  STA $0D
  LDA $0C
  EOR $0D
  STA $0D
  LDA $0C
  RTS

; WRAP: NUL string at $0E/$0F. X start col, Y start row, A last col (0 => 79).
wrap:
  CMP #0
  BNE wrap_have
  LDA #79
wrap_have:
  STA $11
  STX $10
  CMP $10
  BCC wrap_out
  JSR plot
wrap_next:
  LDY #0
  LDA ($0E),Y
  BEQ wrap_out
  CMP #$0A
  BEQ wrap_lf
  CMP #$20
  BEQ wrap_sp
  JSR wrap_need
  LDA $25
  CMP #24
  BEQ wrap_rts
  JMP wrap_put
wrap_lf:
  JSR wrap_cr
  LDA $25
  CMP #24
  BEQ wrap_rts
  JSR wrap_adv
  JMP wrap_next
wrap_sp:
  LDA $24
  CMP $11
  BEQ wrap_sp1
  BCC wrap_sp1
  JSR wrap_cr
  LDA $25
  CMP #24
  BEQ wrap_rts
  JSR wrap_adv
  JMP wrap_next
wrap_sp1:
  LDA #$20
  JSR chrout
  JSR wrap_fix
  JSR wrap_adv
  JMP wrap_next
wrap_out:
  LDA $24
  CMP $10
  BEQ wrap_rts
  JSR wrap_cr
wrap_rts:
  RTS

wrap_need:
  JSR wrap_len
  LDA $24
  CMP $11
  BEQ wrap_nc
  BCC wrap_nc
  JMP wrap_need1
wrap_nc:
  LDA $11
  SEC
  SBC $24
  CLC
  ADC #1
  CMP $08
  BCS wrap_needr
wrap_need1:
  LDA $24
  CMP $10
  BEQ wrap_needr
  JSR wrap_cr
wrap_needr:
  RTS


; Write the word at $0E/$0F, $08 characters long, in runs that end at the last
; column or column 79. A space that follows it and fits goes with it ($03 = 1).
wrap_put:
  LDA $08
  BEQ wrap_next
  LDA $24
  CMP $11
  BEQ wrap_p1
  BCC wrap_p1
  JSR wrap_cr
wrap_p1:
  LDA $25
  CMP #24
  BEQ wrap_putr
  JSR room
  LDA $11
  SEC
  SBC $24
  CLC
  ADC #1
  BEQ wrap_p2
  CMP $02
  BCS wrap_p2
  STA $02
wrap_p2:
  LDY $08
  CPY $02
  BCS wrap_p3
  LDA ($0E),Y
  CMP #$20
  BNE wrap_p4
  INY
  BNE wrap_p4
wrap_p3:
  LDY $02
wrap_p4:
  STY $02
  LDX #0
  SEC
  LDA $08
  SBC $02
  BCS wrap_p5
  LDA #0
  INX
wrap_p5:
  STA $08
  STX $03
  JSR putrun
  LDA $03
  BNE wrap_word
  LDA $25
  CMP #24
  BEQ wrap_putr
  JSR wrap_fix
  LDA $08
  BNE wrap_put
  JSR wrap_len
  JMP wrap_put
wrap_putr:
  RTS
wrap_word:
  JSR wrap_fix
  JMP wrap_next

; $08 = characters up to the next space, line feed or NUL, 255 at most.
wrap_len:
  LDY #0
wrap_len1:
  LDA ($0E),Y
  BEQ wrap_lenr
  CMP #$0A
  BEQ wrap_lenr
  CMP #$20
  BEQ wrap_lenr
  INY
  BNE wrap_len1
  DEY
wrap_lenr:
  STY $08
  RTS

wrap_adv:
  INC $0E
  BNE wrap_advr
  INC $0F
wrap_advr:
  RTS

wrap_cr:
  LDA $25
  CMP #23
  BCC wrap_crgo
  LDA #24
  STA $25
  RTS
wrap_crgo:
  INC $25
  LDA $10
  STA $24
  RTS

wrap_fix:
  LDA $24
  CMP $10
  BCS wrap_fixr
  LDA $10
  STA $24
wrap_fixr:
  RTS

textm:
  LDA #0
  STA $28
  RTS

graph:
  LDA #1
  STA $28
  RTS

; The hires pages are aux banks 2 and 3 (ADR 0067). BCLS, HPLOT, and HLINE
; draw into the bank BANKSEL names through the memory manager, so they
; leave RAMRD, RAMWRT, PAGE2, and BANKSEL alone.
mmdraw:
  LDA BANKSEL
  AND #3
  STA MMBANK
  RTS

bcls:
  JSR mmdraw
  LDA #0
  STA MMFILL
  STA MMOFF
  STA MMOFF+1
  STA MMLEN
  LDA #$FA
  STA MMLEN+1
  LDA #2
  STA MMCMD
  RTS

; BCOPY: copy the hires bank BANKSEL names (2 or 3) over the other one
; with one memory-manager copy; any other BANKSEL does nothing. The copy is
; bank 2 <-> bank 3, so the destination is the source with bit 0 flipped.
bcopy:
  LDA BANKSEL
  AND #3
  CMP #2
  BCC bcopy_rts
  STA MMBANK
  EOR #1
  STA MMDBANK
  LDA #0
  STA MMOFF
  STA MMOFF+1
  STA MMDST
  STA MMDST+1
  STA MMLEN
  LDA #$FA
  STA MMLEN+1
  LDA #4
  STA MMCMD
bcopy_rts:
  RTS

hplot:
  STA $00
  STY $01
  JSR bitaddr
  BCS hplot_rts
  JSR mmdraw
  LDA #0
  STA MMMAIN
  STA MMMAIN+1
  STA MMLEN+1
  LDA #1
  STA MMLEN
  LDA $02
  STA MMOFF
  LDA $03
  STA MMOFF+1
  LDA #0
  STA MMCMD
  LDA $00
hplot_rts:
  RTS

; $01 = Y, $12/$13 = X. C=0 and $02/$03 = Y*320+X, or C=1 invalid.
bitaddr:
  LDA $13
  BNE bit_xhi
  JMP bit_y
bit_xhi:
  CMP #2
  BCC bit_x1
  SEC
  RTS
bit_x1:
  LDA $12
  CMP #$40
  BCC bit_y
  SEC
  RTS
bit_y:
  LDA $01
  CMP #200
  BCC bit_mul
  SEC
  RTS
bit_mul:
  LDA #0
  STA $02
  LDA $01
  STA $03
  LDA $01
  STA $04
  LDA #0
  STA $05
  ASL $04
  ROL $05
  ASL $04
  ROL $05
  ASL $04
  ROL $05
  ASL $04
  ROL $05
  ASL $04
  ROL $05
  ASL $04
  ROL $05
  CLC
  LDA $02
  ADC $04
  STA $02
  LDA $03
  ADC $05
  STA $03
  CLC
  LDA $02
  ADC $12
  STA $02
  LDA $03
  ADC $13
  STA $03
  LDA $03
  CMP #$FA
  BCC bit_ok
  SEC
  RTS
bit_ok:
  CLC
  RTS

* = $FD79
; COUT $FDED: CR ($0D) goes to column 0 of the next row, scrolling on the
; bottom row; BS ($08) moves back one cell, to column 79 of the row above
; at column 0; TAB ($09) writes spaces up to the next multiple-of-4 column
; (1 to 4). All keep A. Any other byte goes to CHROUT as a glyph.
cout:
  BIT STDSTAT
  BPL cout_scrn
  STA STDPUT
  RTS
cout_scrn:
  CMP #$0D
  BEQ cout_cr
  CMP #$08
  BEQ cout_bs
  CMP #$09
  BEQ cout_tab
  JMP chrout
cout_tab:
  PHA
cout_tl:
  LDA #$20
  JSR chrout
  LDA $24
  AND #3
  BNE cout_tl
  PLA
  RTS
cout_cr:
  PHA
  LDA #0
  STA $24
  LDA $25
  CMP #23
  BCS cout_scr
  INC $25
  PLA
  RTS
cout_scr:
  JSR scroll
  LDA #23
  STA $25
  PLA
  RTS
cout_bs:
  PHA
  LDA $24
  BEQ cout_up
  DEC $24
  PLA
  RTS
cout_up:
  LDA $25
  BEQ cout_bsx
  DEC $25
  LDA #79
  STA $24
cout_bsx:
  PLA
  RTS

* = $FCA8
; WAIT: A = jiffies; returns after A * 17050 cycles (1/60 s at 1,023,000 Hz).
; A = 0 returns at once. X, Y, and $00-$FF are kept; A is $00 on return.
; One jiffy is 13 * 1288 + 1 + pad 300 + 5 cycles. Loops stay in one page.
wait:
  CMP #0
  BEQ wait_z
  PHA
  TXA
  PHA
  TYA
  PHA
  TSX
  LDY $0103,X
wait_j:
  LDA #13
wait_a:
  LDX #0
wait_x:
  DEX
  BNE wait_x
  SEC
  SBC #1
  BNE wait_a
  LDX #59
wait_p:
  DEX
  BNE wait_p
  NOP
  NOP
  DEY
  BNE wait_j
  PLA
  TAY
  PLA
  TAX
  PLA
wait_z:
  LDA #0
  RTS

* = $FD0C
; RDKEY: redirected input first; the host waits for a key at keywait
; ($FD11) when the latch is empty.
rdkey:
  BIT STDSTAT
  BVS std_get
keywait:
  LDA $27
  AND #$7F
  LDX #0
  STX $27
  RTS
std_get:
  LDA STDGET
  LDX #0
  RTS

; Copy $14/$15 bytes from $16/$17 onto the drawn hires bank at (BITX, Y),
; stopping at the end of the picture.
hline:
  STY $01
  LDA $14
  ORA $15
  BNE hline_go
  RTS
hline_go:
  JSR bitaddr
  BCC hline_ok
  RTS
hline_ok:
  SEC
  LDA #$00
  SBC $02
  STA $04
  LDA #$FA
  SBC $03
  STA $05
  LDA $15
  CMP $05
  BCC hline_n
  BNE hline_clip
  LDA $14
  CMP $04
  BCC hline_n
hline_clip:
  LDA $04
  STA $14
  LDA $05
  STA $15
hline_n:
  JSR mmdraw
  LDA $16
  STA MMMAIN
  LDA $17
  STA MMMAIN+1
  LDA $02
  STA MMOFF
  LDA $03
  STA MMOFF+1
  LDA $14
  STA MMLEN
  LDA $15
  STA MMLEN+1
  LDA #0
  STA MMCMD
  RTS

; After COUT at $FDED. 16-pass UMUL so SDIV/USQRT/FOVAL fit before $FFB0.
* = $FE00
umul:
  LDA #0
  STA $04
  STA $05
  STA $06
  STA $07
  STA $08
  STA $09
  LDY #16
umul_bit:
  LSR $03
  ROR $02
  BCC umul_a
  CLC
  LDA $04
  ADC $00
  STA $04
  LDA $05
  ADC $01
  STA $05
  LDA $06
  ADC $08
  STA $06
  LDA $07
  ADC $09
  STA $07
umul_a:
  LDA $02
  ORA $03
  BEQ umul_rts
  ASL $00
  ROL $01
  ROL $08
  ROL $09
  DEY
  BNE umul_bit
umul_rts:
  RTS

smul:
  LDA $01
  EOR $03
  PHA
  LDA $01
  BPL smul_a
  LDA #0
  SEC
  SBC $00
  STA $00
  LDA #0
  SBC $01
  STA $01
smul_a:
  LDA $03
  BPL smul_b
  LDA #0
  SEC
  SBC $02
  STA $02
  LDA #0
  SBC $03
  STA $03
smul_b:
  JSR umul
  PLA
  BPL smul_ok
  SEC
  LDA #0
  SBC $04
  STA $04
  LDA #0
  SBC $05
  STA $05
  LDA #0
  SBC $06
  STA $06
  LDA #0
  SBC $07
  STA $07
smul_ok:
  RTS

; 32-bit $04-$07 / 16-bit $00/$01 -> quot $04/$05 rem $06/$07. C=1 and the
; numerator unchanged if the divisor is 0 or the quotient needs over 16 bits
; (high word $06/$07 not below the divisor).
udiv:
  JSR udiv_chk
  BCC udiv_go
  RTS
udiv_go:
  LDX #16
udiv_bit:
  ASL $04
  ROL $05
  ROL $06
  ROL $07
  LDA $07
  CMP $01
  BNE udiv_hi
  LDA $06
  CMP $00
udiv_hi:
  BCC udiv_nx
  SEC
  LDA $06
  SBC $00
  STA $06
  LDA $07
  SBC $01
  STA $07
  INC $04
udiv_nx:
  DEX
  BNE udiv_bit
  CLC
  RTS

; Center $12/$13, Y, rx $18, ry $1A, A color. Filled 2r+1 box; HPLOT clips.
foval:
  STA $1C
  STY $1B
  LDA $12
  STA $1E
  LDA $13
  STA $1F
  LDA $1A
  ASL A
  CLC
  ADC #1
  STA $2F
  LDA $1B
  SEC
  SBC $1A
  STA $22
fy:
  LDA $1E
  SEC
  SBC $18
  STA $12
  LDA $1F
  SBC #0
  STA $13
  LDA $18
  ASL A
  CLC
  ADC #1
  TAX
fx:
  LDA $1C
  LDY $22
  JSR hplot
  INC $12
  BNE fx1
  INC $13
fx1:
  DEX
  BNE fx
  INC $22
  DEC $2F
  BNE fy
  RTS

* = $FF00
  JMP foval

sdiv:
  LDA $00
  ORA $01
  BNE sdiv_go
  SEC
  RTS
sdiv_go:
  LDA $07
  EOR $01
  PHA
  LDA $01
  BPL sdiv_n
  LDA #0
  SEC
  SBC $00
  STA $00
  LDA #0
  SBC $01
  STA $01
sdiv_n:
  LDA $07
  BPL sdiv_d
  LDA #0
  SEC
  SBC $04
  STA $04
  LDA #0
  SBC $05
  STA $05
  LDA #0
  SBC $06
  STA $06
  LDA #0
  SBC $07
  STA $07
sdiv_d:
  JSR udiv
  PLA
  BCC sdiv_s
  RTS
sdiv_s:
  BPL sdiv_ok
  LDA #0
  SEC
  SBC $04
  STA $04
  LDA #0
  SBC $05
  STA $05
sdiv_ok:
  CLC
  RTS

usqrt:
  LDA $00
  STA $20
  LDA $01
  STA $21
  LDX #0
  LDA #$80
usqrt_lp:
  PHA
  STX $00
  ORA $00
  STA $00
  STA $02
  LDA #0
  STA $01
  STA $03
  JSR umul
  LDA $06
  ORA $07
  BNE usqrt_hi
  LDA $05
  CMP $21
  BNE usqrt_c
  LDA $04
  CMP $20
usqrt_c:
  BEQ usqrt_ok
  BCC usqrt_ok
usqrt_hi:
  PLA
  JMP usqrt_nx
usqrt_ok:
  PLA
  PHA
  STX $00
  ORA $00
  TAX
  PLA
usqrt_nx:
  LSR A
  BNE usqrt_lp
  STX $00
  LDA #0
  STA $01
  RTS

; C=1 when the numerator's high word $06/$07 is not below the divisor $00/$01,
; which includes a divisor of 0.
udiv_chk:
  LDA $07
  CMP $01
  BNE udiv_cr
  LDA $06
  CMP $00
udiv_cr:
  RTS

; HCHAR: draw the glyph for A (outside $20-$7E draws as $7F) with its top
; left at X = $12/$13, Y = Y register on the BANKSEL hires bank. Ink pixels
; are $1B. Clear pixels are $1C when bit 7 of $1D is set, else left alone.
; The 8x8 font is in bank 1 at $F800 (ADR 0073). Each font row is
; expanded into $00-$07 and drawn as a one-row rectangle clipped at column
; 320; X >= 320 or Y >= 200 draws nothing. $12/$13 are kept.
; Clobbers A, X, Y, $00-$08, $1E-$22.
* = $EF00
hchar:
  CPY #200
  BCC hch_yok
  RTS
hch_yok:
  STY $1F
  LDX $13
  CPX #2
  BCC hch_xok
  RTS
hch_xok:
  CMP #$20
  BCC hch_bad
  CMP #$7F
  BCC hch_ok
hch_bad:
  LDA #$7F
hch_ok:
  SEC
  SBC #$20
  STY $01
  LDY #0
  STY $22
  ASL A
  ASL A
  ROL $22
  ASL A
  ROL $22
  STA $21
  LDA $22
  ORA #$F8
  STA $22
  JMP hchar_in

; LINE: draw a line from (X0, Y0) to (X1, Y1) in color A on the BANKSEL hires
; bank. X0 = $12/$13, Y0 = the Y register, X1 = $14/$15, Y1 = $16. A line with
; an end outside X 0-319 or Y 0-199 draws nothing. Bresenham, one HPLOT per
; pixel, both ends included. It leaves $12/$13 at X1 and clobbers A, X, Y, $00-$03, $14, $15, $17-$1A, and $1E-$23.
; $17 = color, $18/$19 = dx, $1A = dy, $1E = direction bits (0 = X steps
; down, 1 = Y steps down), $1F/$20 = error, $21/$22 = twice the error,
; $23 = current Y.
* = $EE00
line:
  JMP line_in
line_rts:
  RTS
; A = X high, X = X low: C=1 when X is 320 or more.
line_chkx:
  CMP #1
  BCC line_xok
  BNE line_xbad
  CPX #$40
  BCC line_xok
line_xbad:
  SEC
  RTS
line_xok:
  CLC
  RTS
line_in:
  STA $17
  STY $23
  CPY #200
  BCS line_rts
  LDA $16
  CMP #200
  BCS line_rts
  LDA $13
  LDX $12
  JSR line_chkx
  BCS line_rts
  LDA $15
  LDX $14
  JSR line_chkx
  BCS line_rts
  LDA #0
  STA $1E
  SEC
  LDA $14
  SBC $12
  STA $18
  LDA $15
  SBC $13
  STA $19
  BCS line_dy
  SEC
  LDA #0
  SBC $18
  STA $18
  LDA #0
  SBC $19
  STA $19
  LDA #1
  STA $1E
line_dy:
  SEC
  LDA $16
  SBC $23
  BCS line_dyset
  EOR #$FF
  ADC #1
  PHA
  LDA $1E
  ORA #2
  STA $1E
  PLA
line_dyset:
  STA $1A
  SEC
  LDA $18
  SBC $1A
  STA $1F
  LDA $19
  SBC #0
  STA $20
line_loop:
  LDA $17
  LDY $23
  JSR hplot
  LDA $12
  CMP $14
  BNE line_go
  LDA $13
  CMP $15
  BNE line_go
  LDA $23
  CMP $16
  BNE line_go
  RTS
line_go:
  LDA $1F
  ASL A
  STA $21
  LDA $20
  ROL A
  STA $22
  CLC
  LDA $21
  ADC $1A
  TAX
  LDA $22
  ADC #0
  BMI line_nox
  STA $00
  TXA
  ORA $00
  BEQ line_nox
  SEC
  LDA $1F
  SBC $1A
  STA $1F
  LDA $20
  SBC #0
  STA $20
  LDA $1E
  AND #1
  BNE line_xdn
  INC $12
  BNE line_nox
  INC $13
  JMP line_nox
line_xdn:
  LDA $12
  BNE line_xlo
  DEC $13
line_xlo:
  DEC $12
line_nox:
  SEC
  LDA $21
  SBC $18
  LDA $22
  SBC $19
  BMI line_ystep
  JMP line_loop
line_ystep:
  CLC
  LDA $1F
  ADC $18
  STA $1F
  LDA $20
  ADC $19
  STA $20
  LDA $1E
  AND #2
  BNE line_ydn
  INC $23
  JMP line_loop
line_ydn:
  DEC $23
  JMP line_loop

* = $FFB0
  JMP umul

* = $FFB3
  JMP smul

* = $FFB6
  JMP udiv

* = $FFB9
  JMP sdiv

* = $FFBC
  JMP usqrt

* = $FFC0
  JMP textm

* = $FFC3
  JMP graph

* = $FFC6
  JMP bcls

* = $FFC9
  JMP hplot

* = $FFCC
  JMP hline

* = $FFCF
  JMP wrap

* = $FFD2
  JMP chrout

* = $FFD5
  JMP rscroll

* = $FFD8
  JMP setcol

* = $FFDB
  JMP getcol

* = $FFDE
  JMP setpal

* = $FFE1
  JMP getpal

* = $FFE4
  JMP rnd

* = $FDED
  JMP cout

* = $FFE7
  JMP cls

* = $FFEA
  JMP scroll

* = $FFED
  JMP plot

* = $FFF0
  JMP bcopy

* = $FFF3
  JMP hchar

* = $FFF6
  JMP line

; Block entries (ADR 0116): a second jump table, then the routines.
* = $E400
  JMP print

* = $E403
  JMP printn

* = $E406
  JMP mcopy

* = $E409
  JMP mfill

; PRINT: write the NUL-terminated string at $0E/$0F as COUT would, except that
; $0A is a new line too. Characters go out in runs, one stash and one fill
; each. $0E/$0F ends at the NUL. The string is read from main memory, so keep
; it outside $2000-$9FFF while RAMRD is on. Clobbers A, X, Y, $00-$09.
print:
  BIT STDSTAT
  BMI print_red
  JSR room
  JSR scanrun
  BEQ print_ctl
  JSR putrun
  JMP print
print_ctl:
  LDA ($0E),Y
  BEQ print_rts
  JSR putctl
  JMP print
print_red:
  LDY #0
print_rl:
  LDA ($0E),Y
  BEQ print_rts
  STA STDPUT
  JSR wrap_adv
  JMP print_rl
print_rts:
  RTS

; PRINTN: write the $14/$15 bytes at $0E/$0F the same way, NUL included.
; Leaves $14/$15 zero and $0E/$0F after the last byte.
printn:
  LDA $14
  ORA $15
  BEQ print_rts
  BIT STDSTAT
  BMI printn_red
  JSR room
  LDA $15
  BNE printn_s
  LDA $14
  CMP $02
  BCS printn_s
  STA $02
printn_s:
  JSR scanrun
  BEQ printn_ctl
  SEC
  LDA $14
  SBC $02
  STA $14
  BCS printn_r
  DEC $15
printn_r:
  JSR putrun
  JMP printn
printn_ctl:
  LDA ($0E),Y
  JSR putctl
printn_dec:
  LDA $14
  BNE printn_d1
  DEC $15
printn_d1:
  DEC $14
  JMP printn
printn_red:
  LDY #0
  LDA ($0E),Y
  STA STDPUT
  JSR wrap_adv
  JMP printn_dec

; $02 = cells left in the row, or 1 when the column is past 79.
room:
  SEC
  LDA #80
  SBC $24
  BEQ room_one
  BCS room_ok
room_one:
  LDA #1
room_ok:
  STA $02
  RTS

; $02 = how many of the next $02 bytes come before a control character (below
; $0E). Y = 0 and Z = 1 when there are none.
scanrun:
  LDY #0
scan_l:
  LDA ($0E),Y
  CMP #$0E
  BCC scan_e
  INY
  CPY $02
  BNE scan_l
scan_e:
  STY $02
  CPY #0
  RTS

; Write A with COUT, $0A as a new line, and step over it.
putctl:
  CMP #$0A
  BNE putctl_c
  LDA #$0D
putctl_c:
  JSR cout
  JMP wrap_adv

; Write the $02 bytes at $0E/$0F at the cursor and step over them. They must
; fit in the row. While output is redirected they go to the file and the
; cursor stays.
putrun:
  BIT STDSTAT
  BMI putrun_red
  LDX $25
  CPX #24
  BCC putrun_go
  JSR scroll
  LDX #23
  STX $25
putrun_go:
  CLC
  LDA rowlo,X
  ADC $24
  STA MMOFF
  LDA rowhi,X
  ADC #0
  STA MMOFF+1
  LDA $0E
  STA MMMAIN
  LDA $0F
  STA MMMAIN+1
  LDA $02
  STA MMLEN
  LDX #1
  STX MMBANK
  LDA #0
  STA MMLEN+1
  STA MMCMD
  LDA $26
  STA MMFILL
  CLC
  LDA MMOFF
  ADC #$80
  STA MMOFF
  LDA MMOFF+1
  ADC #$07
  STA MMOFF+1
  LDA #2
  STA MMCMD
  CLC
  LDA $24
  ADC $02
  CMP #80
  BCC putrun_col
  LDA #0
  INC $25
putrun_col:
  STA $24
putrun_adv:
  CLC
  LDA $0E
  ADC $02
  STA $0E
  BCC putrun_rts
  INC $0F
putrun_rts:
  RTS
putrun_red:
  LDY #0
putrun_rl:
  LDA ($0E),Y
  STA STDPUT
  INY
  CPY $02
  BNE putrun_rl
  BEQ putrun_adv

; MCOPY: copy $14/$15 bytes from main $16/$17 to main $18/$19, overlap-safe.
; MFILL: write A to $14/$15 bytes at main $18/$19. Both keep X, Y and their
; arguments, and skip bytes aimed at the I/O page or ROM.
mcopy:
  LDA $16
  STA MMMAIN
  LDA $17
  STA MMMAIN+1
  LDA $18
  STA MMDST
  LDA $19
  STA MMDST+1
  JSR mainlen
  LDA #5
  STA MMCMD
  RTS
mfill:
  STA MMFILL
  LDA $18
  STA MMMAIN
  LDA $19
  STA MMMAIN+1
  JSR mainlen
  LDA #6
  STA MMCMD
  RTS
mainlen:
  LDA $14
  STA MMLEN
  LDA $15
  STA MMLEN+1
  RTS

; HCHAR's body: $01 = Y, below 200, and $21/$22 = the font row's offset in
; bank 1. $20 = the width that fits.
hchar_in:
  JSR bitaddr
  BCC hci_go
  RTS
hci_go:
  LDA $02
  STA MMDST
  LDA $03
  STA MMDST+1
  LDX #8
  LDA $13
  BEQ hci_w
  SEC
  LDA #$40
  SBC $12
  CMP #8
  BCS hci_w
  TAX
hci_w:
  STX $20
  SEC
  LDA #200
  SBC $01
  CMP #8
  BCC hci_h
  LDA #8
hci_h:
  STA $08
  LDA BANKSEL
  AND #3
  STA MMDBANK
  LDA #1
  STA MMROWS
  LDA $1C
  BIT $1D
  BMI hci_c
  LDA $1B
  EOR #1
hci_c:
  STA $1F
  STA MMKEY
  LDA #$1E
  STA MMMAIN
  LDA #0
  STA MMMAIN+1
  STA MMLEN+1
hci_row:
  LDA $21
  STA MMOFF
  LDA $22
  STA MMOFF+1
  LDA #1
  STA MMBANK
  STA MMLEN
  STA MMCMD
  LDX #0
hci_px:
  LDA $1F
  ASL $1E
  BCC hci_st
  LDA $1B
hci_st:
  STA $00,X
  INX
  CPX #8
  BNE hci_px
  LDA $20
  STA MMLEN
  LDA #0
  STA MMOFF
  STA MMOFF+1
  STA MMBANK
  LDA #8
  BIT $1D
  BPL hci_cmd
  LDA #7
hci_cmd:
  STA MMCMD
  INC $21
  CLC
  LDA MMDST
  ADC #$40
  STA MMDST
  LDA MMDST+1
  ADC #1
  STA MMDST+1
  DEC $08
  BNE hci_row
  RTS
