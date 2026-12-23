; sprites.s: sprites for C (ADR 0119, ADR 0120). It is apart from kernal.s so that only
; the programs that use it hold it.

        .export _k_sprput, _k_sprplot, _k_sprdraw, _k_sprturn, _k_trndraw
        .import popa, popax

KTRNDRAW = $EDF1
KSPRTURN = $EDF4
KSPRPUT  = $EDF7
KSPRPLOT = $EDFA
KSPRDRAW = $EDFD
BITX     = $12
LINPTR   = $16

.bss
color:  .res 1
row:    .res 1
turned: .res 1          ; 1 for a turned picture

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

; unsigned char __fastcall__ k_sprturn (unsigned char n, unsigned char pic, unsigned char angle);
_k_sprturn:
        sta     row
        jsr     popa            ; pic
        pha
        jsr     popa            ; n
        tay
        pla
        tax
        tya
        ldy     row
        jsr     KSPRTURN
        jmp     result

; unsigned char __fastcall__ k_sprdraw (unsigned char n, int x, int y, unsigned char attr);
; unsigned char __fastcall__ k_trndraw (unsigned char pic, int x, int y, unsigned char attr);
; SPRDRAW takes rows -15 to 199 in one byte, and TRNDRAW -19 to 203; any other
; goes to the row after the last, where nothing is drawn.
_k_sprdraw:
        ldy     #0
        beq     draw
_k_trndraw:
        ldy     #1
draw:   sty     turned
        sta     color
        jsr     popax           ; y
        ldy     turned
        cpx     #0
        beq     below
        cpx     #$FF
        bne     off
        cmp     first,y
        bcs     keep
off:    lda     past,y
below:  cmp     past,y
        bcc     keep
        lda     past,y
keep:   sta     row
        jsr     popax           ; x
        sta     BITX
        stx     BITX+1
        jsr     popa            ; n or pic
        ldx     color
        ldy     row
        lsr     turned
        bcs     pict
        jsr     KSPRDRAW
        jmp     result
pict:   jsr     KTRNDRAW
        jmp     result

.rodata
first:  .byte   $F1, $ED        ; the topmost row, -15 or -19
past:   .byte   200, 204
