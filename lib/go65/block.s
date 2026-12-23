; block.s: block copy, fill and rectangles for C (ADR 0116). It is apart from
; kernal.s so that only the programs that use it hold it.

        .export _mm_rect, _mm_rectkey, _k_mcopy, _k_mfill
        .import popa, popax

KMCOPY   = $E406
KMFILL   = $E409
LINLEN   = $14
LINPTR   = $16
BLKDST   = $18
MMROWS   = $0860
MMSSTR   = $0861
MMDSTR   = $0863
MMKEY    = $0865
MMOFF    = $0882
MMBANK   = $0884
MMLEN    = $0885
MMCMD    = $0887
MMDST    = $0889
MMDBANK  = $088B

.bss
tmp1:   .res 1

.code

; unsigned char __fastcall__ mm_rect (unsigned char bank, unsigned off, unsigned stride, unsigned char dbank, unsigned dst, unsigned dstride, unsigned width, unsigned char rows);
; unsigned char __fastcall__ mm_rectkey (..., unsigned char rows, unsigned char key);
_mm_rectkey:
        sta     MMKEY
        jsr     popa
        ldy     #8
        bne     rect
_mm_rect:
        ldy     #7
rect:
        sty     tmp1
        sta     MMROWS
        jsr     popax
        sta     MMLEN
        stx     MMLEN+1
        jsr     popax
        sta     MMDSTR
        stx     MMDSTR+1
        jsr     popax
        sta     MMDST
        stx     MMDST+1
        jsr     popa
        sta     MMDBANK
        jsr     popax
        sta     MMSSTR
        stx     MMSSTR+1
        jsr     popax
        sta     MMOFF
        stx     MMOFF+1
        jsr     popa
        sta     MMBANK
        lda     tmp1
        sta     MMCMD
        lda     MMCMD
        ldx     #0
        rts

; void __fastcall__ k_mcopy (void* dst, const void* src, unsigned len);
_k_mcopy:
        sta     LINLEN
        stx     LINLEN+1
        jsr     popax
        sta     LINPTR
        stx     LINPTR+1
        jsr     popax
        sta     BLKDST
        stx     BLKDST+1
        jmp     KMCOPY

; void __fastcall__ k_mfill (void* dst, unsigned char value, unsigned len);
_k_mfill:
        sta     LINLEN
        stx     LINLEN+1
        jsr     popa
        sta     tmp1
        jsr     popax
        sta     BLKDST
        stx     BLKDST+1
        lda     tmp1
        jmp     KMFILL
