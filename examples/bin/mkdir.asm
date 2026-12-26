; mkdir.asm - make one directory: mkdir dir (ADR 0151).

.include "../lib/bin/tool.asm"

main:
  JSR args
  LDA ARGC
  BEQ none
  LDX #0
  JSR setpath
  JSR SYSMKDIR
  BCS bad
  RTS
bad:
  JMP fail
none:
  LDA #EMMISS
  JMP opfail

tool:
  .text "mkdir"
  .byte 0
