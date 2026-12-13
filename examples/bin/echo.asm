; echo.asm — print the arguments, then a new line (ADR 0065).
;
; Runs from the OS shell as /bin/echo. The shell JSRs here with ARGPTR at
; the text after the command word, NUL-terminated; echo returns with RTS.

.include "../../include/kernal.asm"
.include "../../include/os.asm"

CHARCR   = $0D ; new line for KCOUT

* = $A000
echo:
  LDY #0
ec_loop:
  LDA (ARGPTR),Y
  BEQ ec_done
  TAX
  TYA
  PHA
  TXA
  JSR KCOUT     ; KCOUT does not keep Y
  PLA
  TAY
  INY
  BNE ec_loop
ec_done:
  LDA #CHARCR
  JMP KCOUT
