; TEXT $FFC0 GRAPH $FFC3 BCLS $FFC6 HPLOT $FFC9 HLINE $FFCC WRAP $FFCF CHROUT $FFD2
; RSCROLL $FFD5 SETCOL $FFD8 GETCOL $FFDB SETPAL $FFDE GETPAL $FFE1 RND $FFE4
; COUT $FDED CLS $FFE7 SCROLL $FFEA PLOT $FFED UMUL $FFB0 SMUL $FFB3 UDIV $FFB6
; SDIV $FFB9 USQRT $FFBC FOVAL $FF00 RDKEY $FD0C.

* = $F800
chrout:
  PHA
  LDA $25
  CMP #24
  BCC chrout_go
  JSR scroll
  LDA #23
  STA $25
chrout_go:
  LDA #0
  STA $01
  LDA $25
  STA $00
  ASL $00
  ROL $01
  ASL $00
  ROL $01
  ASL $00
  ROL $01
  ASL $00
  ROL $01
  LDA $00
  STA $04
  LDA $01
  STA $05
  ASL $00
  ROL $01
  ASL $00
  ROL $01
  CLC
  LDA $00
  ADC $04
  STA $00
  LDA $01
  ADC $05
  STA $01
  CLC
  LDA $00
  ADC $24
  STA $00
  LDA $01
  ADC #0
  STA $01
  CLC
  LDA $00
  STA $02
  LDA $01
  ADC #$04
  STA $03
  CLC
  LDA $02
  ADC #$80
  STA $04
  LDA $03
  ADC #$07
  STA $05
  PLA
  LDY #0
  STA ($02),Y
  LDA $26
  STA ($04),Y
  INC $24
  LDA $24
  CMP #80
  BCC chrout_out
  LDA #0
  STA $24
  INC $25
chrout_out:
  RTS

scroll:
  LDA #$50
  STA $00
  LDA #$04
  STA $01
  LDA #0
  STA $02
  LDA #$04
  STA $03
  LDA #$D0
  STA $04
  LDA #$0B
  STA $05
  LDA #$80
  STA $06
  LDA #$0B
  STA $07
  LDA #$30
  STA $08
  LDA #$07
  STA $09
scroll_copy:
  LDA $08
  ORA $09
  BEQ scroll_fill
  LDY #0
  LDA ($00),Y
  STA ($02),Y
  LDA ($04),Y
  STA ($06),Y
  INC $00
  BNE scroll_s1
  INC $01
scroll_s1:
  INC $02
  BNE scroll_s2
  INC $03
scroll_s2:
  INC $04
  BNE scroll_s3
  INC $05
scroll_s3:
  INC $06
  BNE scroll_s4
  INC $07
scroll_s4:
  LDA $08
  BNE scroll_dec
  DEC $09
scroll_dec:
  DEC $08
  JMP scroll_copy
scroll_fill:
  LDA #$30
  STA $00
  LDA #$0B
  STA $01
  LDA #$B0
  STA $02
  LDA #$12
  STA $03
  LDX #80
scroll_blank:
  LDA #$20
  LDY #0
  STA ($00),Y
  LDA $26
  STA ($02),Y
  INC $00
  BNE scroll_g
  INC $01
scroll_g:
  INC $02
  BNE scroll_c
  INC $03
scroll_c:
  DEX
  BNE scroll_blank
  RTS

rscroll:
  LDA #$2F
  STA $00
  LDA #$0B
  STA $01
  LDA #$7F
  STA $02
  LDA #$0B
  STA $03
  LDA #$AF
  STA $04
  LDA #$12
  STA $05
  LDA #$FF
  STA $06
  LDA #$12
  STA $07
  LDA #$30
  STA $08
  LDA #$07
  STA $09
rscroll_copy:
  LDA $08
  ORA $09
  BEQ rscroll_fill
  LDY #0
  LDA ($00),Y
  STA ($02),Y
  LDA ($04),Y
  STA ($06),Y
  LDA $00
  BNE rscroll_s1
  DEC $01
rscroll_s1:
  DEC $00
  LDA $02
  BNE rscroll_s2
  DEC $03
rscroll_s2:
  DEC $02
  LDA $04
  BNE rscroll_s3
  DEC $05
rscroll_s3:
  DEC $04
  LDA $06
  BNE rscroll_s4
  DEC $07
rscroll_s4:
  DEC $06
  LDA $08
  BNE rscroll_dec
  DEC $09
rscroll_dec:
  DEC $08
  JMP rscroll_copy
rscroll_fill:
  LDA #0
  STA $00
  LDA #$04
  STA $01
  LDA #$80
  STA $02
  LDA #$0B
  STA $03
  LDX #80
rscroll_blank:
  LDA #$20
  LDY #0
  STA ($00),Y
  LDA $26
  STA ($02),Y
  INC $00
  BNE rscroll_g
  INC $01
rscroll_g:
  INC $02
  BNE rscroll_c
  INC $03
rscroll_c:
  DEX
  BNE rscroll_blank
  RTS

cls:
  LDA #0
  STA $24
  STA $25
  STA $00
  LDA #$04
  STA $01
  LDA #$80
  STA $02
  LDA #$0B
  STA $03
  LDA #$80
  STA $08
  LDA #$07
  STA $09
cls_fill:
  LDA $08
  ORA $09
  BEQ cls_done
  LDA #$20
  LDY #0
  STA ($00),Y
  LDA $26
  STA ($02),Y
  INC $00
  BNE cls_g
  INC $01
cls_g:
  INC $02
  BNE cls_c
  INC $03
cls_c:
  LDA $08
  BNE cls_dec
  DEC $09
cls_dec:
  DEC $08
  JMP cls_fill
cls_done:
  RTS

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

setpal:
  TXA
  STA $08
  LDA #0
  STA $09
  ASL $08
  ROL $09
  ASL $08
  ROL $09
  CLC
  LDA $09
  ADC #$13
  STA $09
  LDY #0
setpal_copy:
  LDA ($0A),Y
  STA ($08),Y
  INY
  CPY #4
  BNE setpal_copy
  RTS

getpal:
  TXA
  STA $08
  LDA #0
  STA $09
  ASL $08
  ROL $09
  ASL $08
  ROL $09
  CLC
  LDA $09
  ADC #$13
  STA $09
  LDY #0
getpal_copy:
  LDA ($08),Y
  STA ($0A),Y
  INY
  CPY #4
  BNE getpal_copy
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


wrap_put:
  LDY #0
  LDA ($0E),Y
  BNE wrap_put1
  JMP wrap_out
wrap_put1:
  CMP #$0A
  BNE wrap_put2
  JMP wrap_next
wrap_put2:
  CMP #$20
  BNE wrap_put3
  JMP wrap_next
wrap_put3:
  LDA $24
  CMP $11
  BEQ wrap_p1
  BCC wrap_p1
  JSR wrap_cr
  LDA $25
  CMP #24
  BEQ wrap_rts
wrap_p1:
  LDA $25
  CMP #24
  BEQ wrap_rts
  LDY #0
  LDA ($0E),Y
  JSR chrout
  LDA $25
  CMP #24
  BEQ wrap_rts
  JSR wrap_fix
  JSR wrap_adv
  JMP wrap_put

wrap_len:
  LDA #0
  STA $08
  LDY #0
wrap_len1:
  LDA ($0E),Y
  BEQ wrap_lenr
  CMP #$0A
  BEQ wrap_lenr
  CMP #$20
  BEQ wrap_lenr
  INC $08
  INY
  BNE wrap_len1
wrap_lenr:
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

bcls:
  LDA $D014
  PHA
  LDA $D01C
  PHA
  LDA #0
  STA $D005
  STA $D054
  JSR bcls_fill
  STA $D055
  JSR bcls_fill
  PLA
  BMI bcls_p2
  STA $D054
  JMP bcls_wr
bcls_p2:
  STA $D055
bcls_wr:
  PLA
  BMI bcls_on
  STA $D004
  RTS
bcls_on:
  STA $D005
  RTS

bcls_fill:
  LDA #0
  STA $02
  LDA #$20
  STA $03
  LDA #0
  TAY
bcls_loop:
  LDA #0
  STA ($02),Y
  INY
  BNE bcls_loop
  INC $03
  LDA $03
  CMP #$A0
  BNE bcls_loop
  RTS

hplot:
  STA $00
  STY $01
  JSR bitaddr
  BCS hplot_rts
hplot_ok:
  LDA $D014
  PHA
  LDA $D01C
  PHA
  LDA $03
  AND #$80
  BEQ hplot_lo
  STA $D055
  LDA $03
  AND #$7F
  CLC
  ADC #$20
  STA $07
  LDA $02
  STA $06
  JMP hplot_st
hplot_lo:
  STA $D054
  LDA $02
  STA $06
  CLC
  LDA $03
  ADC #$20
  STA $07
hplot_st:
  LDA #0
  STA $D005
  LDA $00
  LDY #0
  STA ($06),Y
  PLA
  BMI hplot_rp
  STA $D054
  JMP hplot_rw
hplot_rp:
  STA $D055
hplot_rw:
  PLA
  BMI hplot_ron
  STA $D004
hplot_rts:
  RTS
hplot_ron:
  STA $D005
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

; COUT $FDED: CR ($0D) goes to column 0 of the next row, scrolling on the
; bottom row; BS ($08) moves back one cell, to column 79 of the row above
; at column 0. Both keep A. Any other byte goes to CHROUT as a glyph.
cout:
  CMP #$0D
  BEQ cout_cr
  CMP #$08
  BEQ cout_bs
  JMP chrout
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

* = $FD0C
rdkey:
  LDA $27
  AND #$7F
  LDX #0
  STX $27
  RTS

; Copy $14/$15 bytes from $16/$17 onto aux starting at (BITX, Y).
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
  LDA $D014
  PHA
  LDA $D01C
  PHA
  LDA #0
  STA $D005
  LDA $03
  AND #$80
  BEQ hline_lo
  STA $D055
  LDA $03
  AND #$7F
  CLC
  ADC #$20
  STA $07
  JMP hline_w0
hline_lo:
  STA $D054
  CLC
  LDA $03
  ADC #$20
  STA $07
hline_w0:
  LDA $02
  STA $06
hline_pix:
  LDA $14
  ORA $15
  BEQ hline_done
  LDA $03
  CMP #$FA
  BCS hline_done
  LDY #0
  LDA ($16),Y
  STA ($06),Y
  INC $16
  BNE hline_s1
  INC $17
hline_s1:
  INC $06
  BNE hline_s2
  INC $07
  LDA $07
  CMP #$A0
  BNE hline_s2
  STA $D055
  LDA #$20
  STA $07
hline_s2:
  INC $02
  BNE hline_s3
  INC $03
hline_s3:
  LDA $14
  BNE hline_s4
  DEC $15
hline_s4:
  DEC $14
  JMP hline_pix
hline_done:
  PLA
  BMI hline_rp
  STA $D054
  JMP hline_rw
hline_rp:
  STA $D055
hline_rw:
  PLA
  BMI hline_ron
  STA $D004
  RTS
hline_ron:
  STA $D005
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

; 32-bit $04-$07 / 16-bit $00/$01 -> quot $04/$05 rem $06/$07. C=1 if divisor 0.
udiv:
  LDA $00
  ORA $01
  BNE udiv_go
  SEC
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
