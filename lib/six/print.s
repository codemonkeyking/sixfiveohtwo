; print.s: block printing for C (ADR 0116). It is apart from kernal.s because
; every program that writes to the console links it.
;
; void __fastcall__ k_print (const char* s);                    PRINT $E400
; void __fastcall__ k_printn (const void* buf, unsigned len);   PRINTN $E403

        .export _k_print, _k_printn
        .import popax

KPRINT   = $E400
KPRINTN  = $E403
TXTPTR   = $0E
LINLEN   = $14

.code

_k_print:
        sta     TXTPTR
        stx     TXTPTR+1
        jmp     KPRINT

_k_printn:
        sta     LINLEN
        stx     LINLEN+1
        jsr     popax
        sta     TXTPTR
        stx     TXTPTR+1
        jmp     KPRINTN
