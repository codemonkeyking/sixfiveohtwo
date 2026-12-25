; closeall.s: close every OS file handle when the program ends (ADR 0071).
; open() in io.c calls six_closeall_link (an RTS), so any program that
; opens a file links this module and its destructor.

        .export         _six_closeall_link
        .destructor     closeall, 16
        .import         _six_closeall

closeall := _six_closeall

.code

_six_closeall_link:
        rts
