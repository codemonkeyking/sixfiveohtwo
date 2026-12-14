; crt0.s: startup for C programs the go65 OS shell runs (ADR 0071).
;
; The shell JSRs the load address. Startup zeroes BSS, points the C stack
; at the top of MAIN, runs constructors (argument parsing among them), and
; calls main(argc, argv). main's return or exit() runs destructors, which
; close every file, and RTSes to the shell with the hardware stack as the
; shell left it.

        .export         _exit
        .export         __STARTUP__ : absolute = 1

        .import         initlib, donelib, zerobss, callmain
        .import         __STACKTOP__

        .include        "zeropage.inc"

.segment "STARTUP"

        tsx
        stx     spsave          ; the shell's stack, for exit
        jsr     zerobss
        lda     #<__STACKTOP__
        ldx     #>__STACKTOP__
        sta     sp
        stx     sp+1
        jsr     initlib
        jsr     callmain

; exit(status): status in A/X is not passed on; the shell has no exit codes.
_exit:
        jsr     donelib
        ldx     spsave
        txs
        rts

.segment "DATA"

spsave: .byte   0
