; mv.asm - move a file or directory: mv src dst (ADR 0151). A dst that is a
; directory takes src in.

.include "../lib/bin/tool.asm"

main:
  JSR args
  LDA #EMMISS
  LDX ARGC
  CPX #2
  BCC bad
  BEQ move
  LDA #EMMANY
bad:
  JMP opfail
move:
  LDX #1          ; SYSRENAME takes the new path in IOBUF
  JSR setpath
  LDY #$FF
copy:
  INY
  LDA (PATHPTR),Y
  STA IOBUF,Y
  BNE copy
  LDX #0
  JSR setpath
  JSR SYSRENAME
  BCC done
  JMP fail
done:
  RTS

tool:
  .text "mv"
  .byte 0
