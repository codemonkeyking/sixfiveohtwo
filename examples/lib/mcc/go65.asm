; go65.asm - the kernal bindings for mini-C (ADR 0123).
;
; Included by the program mcc writes when the source includes <go65.h>. The
; arguments are on the soft stack as crt.asm says, a word each and a long two,
; the last one at MCSP. Most functions are a table for KBGO: the number of
; argument bytes, where each goes from MCSP up, and the kernal entry. A place
; from $60 to $8F is a memory manager register in $0860-$088F, and any other is
; in zero page. The kernal keeps to zero page below $C0.

.include "/lib/mcc/go65sys.asm"

KBRA    = $D1 ; loaded into A, X and Y before the call
KBRX    = $D2
KBRY    = $D3
KBRH    = $D4 ; a high byte that is not needed, or one for a stub
KBRQ    = $D5 ; the same
KBTP    = $D6 ; the table

; KBGO returns what the entry leaves in A. KBGOC returns 0, or $FF when the
; entry sets carry. Both return to the caller of the function.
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
KBMODE:
  .byte $00
KBCNT:
  .byte $00

; void k_text(void)
F_k_text:
  JMP $FFC0
; void k_graph(void)
F_k_graph:
  JMP $FFC3
; void k_bcls(void)
F_k_bcls:
  JMP $FFC6
; void k_bcopy(void)
F_k_bcopy:
  JMP $FFF0
; void k_cls(void)
F_k_cls:
  JMP $FFE7
; void k_scroll(void)
F_k_scroll:
  JMP $FFEA
; void k_rscroll(void)
F_k_rscroll:
  JMP $FFD5
; void k_wavstop(void)
F_k_wavstop:
  JMP $EA76
; void k_frame(void)
F_k_frame:
  BRK
  RTS
; void k_chrout(char c)
F_k_chrout:
  JSR KBGO
  .byte $02, $D1, $D4, $D2, $FF
; void k_cout(char c)
F_k_cout:
  JSR KBGO
  .byte $02, $D1, $D4, $ED, $FD
; void k_setcol(unsigned char packed)
F_k_setcol:
  JSR KBGO
  .byte $02, $D1, $D4, $D8, $FF
; void k_wait(unsigned char jiffies)
F_k_wait:
  JSR KBGO
  .byte $02, $D1, $D4, $A8, $FC
; unsigned char k_getcol(void)
F_k_getcol:
  JSR KBGO
  .byte $00, $DB, $FF
; unsigned char k_rnd(void)
F_k_rnd:
  JSR KBGO
  .byte $00, $E4, $FF
; unsigned char k_rdkey(void)
F_k_rdkey:
  JSR KBGO
  .byte $00, $0C, $FD
; void k_plot(x, y)
F_k_plot:
  JSR KBGO
  .byte $04, $D3, $D4, $D2, $D4, $ED, $FF
; void k_setpal(slot, rgba)
F_k_setpal:
  JSR KBGO
  .byte $04, $0A, $0B, $D2, $D4, $DE, $FF
; void k_getpal(slot, rgba)
F_k_getpal:
  JSR KBGO
  .byte $04, $0A, $0B, $D2, $D4, $E1, $FF

; Hires. x goes to BITX ($12), the source to LINPTR ($16), the length to LINLEN ($14).
; void k_hplot(x, y, color)
F_k_hplot:
  JSR KBGO
  .byte $06, $D1, $D4, $D3, $D4, $12, $13, $C9, $FF
; void k_hchar(x, y, c)
F_k_hchar:
  JSR KBGO
  .byte $06, $D1, $D4, $D3, $D4, $12, $13, $F3, $FF
; void k_hline(x, y, src, len)
F_k_hline:
  JSR KBGO
  .byte $08, $14, $15, $16, $17, $D3, $D4, $12, $13, $CC, $FF
; void k_line(x0, y0, x1, y1, color)
F_k_line:
  JSR KBGO
  .byte $0A, $D1, $D4, $16, $D4, $14, $15, $D3, $D4, $12, $13, $F6, $FF
; void k_rect(x0, y0, x1, y1, color)
F_k_rect:
  JSR KBGO
  .byte $0A, $D1, $D4, $16, $D4, $14, $15, $D3, $D4, $12, $13, $F4, $E3
; void k_frect(x0, y0, x1, y1, color)
F_k_frect:
  JSR KBGO
  .byte $0A, $D1, $D4, $16, $D4, $14, $15, $D3, $D4, $12, $13, $F7, $E3
; void k_foval(x, y, rx, ry, color)
F_k_foval:
  JSR KBGO
  .byte $0A, $D1, $D4, $1A, $D4, $18, $19, $D3, $D4, $12, $13, $00, $FF
; void k_oval(x, y, rx, ry, color)
F_k_oval:
  JSR KBGO
  .byte $0A, $D1, $D4, $1A, $D4, $18, $19, $D3, $D4, $12, $13, $F1, $E3
; void k_poly(pts, n, color)
F_k_poly:
  JSR KBGO
  .byte $06, $D1, $D4, $D3, $D4, $16, $17, $FA, $E3
; unsigned char k_fpoly(pts, n, color)
F_k_fpoly:
  JSR KBGOC
  .byte $06, $D1, $D4, $D3, $D4, $16, $17, <KBFPOLY, >KBFPOLY
; FPOLY's 256-byte work area is the free soft stack below MCSP.
KBFPOLY:
  LDX MCSP
  STX $18
  LDX MCSP+1
  DEX
  STX $19
  JMP $E3FD

; Text and main memory.
; void k_wrap(s, x, y, lastcol)
F_k_wrap:
  JSR KBGO
  .byte $08, $D1, $D4, $D3, $D4, $D2, $D4, $0E, $0F, $CF, $FF
; void k_print(s)
F_k_print:
  JSR KBGO
  .byte $02, $0E, $0F, $00, $E4
; void k_printn(buf, len)
F_k_printn:
  JSR KBGO
  .byte $04, $14, $15, $0E, $0F, $03, $E4
; void k_mcopy(dst, src, len)
F_k_mcopy:
  JSR KBGO
  .byte $06, $14, $15, $16, $17, $18, $19, $06, $E4
; void k_mfill(dst, value, len)
F_k_mfill:
  JSR KBGO
  .byte $06, $14, $15, $D1, $D4, $18, $19, $09, $E4

; Sprites.
; unsigned char k_sprput(n, src)
F_k_sprput:
  JSR KBGOC
  .byte $04, $16, $17, $D1, $D4, $F7, $ED
; unsigned char k_sprturn(n, pic, angle)
F_k_sprturn:
  JSR KBGOC
  .byte $06, $D3, $D4, $D2, $D4, $D1, $D4, $F4, $ED
; unsigned char k_sprplot(n, x, y, color)
F_k_sprplot:
  JSR KBGOC
  .byte $08, $D1, $D5, $D3, $D5, $D4, $D5, $D2, $D5, <KBPLOT, >KBPLOT
; SPRPLOT takes the row and column in Y, a nibble each.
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
; unsigned char k_sprdraw(n, x, y, attr)
F_k_sprdraw:
; Programs draw many sprites a frame, so this one does without the table.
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
; unsigned char k_trndraw(pic, x, y, attr)
F_k_trndraw:
  JSR KBGOC
  .byte $08, $D2, $D5, $D3, $D4, $12, $13, $D1, $D5, <KBTURN, >KBTURN
; The entry takes rows -15 to 199 in a byte. Any other row goes to 200, off the page.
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
; The entry takes rows -19 to 203 in a byte. Any other row goes to 204, off the page.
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

; Arithmetic. The kernal's operands are at $00 and $02, and the product, or the
; dividend and then the quotient and remainder, at $04-$07.
; unsigned long k_umul(unsigned a, unsigned b)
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
KBUMUL:
  JSR KBGO
  .byte $04, $02, $03, $00, $01, $B0, $FF
; long k_smul(int a, int b)
F_k_smul:
  JSR KBSMUL
  JMP KBLONG
KBSMUL:
  JSR KBGO
  .byte $04, $02, $03, $00, $01, $B3, $FF
; unsigned k_udiv(unsigned long n, unsigned d, unsigned* rem)
F_k_udiv:
  JSR KBUDIV
  JMP KBREM
KBUDIV:
  JSR KBGOC
  .byte $08, $D4, $D5, $00, $01, $04, $05, $06, $07, $B6, $FF
; int k_sdiv(long n, int d, int* rem)
F_k_sdiv:
  JSR KBSDIV
; A zero divisor gives $FFFF and leaves *rem, and so does a null rem.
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
KBSDIV:
  JSR KBGOC
  .byte $08, $D4, $D5, $00, $01, $04, $05, $06, $07, $B9, $FF
; unsigned k_usqrt(unsigned n)
F_k_usqrt:
  JSR KBSQRT
  LDA $00
  STA MCAC
  LDA $01
  STA MCACH
  RTS
KBSQRT:
  JSR KBGO
  .byte $02, $00, $01, $BC, $FF

; unsigned char k_wavplay(path): 0, or the error code
F_k_wavplay:
  JSR KBGO
  .byte $02, $0E, $0F, <KBWAV, >KBWAV
KBWAV:
  JSR $EA73
  BCS KBWAV1
  LDA #$00
KBWAV1:
  RTS

; The memory manager: each stub stores its command, which reads back 0, or $FF
; when it was refused.
; unsigned char mm_fill(bank, off, len, value)
F_mm_fill:
  JSR KBGO
  .byte $08, $88, $D4, $85, $86, $82, $83, $84, $D4, <KBMM2, >KBMM2
; unsigned char mm_move(bank, src, dst, len)
F_mm_move:
  JSR KBGO
  .byte $08, $85, $86, $89, $8A, $82, $83, $84, $D4, <KBMM3, >KBMM3
; unsigned char mm_copy(bank, src, dbank, dst, len)
F_mm_copy:
  JSR KBGO
  .byte $0A, $85, $86, $89, $8A, $8B, $D4, $82, $83, $84, $D4, <KBMM4, >KBMM4
; unsigned char mm_rect(bank, off, stride, dbank, dst, dstride, width, rows)
F_mm_rect:
  JSR KBGO
  .byte $10, $60, $D4, $85, $86, $63, $64, $89, $8A, $8B, $D4, $61, $62, $82, $83, $84, $D4, <KBMM7, >KBMM7
; unsigned char mm_rectkey(bank, off, stride, dbank, dst, dstride, width, rows, key)
F_mm_rectkey:
  JSR KBGO
  .byte $12, $65, $D4, $60, $D4, $85, $86, $63, $64, $89, $8A, $8B, $D4, $61, $62, $82, $83, $84, $D4, <KBMM8, >KBMM8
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
