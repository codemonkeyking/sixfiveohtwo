; stdlib.asm - exit for mini-C (ADR 0090).
;
; exit closes every open stream, flushing what it holds, then returns to the
; shell from anywhere: it puts back the hardware stack pointer that MCSTART
; saved and RTSes, as main's own return would.

; void exit(int status): the low byte goes to EXITST ($AD); nonzero stops the
; lines the shell has queued (ADR 0095).
F_exit:
  LDY #$00
  LDA (MCSP),Y
  STA $AD
  JSR MCFCLOSEALL
  JSR MCOVCLOSE
  LDX MCSAVSP
  TXS
  RTS
