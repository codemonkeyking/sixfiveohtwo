; mainargs.s: argc and argv for main (ADR 0071).
;
; cc65 imports initmainargs when main takes parameters. The constructor
; calls six_initargs (args.c), which splits the shell's line.

        .constructor    initmainargs, 24
        .export         initmainargs
        .import         _six_initargs

initmainargs := _six_initargs
