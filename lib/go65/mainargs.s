; mainargs.s: argc and argv for main (ADR 0071).
;
; cc65 imports initmainargs when main takes parameters. The constructor
; calls go65_initargs (args.c), which splits the shell's line.

        .constructor    initmainargs, 24
        .export         initmainargs
        .import         _go65_initargs

initmainargs := _go65_initargs
