; clear.asm - blank the screen and restore the boot colors (ADR 0151).
;
; SYSCLEAR (ADR 0110) also makes the next prompt white on black. When the output
; goes to a file or a pipe, nothing is written and the screen stays.

.include "../../include/os.asm"

STDSTAT  = $08A0 ; standard-I/O port: bit 7 set while output is redirected

* = $0A00
  BIT STDSTAT
  BMI done
  JMP SYSCLEAR
done:
  RTS
