; Fill Lorem, SCROLL it off, then print Hello, World!

* = $0C00
  LDA #0
  STA $24
  STA $25
  LDX #0
copy:
  LDA palettes,X
  CMP #$FF
  BNE copy_ok
  JMP scroll_off
copy_ok:
  STA $30
  STA $36
  INX
  LDA palettes,X
  STA $31
  INX
  LDA palettes,X
  STA $32
  INX
  STX $33
  JSR pack_color
  LDA #<lorem
  STA $10
  LDA #>lorem
  STA $11
char:
  LDA $25
  CMP #24
  BCS scroll_off
  LDY #0
  LDA ($10),Y
  BEQ next_copy
  JSR putc
  INC $10
  BNE char
  INC $11
  JMP char
next_copy:
  LDX $33
  JMP copy

scroll_off:
  LDA #$20
  STA $26
  BRK
  LDA #24
  STA $34
off:
  JSR $FFEA
  BRK
  DEC $34
  BNE off
  LDX #33
  LDY #11
  JSR $FFED
  LDA #<hello
  STA $10
  LDA #>hello
  STA $11
hello_char:
  LDY #0
  LDA ($10),Y
  BEQ hello_done
  JSR $FFD2
  INC $10
  BNE hello_char
  INC $11
  JMP hello_char
hello_done:
  LDA #12
  STA $34
down:
  JSR $FFD5
  BRK
  DEC $34
  BNE down
  JSR $FD0C
  RTS

putc:
  PHA
  LDA $32
  BEQ putc_go
  LDA $30
  SEC
  SBC $36
  CMP #7
  BCC putc_pack
  LDA $36
  STA $30
putc_pack:
  JSR pack_color
  INC $30
putc_go:
  PLA
  JSR $FFD2
  RTS

pack_color:
  LDA $30
  ASL A
  ASL A
  ASL A
  ASL A
  ORA $31
  STA $26
  RTS

palettes:
  .byte 7, 4, 0
  .byte 7, 1, 0
  .byte 8, 0, 1
  .byte 7, 5, 0
  .byte 11, 2, 0
  .byte 7, 3, 0
  .byte $FF

lorem:
  .text "Lorem ipsum dolor sit amet, consectetur adipiscing elit, sed do eiusmod "
  .text "tempor incididunt ut labore et dolore magna aliqua. Ut enim ad minim "
  .text "veniam, quis nostrud exercitation ullamco laboris nisi ut aliquip ex ea "
  .text "commodo consequat. Duis aute irure dolor in reprehenderit in voluptate "
  .text "velit esse cillum dolore eu fugiat nulla pariatur."
  .byte 0

hello:
  .text "Hello, World!"
  .byte 0
