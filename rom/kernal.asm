; OVAL $E3F1 RECT $E3F4 FRECT $E3F7 POLY $E3FA FPOLY $E3FD (shapes, ADR 0118).
; SPRPUT $EDF7 SPRPLOT $EDFA SPRDRAW $EDFD (sprites, ADR 0119).
; TRNDRAW $EDF1 SPRTURN $EDF4 (turned sprites, ADR 0120).
; PRINT $E400 PRINTN $E403 MCOPY $E406 MFILL $E409 (block entries, ADR 0116).
; COLUMNS $FC20 SLOT $FCD8 (ls in columns, ADR 0127).
; WAVPLAY $EA73 WAVSTOP $EA76 (.wav and MP3 files, ADR 0122, 0126; the body is at $F69F).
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
MMSSTR = $0861
MMDSTR = $0863
MMKEY  = $0865
; Packed copy (ADR 0119): command 9 and its palette row and direction.
MMPAL  = $0866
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

; COLUMNS (ADR 0127): print the names in the slots of bank 1 (see SLOT) in
; equal columns, in order down each. In: $50 = how many (1-255), $51 = length
; of the longest (1-38). As many columns as fit 79 characters, two spaces
; between them: 81 / ($51 + 2). A row of 80 would leave a blank row after its
; new line. Each name passes through $0400. PRINT and
; COUT are called at their entries, where the host copies output. Clobbers A, X, Y, $00-$09,
; $0E/$0F, $51-$55.
* = $FC20
columns:
  INC $51
  INC $51         ; width of a column
  LDX #0
  LDA #81
  SEC
col_n:
  INX
  SBC $51
  BCS col_n
  DEX
  STX $55         ; columns
  LDX #0
  LDA $50
col_r:
  INX
  SEC
  SBC $55
  BEQ col_rok
  BCS col_r
col_rok:
  STX $52         ; rows
  LDA #0
  STA $53
col_row:
  LDA #0
  STA $55         ; where the column starts
  LDA $53
col_cell:
  STA $54         ; the name's number
  JSR slot
  LDA #1
  STA MMCMD
  LDA #0
  STA $0E
  LDA #4
  STA $0F
  JSR $E400
  CLC
  LDA $54
  ADC $52
  BCS col_eol
  CMP $50
  BCS col_eol
  STA $54
  LDA $55
  ADC $51
  STA $55
col_pad:
  LDA #$20
  JSR $FDED
  LDA $24
  CMP $55
  BCC col_pad
  LDA $54
  BCS col_cell
col_eol:
  LDA #$0D
  JSR $FDED
  INC $53
  LDA $53
  CMP $52
  BCC col_row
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

; SLOT (ADR 0127): point the memory manager at main $0400 and at slot A (0-254)
; of bank 1, 64 bytes at $7800 + A * 64. Then store 0 (stash) or 1 (fetch) to
; MMCMD. Clobbers A and X.
* = $FCD8
slot:
  LDX #0
  STX MMMAIN
  STX MMOFF
  STX MMLEN+1
  LSR A
  ROR MMOFF
  LSR A
  ROR MMOFF       ; carry clear
  ADC #$78
  STA MMOFF+1
  LDA #4
  STA MMMAIN+1
  LDA #1
  STA MMBANK
  LDA #64
  STA MMLEN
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

; After COUT at $FDED. 16-pass UMUL so SDIV and USQRT fit before $FFB0.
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
  BCS udiv_sub      ; a 17th bit is more than any divisor
  LDA $07
  CMP $01
  BNE udiv_hi
  LDA $06
  CMP $00
udiv_hi:
  BCC udiv_nx
udiv_sub:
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

; Lines: LINE checks its ends, then runs lineseg, which POLY uses too.
; lineseg draws from ($12/$13, $23/$07) to ($14/$15, $16/$08) in color $17,
; all signed 16-bit from -4096 to 4095, and skips the pixels that are off
; screen. Bresenham, one HPLOT per pixel, both ends included. It leaves the
; start at the end point and clobbers A, X, Y, $00-$06, $18-$1A, $1E-$22.
; $18/$19 = dx, $1A/$06 = dy, $1E = direction bits (0 = X steps down, 1 = Y
; steps down), $1F/$20 = error, $21/$22 = twice the error.
* = $EE00
lineseg:
  LDA #0
  STA $1E
  SEC
  LDA $14
  SBC $12
  STA $18
  LDA $15
  SBC $13
  STA $19
  BPL line_dy
  SEC
  LDA #0
  SBC $18
  STA $18
  LDA #0
  SBC $19
  STA $19
  INC $1E
line_dy:
  SEC
  LDA $16
  SBC $23
  STA $1A
  LDA $08
  SBC $07
  STA $06
  BPL line_err
  SEC
  LDA #0
  SBC $1A
  STA $1A
  LDA #0
  SBC $06
  STA $06
  LDA $1E
  ORA #2
  STA $1E
line_err:
  SEC
  LDA $18
  SBC $1A
  STA $1F
  LDA $19
  SBC $06
  STA $20
line_loop:
  LDA $07
  BNE line_off
  LDA $17
  LDY $23
  JSR hplot
line_off:
  LDA $12
  CMP $14
  BNE line_go
  LDA $13
  CMP $15
  BNE line_go
  LDA $23
  CMP $16
  BNE line_go
  LDA $07
  CMP $08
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
  ADC $06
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
  SBC $06
  STA $20
  LDA $1E
  LSR A
  BCS line_xdn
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
  BNE line_ynx
  INC $07
line_ynx:
  JMP line_loop
line_ydn:
  LDA $23
  BNE line_ylo
  DEC $07
line_ylo:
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

; Shapes (ADR 0118): a jump table under the block entries, with the routines
; below it. All draw on the BANKSEL hires bank, do nothing when that is not
; bank 2 or 3, clip to the page, and change only $00-$09, $12-$23 and $2F in
; zero page.
* = $E3F1
  JMP oval

* = $E3F4
  JMP rect

* = $E3F7
  JMP frect

* = $E3FA
  JMP poly

* = $E3FD
  JMP fpoly

* = $DFD0
; LINE: draw a line from (X0, Y0) to (X1, Y1) in color A on the BANKSEL hires
; bank. X0 = $12/$13, Y0 = the Y register, X1 = $14/$15, Y1 = $16. A line with
; an end outside X 0-319 or Y 0-199 draws nothing. It leaves $12/$13 at X1 and
; clobbers A, X, Y, $00-$08, $17-$1A, and $1E-$23.
line:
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
  STA $07
  STA $08
  JMP lineseg
; A = X high, X = X low: C=1 when X is 320 or more.
line_chkx:
  CMP #1
  BNE line_rts
  CPX #$40
line_rts:
  RTS

; Make A the color and the BANKSEL bank the target. C=0 when that is not a
; hires bank. Keeps A and Y.
shbank:
  TAX
  STX MMFILL
  LDA BANKSEL
  AND #3
  STA MMBANK
  CMP #2
  TXA
  RTS

; span: fill row $04/$05 from X $00/$01 to $02/$03, all signed, with MMFILL.
; C=1 when any of it was on the page; $00-$03 are then clipped and MMOFF and
; MMLEN describe it. Clobbers A, X, $06, $07.
span:
  LDA $05
  BNE span_no
  LDA $04
  CMP #200
  BCS span_no
  LDA $03
  BMI span_no
  BEQ span_l
  CMP #2
  BCS span_r
  LDA $02
  CMP #$40
  BCC span_l
span_r:
  LDA #$3F
  STA $02
  LDA #1
  STA $03
span_l:
  LDA $01
  BPL span_len
  LDA #0
  STA $00
  STA $01
span_len:
  SEC
  LDA $02
  SBC $00
  TAX
  LDA $03
  SBC $01
  BCC span_no
  INX
  BNE span_n
  ADC #0
span_n:
  STX MMLEN
  STA MMLEN+1
  LDA #0
  STA $06
  LDA $04
  LSR A
  ROR $06
  LSR A
  ROR $06
  CLC
  ADC $04
  STA $07
  CLC
  LDA $06
  ADC $00
  STA MMOFF
  LDA $07
  ADC $01
  STA MMOFF+1
  LDA #2
  STA MMCMD
  SEC
  RTS
span_no:
  CLC
  RTS

; box: fill X $00/$01 to $02/$03, rows $04 to $09. The first row is filled and
; then copied down with a rectangle whose source does not advance.
box:
  LDA #0
  STA $05
  JSR span
  BCC box_rts
  LDA $09
  CMP #200
  BCC box_b
  LDA #199
box_b:
  SEC
  SBC $04
  BEQ box_rts
  STA MMROWS
  LDA #0
  STA MMROWS+1
  STA MMROWS+2
  LDA #$40
  STA MMROWS+3
  LDA #1
  STA MMROWS+4
  CLC
  LDA MMOFF
  ADC #$40
  STA MMDST
  LDA MMOFF+1
  ADC #1
  STA MMDST+1
  LDA MMBANK
  STA MMDBANK
  LDA #7
  STA MMCMD
box_rts:
  RTS

; FRECT and RECT: corners ($12/$13, Y) and ($14/$15, $16), color A, X signed.
; Both sort the corners first, so $14/$15 is the right edge, $16 the top row
; and $17 the bottom one.
frect:
  JSR corners
  LDX #0
  LDY #2
; X and Y pick the box's left and right edge, 0 = $12/$13 and 2 = $14/$15.
box_all:
  LDA $17
  STA $09
  LDA $16
box_x:
  STA $04
  LDA $12,X
  STA $00
  LDA $13,X
  STA $01
  LDA $0012,Y
  STA $02
  LDA $0013,Y
  STA $03
  JMP box
; A rectangle is outlined as four boxes, one pixel thick.
rect:
  JSR corners
  LDX #0
  LDY #0
  JSR box_all
  LDX #2
  LDY #2
  JSR box_all
  LDA $16
  JSR rect_row
  LDA $17
rect_row:
  STA $09
  LDX #0
  LDY #2
  BNE box_x
corners:
  JSR shbank
  BCS corn_go
  PLA
  PLA
  RTS
corn_go:
  LDX $16
  STY $16
  STX $17
  CPX $16
  BCS corn_x
  STX $16
  STY $17
corn_x:
  LDA $14
  CMP $12
  LDA $15
  SBC $13
  BVC corn_v
  EOR #$80
corn_v:
  BPL corn_rts
  LDX #1
corn_sw:
  LDA $12,X
  LDY $14,X
  STA $14,X
  STY $12,X
  DEX
  BPL corn_sw
corn_rts:
  RTS

; FOVAL and OVAL: center ($12/$13, Y), radii $18 and $1A, color A. Row dy of
; the shape reaches w pixels each way, the largest w with
; E = rx*rx*ry*ry - w*w*ry*ry - dy*dy*rx*rx not negative. Going a row out
; subtracts (2*dy+1)*rx*rx from E; taking a pixel off w adds (2*w-1)*ry*ry.
; $12/$13 = center X, $14 = center row, $15 = w, $16 = w of the next row out,
; $17 = dy, $19 = bit 7 set to draw whole rows, $1B = nearest pixel of the
; outline, $1C-$1F = 2*ry*ry, $30-$33 = E, $34-$37 = (2*dy+1)*rx*rx,
; $38-$3B = (2*w-1)*ry*ry, $3C-$3F = 2*rx*rx.
foval:
  LDX #$80
  BNE oval_in
oval:
  LDX #0
oval_in:
  STX $19
  STY $14
  JSR shbank
  BCS oval_go
  RTS
oval_go:
  LDA #0
; shsave puts $30-$3F on the stack, runs the body A names (0 the oval, else
; the polygon), puts them back and returns with C=0.
shsave:
  STA $08
  LDX #15
shs_l:
  LDA $30,X
  PHA
  DEX
  BPL shs_l
  LDA $08
  BNE shs_p
  JSR oval_b
  JMP shs_r
shs_p:
  JSR fpoly_b
shs_r:
  LDX #0
shs_r1:
  PLA
  STA $30,X
  INX
  CPX #16
  BNE shs_r1
  CLC
  RTS

oval_b:
  LDA #0
  STA $17
  LDX #3
ov_z:
  STA $30,X
  DEX
  BPL ov_z
  LDA $18
  STA $15
  LDX #$34
  JSR square
  LDX #$3C
  JSR twice
  LDA $1A
  LDX #$38
  JSR square
  LDX #$1C
  JSR twice
; ry*ry * 2*rx - ry*ry
  LDA $38
  STA $00
  LDA $39
  STA $01
  LDA $18
  ASL A
  STA $02
  LDA #0
  ROL A
  STA $03
  JSR umul
  SEC
  LDX #0
  LDY #4
ov_s:
  LDA $04,X
  SBC $38,X
  STA $38,X
  INX
  DEY
  BNE ov_s
ov_row:
  LDA $17
  CMP $1A
  BNE ov_next
  LDA #$80
  STA $19
  BNE ov_draw
ov_next:
  JSR ov_out
  LDX $16
  CPX $15
  BEQ ov_m1
  INX
ov_m1:
  STX $1B
ov_draw:
  CLC
  LDA $14
  ADC $17
  STA $04
  LDA #0
  ROL A
  STA $05
  JSR ov_span
  LDA $17
  BEQ ov_step
  SEC
  LDA $14
  SBC $17
  STA $04
  LDA #0
  SBC #0
  STA $05
  JSR ov_span
  LDA $17
  CMP $1A
  BEQ ov_rts
ov_step:
  LDA $1A
  BEQ ov_rts
  INC $17
  LDA $16
  STA $15
  JMP ov_row
ov_rts:
  RTS

; One row of the shape: whole, or from $1B to w on each side.
ov_span:
  LDA $15
  LDX #0
  JSR ov_sub
  BIT $19
  BMI ov_right
  LDA $1B
  LDX #2
  JSR ov_sub
  JSR span
  LDA $1B
  LDX #0
  JSR ov_add
ov_right:
  LDA $15
  LDX #2
  JSR ov_add
  JMP span
; $00,X = center X minus A, or plus A.
ov_sub:
  STA $06
  SEC
  LDA $12
  SBC $06
  STA $00,X
  LDA $13
  SBC #0
  STA $01,X
  RTS
ov_add:
  CLC
  ADC $12
  STA $00,X
  LDA $13
  ADC #0
  STA $01,X
  RTS

; $16 = w of the next row out.
ov_out:
  LDY $15
  SEC
  LDA $30
  SBC $34
  STA $30
  LDA $31
  SBC $35
  STA $31
  LDA $32
  SBC $36
  STA $32
  LDA $33
  SBC $37
  STA $33
  CLC
  LDA $34
  ADC $3C
  STA $34
  LDA $35
  ADC $3D
  STA $35
  LDA $36
  ADC $3E
  STA $36
  BCC ov_e
  INC $37
ov_e:
  LDA $33
  BPL ov_ok
ov_in:
  CLC
  LDA $30
  ADC $38
  STA $30
  LDA $31
  ADC $39
  STA $31
  LDA $32
  ADC $3A
  STA $32
  LDA $33
  ADC $3B
  STA $33
  SEC
  LDA $38
  SBC $1C
  STA $38
  LDA $39
  SBC $1D
  STA $39
  LDA $3A
  SBC $1E
  STA $3A
  BCS ov_nb
  DEC $3B
ov_nb:
  DEY
  LDA $33
  BMI ov_in
ov_ok:
  STY $16
  RTS

; $00,X to $03,X = A*A.
square:
  STA $00
  STA $02
  LDY #0
  STY $01
  STY $03
  JSR umul
  LDY #4
sq_l:
  LDA $0003,Y
  PHA
  DEY
  BNE sq_l
  LDY #4
sq_s:
  PLA
  STA $00,X
  INX
  DEY
  BNE sq_s
  RTS
; $00,X to $03,X = twice the product at $04-$07.
twice:
  LDA $04
  ASL A
  STA $00,X
  LDA $05
  ROL A
  STA $01,X
  LDA #0
  ROL A
  STA $02,X
  LDA #0
  STA $03,X
  RTS

; POLY: join the Y points at $16/$17 with lines in color A, the last to the
; first. A point is a signed 16-bit X, then Y, low byte first, from -4096 to
; 4095. $1B/$1C = the next point, $1D = points left, $2F/$09 = the first.
poly:
  CPY #0
  BEQ poly_rts
  JSR shbank
  BCC poly_rts
  STY $1D
  PHA
  LDA $16
  STA $1B
  STA $2F
  LDA $17
  STA $1C
  STA $09
  PLA
  STA $17
  JSR poly_pt
  LDA $14
  STA $12
  LDA $15
  STA $13
  LDA $16
  STA $23
  LDA $08
  STA $07
poly_l:
  DEC $1D
  BEQ poly_z
  JSR poly_pt
  JSR lineseg
  JMP poly_l
poly_z:
  LDA $2F
  STA $1B
  LDA $09
  STA $1C
  JSR poly_pt
  JMP lineseg
poly_rts:
  RTS
; Read a point into lineseg's end point and step over it.
poly_pt:
  LDY #0
  LDA ($1B),Y
  STA $14
  INY
  LDA ($1B),Y
  STA $15
  INY
  LDA ($1B),Y
  STA $16
  INY
  LDA ($1B),Y
  STA $08
  CLC
  LDA $1B
  ADC #4
  STA $1B
  BCC poly_ptr
  INC $1C
poly_ptr:
  RTS

; FPOLY: fill the polygon POLY would outline by the even-odd rule, then
; outline it. $18/$19 = a work area of 16 bytes for each point. More than 16
; points: C=1 and nothing changes. Otherwise C=0.
; Each side that is not level and reaches the page has a record there: 0 =
; first row, 1 = row after the last, 2-5 = X at the current row in 16.16
; fixed point, 6-9 = X step for a row. Bytes 10-11 of the records hold the
; row's crossings, sorted. A side does not cover its bottom row, so a corner
; counts once. The outline covers level sides and the rounding.
; $30 = sides, $31 = sides left, $32 = record offset, $33 = offset of the
; next crossing, $34 = crossings, $35 = row, $36 = row after the last, $37 =
; offset of a point, $38 = points left, $39 = sign of the step, $3A/$3B =
; rows above the page, $3C = points, $3D = color, $3E/$3F = $18/$19 + 4.
fpoly:
  CPY #17
  BCS poly_rts
  CPY #0
  BEQ fp_none
  JSR shbank
  BCS fp_go
fp_none:
  CLC
  RTS
fp_go:
  STA $09
  STY $02
  LDA #1
  JMP shsave
fpoly_b:
  LDA $02
  STA $3C
  STA $38
  LDA $09
  STA $3D
  CLC
  LDA $18
  ADC #4
  STA $3E
  LDA $19
  ADC #0
  STA $3F
  LDA #0
  STA $30
  STA $32
  STA $36
  STA $37
  LDA #255
  STA $35
fp_side:
  LDX #$20
  JSR fp_pt
  LDA $38
  CMP #1
  BNE fp_nx
  LDY #0
fp_nx:
  LDX #$1C
  JSR fp_pt
  JSR fp_edge
  CLC
  LDA $37
  ADC #4
  STA $37
  DEC $38
  BNE fp_side
  LDA $30
  BEQ fp_line
fp_row:
  JSR fp_cross
  JSR fp_pairs
  INC $35
  LDA $35
  CMP $36
  BCC fp_row
fp_line:
  LDY $3C
  LDA $3D
  JMP poly

; Copy the point at offset $37 ($20) or Y ($1C) of the table to $00,X.
fp_pt:
  CPX #$20
  BNE fp_ptl
  LDY $37
fp_ptl:
  LDA ($16),Y
  STA $00,X
  INY
  INX
  TXA
  AND #3
  BNE fp_ptl
  RTS

; Add the step to X in the record at $32.
fp_step:
  LDA $32
  ORA #2
  TAY
  LDX #4
  CLC
fs_l:
  LDA ($18),Y
  ADC ($3E),Y
  STA ($18),Y
  INY
  DEX
  BNE fs_l
  RTS

; The rest is behind the block entries' routines.
* = $E624
; Make the record for the side from $20-$23 to $1C-$1F.
fp_edge:
  LDA $1E
  CMP $22
  BNE fe_ne
  LDA $1F
  CMP $23
  BEQ fe_rts
fe_ne:
  LDA $1E
  CMP $22
  LDA $1F
  SBC $23
  BPL fe_down
  LDX #3
fe_swap:
  LDA $1C,X
  LDY $20,X
  STA $20,X
  STY $1C,X
  DEX
  BPL fe_swap
fe_down:
  LDA $1F
  BMI fe_rts
  ORA $1E
  BEQ fe_rts
  LDA $23
  BMI fe_ok
  BNE fe_rts
  LDA $22
  CMP #200
  BCC fe_ok
fe_rts:
  RTS
fe_ok:
; $08/$09, $04/$05 = the step: whole pixels, then the fraction.
  SEC
  LDA $1E
  SBC $22
  STA $00
  LDA $1F
  SBC $23
  STA $01
  LDA #0
  STA $06
  STA $07
  SEC
  LDA $1C
  SBC $20
  STA $04
  LDA $1D
  SBC $21
  STA $05
  STA $39
  BPL fe_div
  SEC
  LDA #0
  SBC $04
  STA $04
  LDA #0
  SBC $05
  STA $05
fe_div:
  JSR udiv
  LDA $04
  STA $08
  LDA $05
  STA $09
  LDA #0
  STA $04
  STA $05
  JSR udiv
  LDA $39
  BPL fe_put
  SEC
  LDA #0
  SBC $04
  STA $04
  LDA #0
  SBC $05
  STA $05
  LDA #0
  SBC $08
  STA $08
  LDA #0
  SBC $09
  STA $09
fe_put:
; The rows, cut to the page.
  LDX $1E
  LDA $1F
  BNE fe_low
  CPX #200
  BCC fe_bot
fe_low:
  LDX #200
fe_bot:
  CPX $36
  BCC fe_top
  STX $36
fe_top:
  LDA #0
  STA $3A
  STA $3B
  LDY $22
  LDA $23
  BPL fe_min
  SEC
  LDA #0
  SBC $22
  STA $3A
  LDA #0
  SBC $23
  STA $3B
  LDY #0
fe_min:
  CPY $35
  BCS fe_rec
  STY $35
fe_rec:
  TYA
  LDY $32
  STA ($18),Y
  INY
  TXA
  STA ($18),Y
  LDA #0
  INY
  STA ($18),Y
  INY
  STA ($18),Y
  INY
  LDA $20
  STA ($18),Y
  INY
  LDA $21
  STA ($18),Y
  INY
  LDA $04
  STA ($18),Y
  INY
  LDA $05
  STA ($18),Y
  INY
  LDA $08
  STA ($18),Y
  INY
  LDA $09
  STA ($18),Y
; Walk X down to the top of the page.
fe_walk:
  LDA $3A
  ORA $3B
  BEQ fe_done
  JSR fp_step
  LDA $3A
  BNE fe_dec
  DEC $3B
fe_dec:
  DEC $3A
  JMP fe_walk
fe_done:
  INC $30
fp_adv:
  CLC
  LDA $32
  ADC #16
  STA $32
  RTS

; Sort the crossings of row $35 into bytes 10-11 of the records.
fp_cross:
  LDA #0
  STA $32
  STA $33
  STA $34
  LDA $30
  STA $31
fc_side:
  LDY $32
  LDA $35
  CMP ($18),Y
  BCC fc_next
  INY
  CMP ($18),Y
  BCS fc_next
  INY
  INY
  INY
  LDA ($18),Y
  STA $00
  INY
  LDA ($18),Y
  STA $01
  LDX $33
fc_sort:
  TXA
  BEQ fc_put
  SEC
  SBC #16
  ORA #10
  TAY
  LDA $00
  CMP ($18),Y
  INY
  LDA $01
  SBC ($18),Y
  BPL fc_put
  LDA ($18),Y
  STA $03
  DEY
  LDA ($18),Y
  STA $02
  TXA
  ORA #10
  TAY
  LDA $02
  STA ($18),Y
  INY
  LDA $03
  STA ($18),Y
  TXA
  SEC
  SBC #16
  TAX
  BCS fc_sort
fc_put:
  TXA
  ORA #10
  TAY
  LDA $00
  STA ($18),Y
  INY
  LDA $01
  STA ($18),Y
  INC $34
  CLC
  LDA $33
  ADC #16
  STA $33
  JSR fp_step
fc_next:
  JSR fp_adv
  DEC $31
  BNE fc_side
  RTS

; Fill between each pair of crossings, right of the first one's pixel.
fp_pairs:
  LDA #0
  STA $32
fr_l:
  LDA $34
  BEQ fr_rts
  LDA $32
  ORA #10
  TAY
  CLC
  LDA ($18),Y
  ADC #1
  STA $00
  INY
  LDA ($18),Y
  ADC #0
  STA $01
  JSR fp_adv
  ORA #10
  TAY
  LDA ($18),Y
  STA $02
  INY
  LDA ($18),Y
  STA $03
  LDA $35
  STA $04
  LDA #0
  STA $05
  JSR span
  JSR fp_adv
  DEC $34
  DEC $34
  JMP fr_l
fr_rts:
  RTS

; Sprites (ADR 0119): 32 pictures of 16x16 pixels, 4 bits a pixel, in bank 1
; at $2000, 128 bytes each. Turned pictures (ADR 0120): 64 of 24x24 pixels at
; $3000, 288 bytes each. The jump table ends at $EDFF and the routines end
; where it starts. They leave $0A-$FF in zero page as they found it, and
; return C=1, having changed nothing, for a sprite above 31 or a picture
; above 63.
* = $EDF1
  JMP trndraw
  JMP sprturn
  JMP sprput
  JMP sprplot
  JMP sprdraw

* = $EA79
; Point MMBANK and MMOFF at sprite X. C=1 when there is no such sprite.
; Clobbers A.
spraddr:
  CPX #32
  BCS spa_rts
  TXA
  LSR A
  ORA #$20
  STA MMOFF+1
  LDA #0
  ROR A
  STA MMOFF
  LDA #1
  STA MMBANK
spa_rts:
  RTS

; SPRPUT: copy 128 bytes from main $16/$17 to sprite A.
sprput:
  TAX
  JSR spraddr
  BCS spa_rts
  LDA $16
  STA MMMAIN
  LDA $17
  STA MMMAIN+1
  LDA #128
  STA MMLEN
  LDA #0
  STA MMLEN+1
  STA MMCMD
  RTS

; Have the memory manager move the one byte at $09. Clobbers A.
onebyte:
  LDA #9
  STA MMMAIN
  LDA #1
  STA MMLEN
  LDA #0
  STA MMMAIN+1
  STA MMLEN+1
  RTS

; SPRPLOT: pixel Y (row * 16 + column) of sprite X takes color A. The byte
; holds two pixels, so it is fetched to $09, changed and stashed back.
sprplot:
  STA $00
  JSR spraddr
  BCS spa_rts
  JSR onebyte
  TYA
  LSR A
  ORA MMOFF
  STA MMOFF
  LDA #1
  STA MMCMD
  LDA $00
  BCS spp_low
  ASL A
  ASL A
  ASL A
  ASL A
  STA $00
  LDA $09
  AND #$0F
  JMP spp_put
spp_low:
  AND #$0F
  STA $00
  LDA $09
  AND #$F0
spp_put:
  ORA $00
  STA $09
  LDA #0
  STA MMCMD
  CLC
spp_rts:
  RTS

; SPRDRAW: draw sprite A at column $12/$13 (signed) and row Y on the BANKSEL
; hires bank. Rows 241-255 are -15 to -1. X holds the palette row in bits 7-4,
; bit 0 mirrors left to right and bit 1 top to bottom. Color 0 is left out.
; TRNDRAW: the same for turned picture A, which reaches 4 pixels further on
; each side. Rows 237-255 are -19 to -1.
; $00 = X, $01 = rows skipped at the top, $02 = first row on the page,
; $04/$05 = first column, $08 = side, $09 = bytes in a row of the picture;
; then X = columns skipped, Y = width.
trndraw:
  CMP #64
  BCS spa_rts
  STX $00
  JSR trnaddr
  LDA #24
  BNE spd_size
sprdraw:
  STX $00
  TAX
  JSR spraddr
  BCS spp_rts
  LDA #16
spd_size:
  STA $08
  LSR A
  STA $09
; A picture starts side / 2 - 8 pixels, 0 or 4, before the sprite it is of.
  SEC
  SBC #8
  STA $03
  TYA
  SEC
  SBC $03
  TAY
  SEC
  LDA $12
  SBC $03
  STA $04
  LDA $13
  SBC #0
  STA $05
  LDA BANKSEL
  AND #3
  STA MMDBANK
  CMP #2
  BCC spp_rts
  LDX #0
  TYA
  CLC
  ADC $08
  BCC spd_page
  BEQ spd_none
; The top is cut off: A rows are left.
  STX $02
  TAY
  EOR #$FF
  SEC
  ADC $08
  TAX
  TYA
  BNE spd_rows
spd_page:
  STY $02
  LDA #200
  SEC
  SBC $02
  BEQ spd_none
  BCC spd_none
  CMP $08
  BCC spd_rows
  LDA $08
spd_rows:
  STA MMROWS
  STX $01
  LDX #0
  LDY $08
  LDA $05
  BEQ spd_dst
  BMI spd_left
  CMP #1
  BNE spd_none
  LDA #$40
  SBC $04
  BEQ spd_none
  BCC spd_none
  CMP $08
  BCS spd_dst
  TAY
  BCC spd_dst
spd_none:
  CLC
  RTS
spd_left:
  CMP #$FF
  BNE spd_none
  CLC
  LDA $04
  ADC $08
  BCC spd_none
  BEQ spd_none
  TAY
  EOR #$FF
  SEC
  ADC $08
  TAX
  LDA #0
  STA $04
  STA $05
; The page offset is row * 320 + column.
spd_dst:
  STY MMLEN
  LDA #0
  STA MMLEN+1
  STA MMSSTR+1
  STA $06
  LDA $02
  LSR A
  ROR $06
  LSR A
  ROR $06
  CLC
  ADC $02
  STA $07
  CLC
  LDA $06
  ADC $04
  STA MMDST
  LDA $07
  ADC $05
  STA MMDST+1
  LDA #$40
  STA MMDSTR
  LDA #1
  STA MMDSTR+1
; The source starts at the first pixel shown; a flipped axis counts from the
; last one.
  LDY $09
  LDA $00
  AND #2
  BEQ spd_down
  LDA #$FF
  STA MMSSTR+1
  TYA
  EOR #$FF
  TAY
  INY
  CLC
  LDA $01
  EOR #$FF
  ADC $08
  STA $01
spd_down:
  STY MMSSTR
; Add row * 8, and row * 4 more when a row is 12 bytes.
  LDA $01
  ASL A
  ASL A
  STA $01
  ASL A
  JSR addoff
  LDA $09
  CMP #12
  BCC spd_col
  LDA $01
  JSR addoff
spd_col:
  LDA $00
  AND #$F0
  LSR $00
  BCC spd_pal
  ORA #2
  TAY
  CLC
  TXA
  EOR #$FF
  ADC $08
  TAX
  TYA
spd_pal:
  STA $03
  TXA
  AND #1
  ORA $03
  STA MMPAL
  TXA
  LSR A
  JSR addoff
  LDA #9
  STA MMCMD
  CLC
  RTS

; Add A to MMOFF.
addoff:
  CLC
  ADC MMOFF
  STA MMOFF
  BCC add_rts
  INC MMOFF+1
add_rts:
  RTS

; Point MMBANK and MMOFF at turned picture A, 0-63: $3000 + A * 288.
; Clobbers A and $09.
trnaddr:
  STA $09
  LSR A
  LSR A
  LSR A
  CLC
  ADC $09
  ADC #$30
  STA MMOFF+1
  LDA $09
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A
  STA MMOFF
  LDA #1
  STA MMBANK
  RTS

; Sine of angle A (256 to a turn) x 256: low byte in A, high byte in Y.
; Clobbers X and $09. From 62 to 64 it rounds to 256.
sine:
  STA $09
  AND #$7F
  CMP #65
  BCC sin_near
  EOR #$7F
  ADC #0
sin_near:
  TAX
  LDY #1
  LDA #0
  CPX #62
  BCS sin_sign
  DEY
  LDA sintab,X
sin_sign:
  BIT $09
  BPL sin_rts
  EOR #$FF
  CLC
  ADC #1
  PHA
  TYA
  EOR #$FF
  ADC #0
  TAY
  PLA
sin_rts:
  RTS
sintab:
  .byte 0, 6, 13, 19, 25, 31, 38, 44, 50, 56, 62, 68
  .byte 74, 80, 86, 92, 98, 104, 109, 115, 121, 126, 132, 137
  .byte 142, 147, 152, 157, 162, 167, 172, 177, 181, 185, 190, 194
  .byte 198, 202, 206, 209, 213, 216, 220, 223, 226, 229, 231, 234
  .byte 237, 239, 241, 243, 245, 247, 248, 250, 251, 252, 253, 254
  .byte 255, 255

; Set the steps for angle A: $04/$05 = its cosine, $06/$07 = its sine, x 256.
; Clobbers A, X, Y and $09.
steps:
  PHA
  JSR sine
  STA $06
  STY $07
  PLA
  CLC
  ADC #64
  JSR sine
  STA $04
  STY $05
  RTS

; Step the sprite position a column right in the picture, or a row down.
; Both clobber A.
colstep:
  CLC
  LDA $00
  ADC $04
  STA $00
  LDA $01
  ADC $05
  STA $01
  SEC
  LDA $02
  SBC $06
  STA $02
  LDA $03
  SBC $07
  STA $03
  RTS
rowstep:
  CLC
  LDA $00
  ADC $06
  STA $00
  LDA $01
  ADC $07
  STA $01
  CLC
  LDA $02
  ADC $04
  STA $02
  LDA $03
  ADC $05
  STA $03
step_rts:
  RTS

; SPRTURN: turn sprite A clockwise by Y/256 of a turn into turned picture X.
; It walks the picture and finds the sprite pixel under each one, in 1/512
; pixel. $00/$01 = sprite column, $02/$03 = sprite row, $04-$07 = the steps,
; $08 = sprite offset (low), $09 = the byte moved. The registers that moving
; one byte leaves idle hold the rest: MMPAL = sprite offset (high), MMDST =
; picture offset, MMROWS = rows left, MMSSTR and MMDSTR = $00-$03 at the start
; of the row, MMKEY = the angle, then the left pixel of a pair.
sprturn:
  CPX #64
  BCS step_rts
  STX $00
  TAX
  JSR spraddr
  BCS step_rts
  LDA MMOFF
  STA $08
  LDA MMOFF+1
  STA MMPAL
  LDA $00
  JSR trnaddr
  LDA MMOFF
  STA MMDST
  LDA MMOFF+1
  STA MMDST+1
  JSR onebyte
  STY MMKEY
; Start at the center, 8 pixels in, and go back 23 half pixels each way, which
; is forward at the opposite angle. onebyte left A at 0.
  STA $00
  STA $02
  LDA #$10
  STA $01
  STA $03
  TYA
  EOR #$80
  JSR steps
  LDX #23
spt_back:
  JSR colstep
  JSR rowstep
  DEX
  BNE spt_back
  LDA MMKEY
  JSR steps
  ASL $04
  ROL $05
  ASL $06
  ROL $07
  LDA #24
  STA MMROWS
spt_row:
  LDX #3
spt_save:
  LDA $00,X
  STA MMSSTR,X
  DEX
  BPL spt_save
  INX
spt_pixel:
  LDY #0
  LDA $01
  ORA $03
  CMP #32
  BCS spt_put
  LDA $03
  AND #$1E
  ASL A
  ASL A
  ORA $08
  STA $09
  LDA $01
  LSR A
  LSR A
  ORA $09
  STA MMOFF
  LDA MMPAL
  STA MMOFF+1
  LDA #1
  STA MMCMD
  LDA $09
  BCS spt_low
  LSR A
  LSR A
  LSR A
  LSR A
spt_low:
  AND #$0F
  TAY
; Y is the pixel. An even column waits for the one that shares its byte.
spt_put:
  TXA
  LSR A
  TYA
  BCS spt_odd
  ASL A
  ASL A
  ASL A
  ASL A
  STA MMKEY
  BCC spt_next
spt_odd:
  ORA MMKEY
  STA $09
  LDA MMDST
  STA MMOFF
  LDA MMDST+1
  STA MMOFF+1
  LDA #0
  STA MMCMD
  INC MMDST
  BNE spt_next
  INC MMDST+1
spt_next:
  JSR colstep
  INX
  CPX #24
  BNE spt_pixel
  LDX #3
spt_load:
  LDA MMSSTR,X
  STA $00,X
  DEX
  BPL spt_load
  JSR rowstep
  DEC MMROWS
  BEQ spt_done
  JMP spt_row
spt_done:
  CLC
  RTS

; Recorded sound (ADR 0122). WAVPLAY opens the file named at $0E/$0F and hands
; it to the sound device, which plays it to its end by itself. It reads the
; header of a .wav file: PCM of 8 or 16 bits, mono or stereo, 4,000 to 44,100
; Hz. Any other file is for the device to take as an MP3 or refuse (ADR 0126). C=1 and an error code in A when it cannot, with the file closed
; and the sample channel as it was. Clobbers A, X, Y, $00-$09 and $0400-$04FF.
; $00/$01 = rate, $04-$07 = bytes left in the chunk, $08 = SMPCTL, 0 until the
; format is known.
FILECMD = $08C0
FILEERR = $08C1
FILEHND = $08C2
FILEMOD = $08C3
FILEPTH = $08C4
FILEBUF = $08C6
FILECNT = $08C8
SMPCTL  = $0940
SMPPER  = $0942
SMPCMD  = $0948
SMPHND  = $094B
SMPSIZE = $094C
IOBUF   = $0400

* = $EA73
  JMP wavplay
  JMP wavstop

* = $F69F
wavplay:
  LDA $0E
  STA FILEPTH
  LDA $0F
  STA FILEPTH+1
  LDX #0
  STX $08
  STX FILEMOD
  STX FILEBUF
  STX FILECNT+1
  LDA #>IOBUF
  STA FILEBUF+1
  INX               ; 1, open
  STX FILECMD
  LDA FILEERR
  BEQ wv_open
  SEC
  RTS
wv_open:
  LDY #12
  JSR wv_read
  JSR wv_is         ; RIFF; X = 0
  BEQ wv_riff
  JMP wv_mp3
wv_riff:
  LDY #8
  JSR wv_id         ; WAVE
  BNE wv_no         ; out of reach of wv_inval, so by way of another
wv_chunk:
  LDY #8
  JSR wv_read
  LDX #3
wv_size:
  LDA IOBUF+4,X
  STA $04,X
  STA SMPSIZE,X
  DEX
  BPL wv_size
  LDX #8
  JSR wv_is         ; fmt
  BEQ wv_fmt
  LDX #12
  JSR wv_is         ; data
  BEQ wv_data
; Read past the chunk, by 254 bytes at a time and then by 2, which takes the
; byte that pads an odd one and leaves -1.
wv_skip:
  LDY #2
  LDA $07
  BMI wv_chunk
  ORA $06
  ORA $05
  BEQ wv_near
  LDY #254
wv_near:
  ORA $04
  BEQ wv_chunk
  JSR wv_part
  BEQ wv_skip

wv_fmt:
  LDY #16
  JSR wv_part
  LDA IOBUF+1
  ORA IOBUF+3
  ORA IOBUF+6
  ORA IOBUF+7
  ORA IOBUF+15
wv_no:
  BNE wv_inval
  LDX IOBUF         ; 1 is PCM
  DEX
  BNE wv_inval
  LDA IOBUF+14      ; bits: 8 gives 0 and 16 gives $18
  EOR #8
  BEQ wv_width
  CMP #$18
  BNE wv_inval
  LSR A
  LSR A
  LSR A             ; SMPRUN and SMP16
wv_width:
  ORA #1
  LDX IOBUF+2       ; channels
  DEX
  BEQ wv_mono
  DEX
  BNE wv_inval
  ORA #4
wv_mono:
  STA $08
  LDA IOBUF+4
  STA $00
  CMP #$A0          ; 4,000 is $0FA0
  LDA IOBUF+5
  STA $01
  SBC #$0F
  BCC wv_inval
  LDA #$44          ; 44,100 is $AC44
  CMP $00
  LDA #$AC
  SBC $01
  BCS wv_skip
wv_inval:
  JSR wv_wrong      ; does not come back

wv_data:
  LDA $08
  BEQ wv_inval
  LDA FILEHND
  STA SMPHND
; Hold the channel, so that nothing of the file is taken in the old format.
  LDY SMPCTL
  STX SMPCTL        ; X = 16 has none of its bits
  LDA #3            ; play the file
  STA SMPCMD
  LDA SMPCMD
  BEQ wv_taken
  STY SMPCTL
  BNE wv_inval
; The period is 1,023,000 * 256 ($0F9C1800) / rate, in 1/256 cycles.
wv_taken:
  STA $04
  LDA #$18
  STA $05
  LDA #$9C
  STA $06
  LDA #$0F
  STA $07
  JSR udiv
  LDA $04
  STA SMPPER
  LDA $05
  STA SMPPER+1
  LDA $08
  STA SMPCTL
  CLC
  RTS

; Not a RIFF file. The device takes it when it is an MP3, and sets the format
; and the period itself (ADR 0126).
wv_mp3:
  LDA FILEHND
  STA SMPHND
  LDA #4
  STA SMPCMD
  LDA SMPCMD
  BNE wv_inval
  CLC
  RTS

* = $E9C2
; WAVSTOP: drop what the sample channel plays. Clobbers A.
wavstop:
  LDA #2
  STA SMPCMD
  RTS

; Count Y bytes off the size of the chunk and read them.
wv_part:
  STY $09
  SEC
  LDA $04
  SBC $09
  STA $04
  LDX #$FD          ; $05 to $07, as $08,X wraps in zero page
wv_borrow:
  LDA $08,X
  SBC #0
  STA $08,X
  INX
  BNE wv_borrow

; Read Y bytes to IOBUF. When they are not all there, close the file and
; return from WAVPLAY with the error. Keeps Y. X = 0 and Z=1. The count's
; high byte stays 0, as Y is all that is ever asked for.
wv_read:
  STY FILECNT
  LDA #2            ; read
  STA FILECMD
  LDX FILEERR
  BNE wv_fail
  CPY FILECNT
  BEQ wv_done
wv_wrong:
  LDX #22           ; EINVAL
wv_fail:
  PLA               ; the caller does not go on
  PLA
; Close the file and return the error X from WAVPLAY.
wv_close:
  LDA #4            ; close
  STA FILECMD
  TXA
  SEC
wv_done:
  RTS

; Z=1 when the four bytes at IOBUF (wv_id: at IOBUF+Y) are name X of the
; table. X then points at the next name.
wv_is:
  LDY #0
wv_id:
  LDA wv_names,X
  CMP IOBUF,Y
  BNE wv_done
  INX
  INY
  TYA
  AND #3
  BNE wv_id
  RTS
wv_names:
  .text "RIFFWAVEfmt data"
