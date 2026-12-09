; Text kernal: CHROUT at $FFD2, RSCROLL at $FFD5, SETCOL at $FFD8, GETCOL at $FFDB,
; SETPAL at $FFDE, GETPAL at $FFE1, RND at $FFE4, COUT at $FDED, CLS at $FFE7,
; SCROLL at $FFEA, PLOT at $FFED. RDKEY at $FD0C. Cursor col $24, row $25, packed color $26.
; Key latch $27. Scratch $00-$09. Palette pointer $0A/$0B. RND seed $0C/$0D.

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
  STA $04
  LDA $03
  ADC #$D4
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
  LDA #$50
  STA $04
  LDA #$D8
  STA $05
  LDA #0
  STA $06
  LDA #$D8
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
  LDA #$30
  STA $02
  LDA #$DF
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
  LDA #$2F
  STA $04
  LDA #$DF
  STA $05
  LDA #$7F
  STA $06
  LDA #$DF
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
  LDA #0
  STA $02
  LDA #$D8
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
  STA $02
  LDA #$04
  STA $01
  LDA #$D8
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
  CPX #16
  BCS pal_out
  TXA
  ASL A
  ASL A
  STA $08
  LDA #$E0
  STA $09
  LDY #0
setpal_copy:
  LDA ($0A),Y
  STA ($08),Y
  INY
  CPY #4
  BNE setpal_copy
pal_out:
  RTS

getpal:
  CPX #16
  BCS pal_out
  TXA
  ASL A
  ASL A
  STA $08
  LDA #$E0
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

* = $FD0C
rdkey:
  LDA $27
  AND #$7F
  LDX #0
  STX $27
  RTS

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
  JMP chrout

* = $FFE7
  JMP cls

* = $FFEA
  JMP scroll

* = $FFED
  JMP plot
