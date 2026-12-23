; mm.s: the memory manager for C (ADR 0067). It is apart from kernal.s because
; the compiler tools use nothing else of the kernal.

        .export _mm_stash, _mm_fetch, _mm_fill, _mm_move, _mm_copy
        .import popa, popax

MMMAIN   = $0880
MMOFF    = $0882
MMBANK   = $0884
MMLEN    = $0885
MMCMD    = $0887
MMFILL   = $0888
MMDST    = $0889
MMDBANK  = $088B

.bss
tmp1:   .res 1

.code

; Memory manager (ADR 0067). Each returns MMCMD after the command: 0 done,
; $FF refused.
;
; unsigned char __fastcall__ mm_stash (const void* main, unsigned char bank, unsigned off, unsigned len);
; unsigned char __fastcall__ mm_fetch (void* main, unsigned char bank, unsigned off, unsigned len);
_mm_stash:
        ldy     #0
        beq     mmxfer
_mm_fetch:
        ldy     #1
mmxfer:
        sty     tmp1
        sta     MMLEN
        stx     MMLEN+1
        jsr     popax
        sta     MMOFF
        stx     MMOFF+1
        jsr     popa
        sta     MMBANK
        jsr     popax
        sta     MMMAIN
        stx     MMMAIN+1
mmrun:
        lda     tmp1
        sta     MMCMD
        lda     MMCMD
        ldx     #0
        rts

; unsigned char __fastcall__ mm_fill (unsigned char bank, unsigned off, unsigned len, unsigned char value);
_mm_fill:
        sta     MMFILL
        jsr     popax
        sta     MMLEN
        stx     MMLEN+1
        jsr     popax
        sta     MMOFF
        stx     MMOFF+1
        jsr     popa
        sta     MMBANK
        lda     #2
        sta     tmp1
        bne     mmrun

; unsigned char __fastcall__ mm_move (unsigned char bank, unsigned src, unsigned dst, unsigned len);
_mm_move:
        sta     MMLEN
        stx     MMLEN+1
        jsr     popax
        sta     MMDST
        stx     MMDST+1
        jsr     popax
        sta     MMOFF
        stx     MMOFF+1
        jsr     popa
        sta     MMBANK
        lda     #3
        sta     tmp1
        bne     mmrun

; unsigned char __fastcall__ mm_copy (unsigned char bank, unsigned src, unsigned char dbank, unsigned dst, unsigned len);
_mm_copy:
        sta     MMLEN
        stx     MMLEN+1
        jsr     popax
        sta     MMDST
        stx     MMDST+1
        jsr     popa
        sta     MMDBANK
        jsr     popax
        sta     MMOFF
        stx     MMOFF+1
        jsr     popa
        sta     MMBANK
        lda     #4
        sta     tmp1
        bne     mmrun
