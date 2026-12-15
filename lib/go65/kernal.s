; kernal.s: C wrappers for the go65 kernal jump table (ADR 0071).
;
; Each wrapper moves its C arguments into the registers and zero-page
; slots include/kernal.asm documents, then JSRs or JMPs the entry. The
; kernal clobbers $00-$09 and some named slots, all below $C0, so cc65's
; zero page ($C0-$FF) and the C stack survive every call.

        .export _k_text, _k_graph, _k_bcls, _k_bcopy, _k_cls, _k_scroll
        .export _k_rscroll, _k_chrout, _k_cout, _k_plot, _k_setcol
        .export _k_getcol, _k_setpal, _k_getpal, _k_rnd, _k_rdkey
        .export _k_wait, _k_hplot, _k_hline, _k_hchar, _k_line, _k_wrap, _k_foval, _k_frame
        .export _k_umul, _k_smul, _k_udiv, _k_sdiv, _k_usqrt
        .export _mm_stash, _mm_fetch, _mm_fill, _mm_move, _mm_copy

        .import popa, popax
        .importzp sreg, ptr1

KRDKEY   = $FD0C
KUMUL    = $FFB0
KSMUL    = $FFB3
KUDIV    = $FFB6
KSDIV    = $FFB9
KUSQRT   = $FFBC
KFOVAL   = $FF00
KTEXT    = $FFC0
KGRAPH   = $FFC3
KBCLS    = $FFC6
KHPLOT   = $FFC9
KHLINE   = $FFCC
KWRAP    = $FFCF
KCHROUT  = $FFD2
KRSCROLL = $FFD5
KSETCOL  = $FFD8
KGETCOL  = $FFDB
KSETPAL  = $FFDE
KGETPAL  = $FFE1
KWAIT    = $FCA8
KRND     = $FFE4
KCOUT    = $FDED
KCLS     = $FFE7
KSCROLL  = $FFEA
KPLOT    = $FFED
KBCOPY   = $FFF0
KHCHAR   = $FFF3
KLINE    = $FFF6

MULA     = $00
MULB     = $02
PROD     = $04
PALPTR   = $0A
TXTPTR   = $0E
BITX     = $12
LINLEN   = $14
LINEX1   = $14
LINEY1   = $16
LINPTR   = $16
OVALRX   = $18
OVALRY   = $1A

MMMAIN   = $D080
MMOFF    = $D082
MMBANK   = $D084
MMLEN    = $D085
MMCMD    = $D087
MMFILL   = $D088
MMDST    = $D089
MMDBANK  = $D08B

.bss
tmp1:   .res 1
tmp2:   .res 1
tmp3:   .res 1

.code

; void k_text (void); and the other no-argument entries
_k_text:    jmp KTEXT
_k_graph:   jmp KGRAPH
_k_bcls:    jmp KBCLS
_k_bcopy:   jmp KBCOPY
_k_cls:     jmp KCLS
_k_scroll:  jmp KSCROLL
_k_rscroll: jmp KRSCROLL

; void __fastcall__ k_chrout (char c);  glyph at the cursor, no control codes
_k_chrout:  jmp KCHROUT

; void __fastcall__ k_cout (char c);  COUT: $0D new line, $08 back
_k_cout:    jmp KCOUT

; void __fastcall__ k_setcol (unsigned char packed);
_k_setcol:  jmp KSETCOL

; unsigned char k_getcol (void);
_k_getcol:
        jsr     KGETCOL
        ldx     #0
        rts

; unsigned char k_rnd (void);
_k_rnd:
        jsr     KRND
        ldx     #0
        rts

; unsigned char k_rdkey (void);  waits for a key, raw (Return is $0D)
_k_rdkey:
        jsr     KRDKEY
        ldx     #0
        rts

; void __fastcall__ k_wait (unsigned char jiffies);  A holds the argument
_k_wait:
        jsr     KWAIT
        rts

; void k_frame (void);  BRK: show the page and latch a pending key
_k_frame:
        brk
        rts

; void __fastcall__ k_plot (unsigned char x, unsigned char y);
_k_plot:
        sta     tmp1            ; y
        jsr     popa            ; x
        tax
        ldy     tmp1
        jmp     KPLOT

; void __fastcall__ k_setpal (unsigned char slot, const unsigned char* rgba);
_k_setpal:
        sta     PALPTR
        stx     PALPTR+1
        jsr     popa
        tax
        jmp     KSETPAL

; void __fastcall__ k_getpal (unsigned char slot, unsigned char* rgba);
_k_getpal:
        sta     PALPTR
        stx     PALPTR+1
        jsr     popa
        tax
        jmp     KGETPAL

; void __fastcall__ k_hplot (unsigned x, unsigned char y, unsigned char color);
_k_hplot:
        sta     tmp1            ; color
        jsr     popa
        sta     tmp2            ; y
        jsr     popax
        sta     BITX
        stx     BITX+1
        ldy     tmp2
        lda     tmp1
        jmp     KHPLOT

; void __fastcall__ k_hline (unsigned x, unsigned char y, const void* src, unsigned len);
_k_hline:
        sta     LINLEN
        stx     LINLEN+1
        jsr     popax
        sta     LINPTR
        stx     LINPTR+1
        jsr     popa
        sta     tmp2            ; y
        jsr     popax
        sta     BITX
        stx     BITX+1
        ldy     tmp2
        jmp     KHLINE

; void __fastcall__ k_hchar (unsigned x, unsigned char y, char c);
_k_hchar:
        sta     tmp1            ; glyph
        jsr     popa
        sta     tmp2            ; y
        jsr     popax
        sta     BITX
        stx     BITX+1
        ldy     tmp2
        lda     tmp1
        jmp     KHCHAR

; void __fastcall__ k_line (unsigned x0, unsigned char y0, unsigned x1, unsigned char y1, unsigned char color);
_k_line:
        sta     tmp1            ; color
        jsr     popa
        sta     LINEY1
        jsr     popax
        sta     LINEX1
        stx     LINEX1+1
        jsr     popa
        sta     tmp2            ; y0
        jsr     popax
        sta     BITX
        stx     BITX+1
        ldy     tmp2
        lda     tmp1
        jmp     KLINE

; void __fastcall__ k_wrap (const char* s, unsigned char x, unsigned char y, unsigned char lastcol);
_k_wrap:
        sta     tmp1            ; last column, 0 for 79
        jsr     popa
        sta     tmp2            ; y
        jsr     popa
        sta     tmp3            ; x
        jsr     popax
        sta     TXTPTR
        stx     TXTPTR+1
        ldx     tmp3
        ldy     tmp2
        lda     tmp1
        jmp     KWRAP

; void __fastcall__ k_foval (unsigned x, unsigned char y, unsigned char rx, unsigned char ry, unsigned char color);
_k_foval:
        sta     tmp1            ; color
        jsr     popa
        sta     OVALRY
        jsr     popa
        sta     OVALRX
        lda     #0
        sta     OVALRX+1
        jsr     popa
        sta     tmp2            ; y
        jsr     popax
        sta     BITX
        stx     BITX+1
        ldy     tmp2
        lda     tmp1
        jmp     KFOVAL

; unsigned long __fastcall__ k_umul (unsigned a, unsigned b);
_k_umul:
        sta     MULB
        stx     MULB+1
        jsr     popax
        sta     MULA
        stx     MULA+1
        jsr     KUMUL
retprod:
        lda     PROD+2
        sta     sreg
        lda     PROD+3
        sta     sreg+1
        lda     PROD
        ldx     PROD+1
        rts

; long __fastcall__ k_smul (int a, int b);
_k_smul:
        sta     MULB
        stx     MULB+1
        jsr     popax
        sta     MULA
        stx     MULA+1
        jsr     KSMUL
        jmp     retprod

; Divide: the dividend comes off the C stack as a long (4 bytes, low first),
; the divisor in A/X. Returns the quotient in A/X and the remainder at
; *rem when rem is not NULL. A zero divisor returns $FFFF and leaves *rem.
;
; unsigned __fastcall__ k_udiv (unsigned long n, unsigned d, unsigned* rem);
; int      __fastcall__ k_sdiv (long n, int d, int* rem);
_k_udiv:
        ldy     #<KUDIV
        bne     divide          ; KUDIV and KSDIV lows are nonzero
_k_sdiv:
        ldy     #<KSDIV
divide:
        sty     divcall+1
        sta     remptr
        stx     remptr+1
        jsr     popax           ; d
        sta     MULA
        stx     MULA+1
        jsr     popax           ; n low word
        sta     PROD
        stx     PROD+1
        jsr     popax           ; n high word
        sta     PROD+2
        stx     PROD+3
divcall:
        jsr     KUDIV           ; low byte patched for SDIV
        bcs     divzero
        lda     remptr
        ora     remptr+1
        beq     divdone
        lda     remptr
        sta     ptr1
        lda     remptr+1
        sta     ptr1+1
        ldy     #0
        lda     PROD+2
        sta     (ptr1),y
        iny
        lda     PROD+3
        sta     (ptr1),y
divdone:
        lda     PROD
        ldx     PROD+1
        rts
divzero:
        lda     #$FF
        tax
        rts

; unsigned __fastcall__ k_usqrt (unsigned n);
_k_usqrt:
        sta     MULA
        stx     MULA+1
        jsr     KUSQRT
        lda     MULA
        ldx     MULA+1
        rts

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

.bss
remptr: .res 2
