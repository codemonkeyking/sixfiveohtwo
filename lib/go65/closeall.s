; closeall.s: close every OS file handle when the program ends (ADR 0071).
; open() in io.c calls go65_closeall_link (an RTS), so any program that
; opens a file links this module and its destructor.

        .export         _go65_closeall_link
        .destructor     closeall, 16
        .import         _go65_closeall

closeall := _go65_closeall

.code

_go65_closeall_link:
        rts
