; sprites.s: sprites for C (ADR 0119). It is apart from kernal.s so that only
; the programs that use it hold it.

        .export _k_sprput, _k_sprplot, _k_sprdraw
        .import popa, popax

KSPRPUT  = $EDF7
KSPRPLOT = $EDFA
KSPRDRAW = $EDFD
BITX     = $12
LINPTR   = $16
OFFPAGE  = 200          ; a row where nothing is drawn

.bss
color:  .res 1
row:    .res 1

.code

; unsigned char __fastcall__ k_sprput (unsigned char n, const void* src);
_k_sprput:
        sta     LINPTR
        stx     LINPTR+1
        jsr     popa
        jsr     KSPRPUT

; Return 0, or $FF when carry is set.
result:
        ldx     #0
        txa
        bcc     done
        lda     #$FF
done:   rts

; unsigned char __fastcall__ k_sprplot (unsigned char n, unsigned char x, unsigned char y, unsigned char color);
_k_sprplot:
        sta     color
        jsr     popa            ; y
        sta     row
        jsr     popa            ; x
        pha
        jsr     popa            ; n
        tax
        pla
        cmp     #16
        bcs     result
        ldy     row
        cpy     #16
        bcs     result
        asl     row
        asl     row
        asl     row
        asl     row
        ora     row
        tay
        lda     color
        jsr     KSPRPLOT
        jmp     result

; unsigned char __fastcall__ k_sprdraw (unsigned char n, int x, int y, unsigned char attr);
; SPRDRAW takes rows -15 to 199 in one byte; any other goes to OFFPAGE.
_k_sprdraw:
        sta     color
        jsr     popax           ; y
        cpx     #0
        beq     below
        cpx     #$FF
        bne     off
        cmp     #$F1
        bcs     keep
off:    lda     #OFFPAGE
below:  cmp     #OFFPAGE
        bcc     keep
        lda     #OFFPAGE
keep:   sta     row
        jsr     popax           ; x
        sta     BITX
        stx     BITX+1
        jsr     popa            ; n
        ldx     color
        ldy     row
        jsr     KSPRDRAW
        jmp     result
