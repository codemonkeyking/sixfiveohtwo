; include/kernal.asm — shared symbols for user programs (not firmware).
;
; rom/kernal.asm is the executable image at $F800. This file only names
; jump-table and RDKEY addresses plus well-known zero-page slots so
; examples can `.include "../include/kernal.asm"`.
;
; Three-letter names are mnemonics to the assembler and cannot be `=`
; labels. Use KCLS for CLS, KRND for RND, KRDKEY for a longer RDKEY alias.

; Jump table (JMP stubs except RDKEY, which is the body at $FD0C).
KRDKEY   = $FD0C ; A = key $00-$7F; clears KEYLAT
KWRAP    = $FFCF ; word-wrap NUL text at TXTPTR; X,Y origin; A last col (0=79)
KCHROUT  = $FFD2 ; write A at CURCOL,CURROW; advance
KRSCROLL = $FFD5 ; move the 80x24 page down one row
KSETCOL  = $FFD8 ; PACKCOL = A
KGETCOL  = $FFDB ; A = PACKCOL
KSETPAL  = $FFDE ; copy 4 bytes at PALPTR into palette slot X
KGETPAL  = $FFE1 ; copy palette slot X to PALPTR
KRND     = $FFE4 ; next seed byte in A (RNDSEED / RNDSEEDH)
KCOUT    = $FDED ; same as KCHROUT
KCLS     = $FFE7 ; blank glyphs/colors; home cursor
KSCROLL  = $FFEA ; move the page up one row
KPLOT    = $FFED ; CURCOL = X, CURROW = Y

; Zero page used by the kernal (do not keep pointers in SCRATCH across JSR).
SCRATCH  = $00 ; $00-$09 clobbered by CHROUT, SCROLL, RSCROLL, CLS, SETPAL, GETPAL, RND, WRAP
PALPTR   = $0A ; lo; PALPTRH is the hi byte of the SETPAL/GETPAL pointer
PALPTRH  = $0B
RNDSEED  = $0C ; lo; RNDSEEDH is hi; a zero seed becomes 1
RNDSEEDH = $0D
TXTPTR   = $0E ; lo; WRAP string pointer
TXTPTRH  = $0F
WRAPMG   = $10 ; WRAP left margin (SCROLL clobbers $00-$09, not these)
WRAPLT   = $11 ; WRAP last column while WRAP runs
CURCOL   = $24 ; 0-79
CURROW   = $25 ; 0-23 (CHROUT treats 24 as scroll then write on 23)
PACKCOL  = $26 ; (fg << 4) | bg
KEYLAT   = $27 ; $00 empty; else bit 7 set and key in bits 0-6
