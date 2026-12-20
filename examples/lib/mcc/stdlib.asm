; stdlib.asm - exit for mini-C (ADR 0090).
;
; exit closes every open stream, flushing what it holds, then returns to the
; shell from anywhere: it puts back the hardware stack pointer that MCSTART
; saved and RTSes, as main's own return would.

; void exit(int status): the status is ignored, as the shell ignores it.
F_exit:
  JSR MCFCLOSEALL
  LDX MCSAVSP
  TXS
  RTS
