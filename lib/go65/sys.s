; sys.s: call an OS syscall or kernal entry from C (ADR 0071).
;
; unsigned char __fastcall__ go65_sys (unsigned entry);
;   JSRs entry. Returns 0 when carry comes back clear, else the OS error
;   code the syscall left in A (include/os.asm).
; void __fastcall__ go65_cout (char c);  COUT $FDED, '\n' as Return
; char go65_rdkey (void);                RDKEY $FD0C

        .export         _go65_sys, _go65_cout, _go65_rdkey

KCOUT   = $FDED
KRDKEY  = $FD0C

.code

_go65_sys:
        sta     call+1
        stx     call+2
call:   jsr     $0000           ; patched above
        bcs     fail
        lda     #0
fail:   ldx     #0
        rts

_go65_cout:
        cmp     #$0A
        bne     out
        lda     #$0D
out:    jmp     KCOUT

_go65_rdkey:
        jsr     KRDKEY
        ldx     #0
        rts
