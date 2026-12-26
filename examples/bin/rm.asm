; rm.asm - remove files: rm file... (ADR 0151). One that fails is reported and
; the rest go on.

.include "../lib/bin/tool.asm"

main:
  JSR args
  LDA #0
  STA ARGX
  LDA ARGC
  BNE next
  LDA #EMMISS
  JMP opfail
next:
  LDX ARGX
  JSR setpath
  JSR SYSREMOVE
  BCC gone
  JSR fail
gone:
  INC ARGX
  LDX ARGX
  CPX ARGC
  BCC next
  RTS

tool:
  .text "rm"
  .byte 0
