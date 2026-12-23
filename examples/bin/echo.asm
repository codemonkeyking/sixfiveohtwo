; echo.asm — print the arguments, then a new line (ADR 0065).
;
; Runs from the OS shell as /bin/echo. The shell JSRs here with ARGPTR at
; the text after the command word, NUL-terminated; echo returns with RTS.

.include "../../include/kernal.asm"
.include "../../include/os.asm"

CHARCR   = $0D ; new line for KCOUT

* = $0A00
echo:
  LDA ARGPTR
  STA TXTPTR
  LDA ARGPTRH
  STA TXTPTRH
  JSR KPRINT
  LDA #CHARCR
  JMP KCOUT
