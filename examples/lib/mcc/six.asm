.include "/lib/mcc/sixsys.asm"
KBRA = $D1
KBRX = $D2
KBRY = $D3
KBRH = $D4
KBRQ = $D5
KBTP = $D6
.need F_k_text
F_k_text:
JMP $FFC0
.need F_k_graph
F_k_graph:
JMP $FFC3
.need F_k_bcls
F_k_bcls:
JMP $FFC6
.need F_k_bcopy
F_k_bcopy:
JMP $FFF0
.need F_k_cls
F_k_cls:
JMP $FFE7
.need F_k_scroll
F_k_scroll:
JMP $FFEA
.need F_k_rscroll
F_k_rscroll:
JMP $FFD5
.need F_k_wavstop
F_k_wavstop:
JMP $EA76
.need F_k_frame
F_k_frame:
BRK
RTS
.need F_k_chrout
F_k_chrout:
JSR KBGO
 .byte $02, $D1, $D4, $D2, $FF
.need F_k_cout
F_k_cout:
JSR KBGO
 .byte $02, $D1, $D4, $ED, $FD
.need F_k_setcol
F_k_setcol:
JSR KBGO
 .byte $02, $D1, $D4, $D8, $FF
.need F_k_wait
F_k_wait:
JSR KBGO
 .byte $02, $D1, $D4, $A8, $FC
.need F_k_getcol
F_k_getcol:
JSR KBGO
 .byte $00, $DB, $FF
.need F_k_rnd
F_k_rnd:
JSR KBGO
 .byte $00, $E4, $FF
.need F_k_rdkey
F_k_rdkey:
JSR KBGO
 .byte $00, $0C, $FD
.need F_k_plot
F_k_plot:
JSR KBGO
 .byte $04, $D3, $D4, $D2, $D4, $ED, $FF
.need F_k_setpal
F_k_setpal:
JSR KBGO
 .byte $04, $0A, $0B, $D2, $D4, $DE, $FF
.need F_k_getpal
F_k_getpal:
JSR KBGO
 .byte $04, $0A, $0B, $D2, $D4, $E1, $FF
.need F_k_hplot
F_k_hplot:
JSR KBGO
 .byte $06, $D1, $D4, $D3, $D4, $12, $13, $C9, $FF
.need F_k_hchar
F_k_hchar:
JSR KBGO
 .byte $06, $D1, $D4, $D3, $D4, $12, $13, $F3, $FF
.need F_k_hline
F_k_hline:
JSR KBGO
 .byte $08, $14, $15, $16, $17, $D3, $D4, $12, $13, $CC, $FF
.need F_k_line
F_k_line:
JSR KBGO
 .byte $0A, $D1, $D4, $16, $D4, $14, $15, $D3, $D4, $12, $13, $F6, $FF
.need F_k_rect
F_k_rect:
JSR KBGO
 .byte $0A, $D1, $D4, $16, $D4, $14, $15, $D3, $D4, $12, $13, $F4, $E3
.need F_k_frect
F_k_frect:
JSR KBGO
 .byte $0A, $D1, $D4, $16, $D4, $14, $15, $D3, $D4, $12, $13, $F7, $E3
.need F_k_foval
F_k_foval:
JSR KBGO
 .byte $0A, $D1, $D4, $1A, $D4, $18, $19, $D3, $D4, $12, $13, $00, $FF
.need F_k_oval
F_k_oval:
JSR KBGO
 .byte $0A, $D1, $D4, $1A, $D4, $18, $19, $D3, $D4, $12, $13, $F1, $E3
.need F_k_poly
F_k_poly:
JSR KBGO
 .byte $06, $D1, $D4, $D3, $D4, $16, $17, $FA, $E3
.need F_k_fpoly
F_k_fpoly:
JSR KBGOC
 .byte $06, $D1, $D4, $D3, $D4, $16, $17, <KBFPOLY, >KBFPOLY
.need KBFPOLY
KBFPOLY:
LDX MCSP
STX $18
LDX MCSP+1
DEX
STX $19
JMP $E3FD
.need F_k_wrap
F_k_wrap:
JSR KBGO
 .byte $08, $D1, $D4, $D3, $D4, $D2, $D4, $0E, $0F, $CF, $FF
.need F_k_print
F_k_print:
JSR KBGO
 .byte $02, $0E, $0F, $00, $E4
.need F_k_printn
F_k_printn:
JSR KBGO
 .byte $04, $14, $15, $0E, $0F, $03, $E4
.need F_k_mcopy
F_k_mcopy:
JSR KBGO
 .byte $06, $14, $15, $16, $17, $18, $19, $06, $E4
.need F_k_mfill
F_k_mfill:
JSR KBGO
 .byte $06, $14, $15, $D1, $D4, $18, $19, $09, $E4
.need F_k_sprput
F_k_sprput:
JSR KBGOC
 .byte $04, $16, $17, $D1, $D4, $F7, $ED
.need F_k_sprturn
F_k_sprturn:
JSR KBGOC
 .byte $06, $D3, $D4, $D2, $D4, $D1, $D4, $F4, $ED
.need F_k_sprplot
F_k_sprplot:
JSR KBGOC
 .byte $08, $D1, $D5, $D3, $D5, $D4, $D5, $D2, $D5, <KBPLOT, >KBPLOT
.need KBPLOT
KBPLOT:
LDA KBRH
CMP #$10
BCS KBPLOT1
CPY #$10
BCS KBPLOT1
TYA
ASL A
ASL A
ASL A
ASL A
ORA KBRH
TAY
LDA KBRA
JMP $EDFA
KBPLOT1:
RTS
.need F_k_sprdraw KBSPR1
F_k_sprdraw:
LDY #$00
LDA (MCSP),Y
STA KBRX
LDY #$02
LDA (MCSP),Y
STA KBRY
INY
LDA (MCSP),Y
STA KBRH
INY
LDA (MCSP),Y
STA $12
INY
LDA (MCSP),Y
STA $13
INY
LDA (MCSP),Y
STA KBRA
LDX KBRX
LDY KBRY
JSR KBDRAW
LDA #$00
STA MCACH
BCC KBSPR1
LDA #$FF
KBSPR1:
STA MCAC
RTS
.need F_k_trndraw
F_k_trndraw:
JSR KBGOC
 .byte $08, $D2, $D5, $D3, $D4, $12, $13, $D1, $D5, <KBTURN, >KBTURN
.need KBDRAW
KBDRAW:
LDA KBRH
BEQ KBDRAW2
CMP #$FF
BNE KBDRAW1
CPY #$F1
BCS KBDRAW3
KBDRAW1:
LDY #$C8
KBDRAW2:
CPY #$C8
BCC KBDRAW3
LDY #$C8
KBDRAW3:
LDA KBRA
JMP $EDFD
.need KBTURN
KBTURN:
LDA KBRH
BEQ KBTURN2
CMP #$FF
BNE KBTURN1
CPY #$ED
BCS KBTURN3
KBTURN1:
LDY #$CC
KBTURN2:
CPY #$CC
BCC KBTURN3
LDY #$CC
KBTURN3:
LDA KBRA
JMP $EDF1
.need F_k_smul
F_k_smul:
JSR KBSMUL
JMP KBLONG
.need KBSMUL
KBSMUL:
JSR KBGO
 .byte $04, $02, $03, $00, $01, $B3, $FF
.need F_k_udiv
F_k_udiv:
JSR KBUDIV
JMP KBREM
.need F_k_umul KBLONG KBQUOT F_k_sdiv KBREM
F_k_umul:
JSR KBUMUL
KBLONG:
LDA $06
STA MCHI
LDA $07
STA MCHI+1
KBQUOT:
LDA $04
STA MCAC
LDA $05
STA MCACH
RTS
F_k_sdiv:
JSR KBSDIV
KBREM:
LDA MCAC
BEQ KBREM1
STA MCACH
RTS
KBREM1:
LDA KBRH
ORA KBRQ
BEQ KBQUOT
LDY #$00
LDA $06
STA (KBRH),Y
INY
LDA $07
STA (KBRH),Y
JMP KBQUOT
.need KBUMUL
KBUMUL:
JSR KBGO
 .byte $04, $02, $03, $00, $01, $B0, $FF
.need KBUDIV
KBUDIV:
JSR KBGOC
 .byte $08, $D4, $D5, $00, $01, $04, $05, $06, $07, $B6, $FF
.need KBSDIV
KBSDIV:
JSR KBGOC
 .byte $08, $D4, $D5, $00, $01, $04, $05, $06, $07, $B9, $FF
.need F_k_usqrt
F_k_usqrt:
JSR KBSQRT
LDA $00
STA MCAC
LDA $01
STA MCACH
RTS
.need KBSQRT
KBSQRT:
JSR KBGO
 .byte $02, $00, $01, $BC, $FF
.need F_k_wavplay
F_k_wavplay:
JSR KBGO
 .byte $02, $0E, $0F, <KBWAV, >KBWAV
.need KBWAV
KBWAV:
JSR $EA73
BCS KBWAV1
LDA #$00
KBWAV1:
RTS
.need F_mm_fill
F_mm_fill:
JSR KBGO
 .byte $08, $88, $D4, $85, $86, $82, $83, $84, $D4, <KBMM2, >KBMM2
.need F_mm_move
F_mm_move:
JSR KBGO
 .byte $08, $85, $86, $89, $8A, $82, $83, $84, $D4, <KBMM3, >KBMM3
.need F_mm_copy
F_mm_copy:
JSR KBGO
 .byte $0A, $85, $86, $89, $8A, $8B, $D4, $82, $83, $84, $D4, <KBMM4, >KBMM4
.need F_mm_rect
F_mm_rect:
JSR KBGO
 .byte $10, $60, $D4, $85, $86, $63, $64, $89, $8A, $8B, $D4, $61, $62, $82, $83, $84, $D4, <KBMM7, >KBMM7
.need F_mm_rectkey
F_mm_rectkey:
JSR KBGO
 .byte $12, $65, $D4, $60, $D4, $85, $86, $63, $64, $89, $8A, $8B, $D4, $61, $62, $82, $83, $84, $D4, <KBMM8, >KBMM8
.need KBGOC KBGO KBCALL
KBGOC:
LDA #$01
BNE KBGO1
KBGO:
LDA #$00
KBGO1:
STA KBMODE
PLA
STA KBTP
PLA
STA KBTP+1
LDY #$01
LDA (KBTP),Y
STA KBCNT
DEY
KBGO2:
CPY KBCNT
BEQ KBGO4
INY
INY
LDA (KBTP),Y
TAX
DEY
DEY
LDA (MCSP),Y
INY
CPX #$60
BCC KBGO3
CPX #$90
BCS KBGO3
STA $0800,X
BCC KBGO2
KBGO3:
STA $00,X
JMP KBGO2
KBGO4:
INY
INY
LDA (KBTP),Y
STA KBCALL+1
INY
LDA (KBTP),Y
STA KBCALL+2
LDA KBRA
LDX KBRX
LDY KBRY
KBCALL:
JSR $0000
LDX KBMODE
BEQ KBGO5
LDA #$00
BCC KBGO5
LDA #$FF
KBGO5:
STA MCAC
LDA #$00
STA MCACH
RTS
.need KBMODE
KBMODE:
 .byte $00
.need KBCNT
KBCNT:
 .byte $00
.need KBMM2 KBMM3 KBMM4 KBMM7 KBMM8 KBMM
KBMM2:
LDA #$02
BNE KBMM
KBMM3:
LDA #$03
BNE KBMM
KBMM4:
LDA #$04
BNE KBMM
KBMM7:
LDA #$07
BNE KBMM
KBMM8:
LDA #$08
KBMM:
STA MCMMCMD
LDA MCMMCMD
RTS
.endneed
