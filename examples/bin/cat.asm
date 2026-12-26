; cat.asm - print files, or standard input: cat [file...] (ADR 0151).
;
; Without a file it copies the redirected input, or typed lines until Ctrl+D on
; an empty one.

.include "../lib/bin/tool.asm"

TPRINTN  = $E403 ; kernal PRINTN: TLEN bytes at TTEXT, LF as a new line
TLEN     = $14

main:
  JSR args
  LDX #0
  JSR infirst
file:
  JSR innext
  BCS done
  LDA INKIND
  BEQ byte
part:
  JSR block
  BCS file
  LDA #<IOBUF
  STA TTEXT
  LDA #>IOBUF
  STA TTEXT+1
  LDA COUNT
  STA TLEN
  LDA COUNTH
  STA TLEN+1
  JSR TPRINTN
  JMP part
byte:
  JSR getb
  BCS file
  JSR out
  JMP byte
done:
  RTS

tool:
  .text "cat"
  .byte 0
