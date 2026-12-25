; shapes.s: hires shapes for C (ADR 0118). It is apart from kernal.s so that
; only the programs that use it hold it and FPOLY's 256-byte work area.

        .export _k_oval, _k_rect, _k_frect, _k_poly, _k_fpoly
        .import popa, popax

KOVAL    = $E3F1
KRECT    = $E3F4
KFRECT   = $E3F7
KPOLY    = $E3FA
KFPOLY   = $E3FD
BITX     = $12
LINEX1   = $14
LINEY1   = $16
POLYPTR  = $16
POLYWRK  = $18
OVALRX   = $18
OVALRY   = $1A

.bss
color:  .res 1
row:    .res 1
work:   .res 256

.code

; void __fastcall__ k_oval (int x, unsigned char y, unsigned char rx, unsigned char ry, unsigned char color);
_k_oval:
        sta     color
        jsr     popa
        sta     OVALRY
        jsr     popa
        sta     OVALRX
        jsr     start
        jmp     KOVAL

; void __fastcall__ k_rect (int x0, unsigned char y0, int x1, unsigned char y1, unsigned char color);
_k_rect:
        jsr     corners
        jmp     KRECT

; void __fastcall__ k_frect (the same);
_k_frect:
        jsr     corners
        jmp     KFRECT

corners:
        sta     color
        jsr     popa
        sta     LINEY1
        jsr     popax
        sta     LINEX1
        stx     LINEX1+1
; Pop y, then x, and load the registers.
start:
        jsr     popa
        sta     row
        jsr     popax
        sta     BITX
        stx     BITX+1
        ldy     row
        lda     color
        rts

; void __fastcall__ k_poly (const int* pts, unsigned char n, unsigned char color);
_k_poly:
        jsr     points
        jmp     KPOLY

; unsigned char __fastcall__ k_fpoly (const int* pts, unsigned char n, unsigned char color);
_k_fpoly:
        jsr     points
        ldx     #<work
        stx     POLYWRK
        ldx     #>work
        stx     POLYWRK+1
        jsr     KFPOLY
        ldx     #0
        txa
        bcc     done
        lda     #$FF
done:   rts

points:
        sta     color
        jsr     popa
        sta     row
        jsr     popax
        sta     POLYPTR
        stx     POLYPTR+1
        ldy     row
        lda     color
        rts
