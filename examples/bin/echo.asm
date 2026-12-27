; echo.asm — print the arguments, then a new line (ADR 0065).
;
; Runs from the OS shell as /bin/echo. The shell JSRs here with ARGPTR at
; the text after the command word, NUL-terminated; echo returns with RTS.

.include "../../include/kernal.asm"
.include "../../include/os.asm"

CHARCR   = $0D ; new line for KCOUT
CHARSP   = $20

* = $0A00
echo:
  LDY #0
char:
  LDA (ARGPTR),Y
  BEQ show
  CMP #ARGSP     ; a space in quotes
  BNE next
  LDA #CHARSP
  STA (ARGPTR),Y
next:
  INY
  BNE char
show:
  LDA ARGPTR
  STA TXTPTR
  LDA ARGPTRH
  STA TXTPTRH
  JSR KPRINT
  LDA #CHARCR
  JMP KCOUT
