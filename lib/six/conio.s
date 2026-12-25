; conio.s: cc65 <conio.h> text console for `six` (ADR 0071).
;
; The page is 80x24. cputc goes through COUT, so '\n' starts a new row
; and the shell's > redirection applies; '\r' returns to column 0 on the
; screen. Colors are the 4-bit foreground and background nibbles of the
; packed color at $26. cgetc reads RDKEY and turns Return into '\n'.
; cputs, cprintf, and cursor come from cc65's library.

        .export _cputc, _gotoxy, _gotox, _gotoy, _wherex, _wherey
        .export _clrscr, _textcolor, _bgcolor, _bordercolor, _kbhit, _cgetc
        .export _revers, screensize
        .import popa

KRDKEY  = $FD0C
KCOUT   = $FDED
KCLS    = $FFE7
KPLOT   = $FFED
CURCOL  = $24
CURROW  = $25
PACKCOL = $26
KEYLAT  = $27

.code

_cputc:
        cmp     #$0D            ; '\r'
        bne     cnl
        lda     #0
        sta     CURCOL
        rts
cnl:    cmp     #$0A            ; '\n'
        bne     cout
        lda     #$0D
cout:   jmp     KCOUT

; void __fastcall__ gotoxy (unsigned char x, unsigned char y);
_gotoxy:
        pha
        jsr     popa
        tax
        pla
        tay
        jmp     KPLOT

; void __fastcall__ gotox (unsigned char x);
_gotox:
        sta     CURCOL
        rts

; void __fastcall__ gotoy (unsigned char y);
_gotoy:
        sta     CURROW
        rts

_wherex:
        lda     CURCOL
        ldx     #0
        rts

_wherey:
        lda     CURROW
        ldx     #0
        rts

_clrscr:
        jmp     KCLS

; unsigned char __fastcall__ textcolor (unsigned char color);  old color
_textcolor:
        asl
        asl
        asl
        asl
        sta     newcol
        lda     PACKCOL
        tay
        and     #$0F
        ora     newcol
        sta     PACKCOL
        tya
        lsr
        lsr
        lsr
        lsr
        ldx     #0
        rts

; unsigned char __fastcall__ bgcolor (unsigned char color);  old color
_bgcolor:
        and     #$0F
        sta     newcol
        lda     PACKCOL
        tay
        and     #$F0
        ora     newcol
        sta     PACKCOL
        tya
        and     #$0F
        ldx     #0
        rts

; The page has no border and no reverse attribute; both return 0.
_bordercolor:
_revers:
        lda     #0
        tax
        rts

; unsigned char kbhit (void);  1 when a key is latched (latched at BRK)
_kbhit:
        ldx     #0
        lda     KEYLAT
        bpl     nokey
        lda     #1
        rts
nokey:  lda     #0
        rts

; char cgetc (void);
_cgetc:
        jsr     KRDKEY
        cmp     #$0D
        bne     key
        lda     #$0A
key:    ldx     #0
        rts

; screensize: X = columns, Y = rows (cc65's screensize() wraps this)
screensize:
        ldx     #80
        ldy     #24
        rts

.bss
newcol: .res 1
