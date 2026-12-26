; head.asm - print the first lines of files, or of standard input:
; head [-n count] [file...] (ADR 0151). Ten lines without -n.

.include "../lib/bin/tool.asm"

WANT     = $C0 ; lines to print ($C0/$C1)
LEFT     = $C2 ;   and how many of them are left ($C2/$C3)
MANY     = $C4 ; nonzero with several files
TEN      = $C6 ; ten times the count so far ($C6/$C7)

main:
  LDA #10
  STA WANT
  LDA #0
  STA WANT+1
  STA MANY
  JSR args
  LDX #0
  CPX ARGC
  BEQ start
  JSR setpath
  LDY #0
  LDA (PATHPTR),Y
  CMP #$2D
  BNE start
  INY
  LDA (PATHPTR),Y
  CMP #$6E
  BNE bad
  INY
  LDA (PATHPTR),Y
  BNE bad
  INX
  CPX ARGC
  BCS bad
  JSR setpath
  JSR number
  BCS bad
  LDX #2
start:
  TXA
  CLC
  ADC #1
  CMP ARGC
  BCS one         ; one file, or none
  INC MANY
one:
  JSR infirst
file:
  JSR innext
  BCS done
  LDA MANY
  BEQ begin
  LDA #<m_from
  LDX #>m_from
  JSR puts
  LDA PATHPTR
  LDX PATHPTRH
  JSR puts
  LDA #<m_to
  LDX #>m_to
  JSR putline
begin:
  LDA WANT
  STA LEFT
  LDA WANT+1
  STA LEFT+1
line:
  LDA LEFT
  ORA LEFT+1
  BEQ file
byte:
  JSR getb
  BCS file
  PHA
  JSR out
  PLA
  CMP #$0A
  BNE byte
  LDA LEFT
  BNE low
  DEC LEFT+1
low:
  DEC LEFT
  JMP line
done:
  RTS
bad:
  LDA #1
  STA EXITST
  LDA #<m_usage
  LDX #>m_usage
  JMP putline

; WANT = the number at PATHPTR. Carry set when it is none, or over 65535.
number:
  LDY #0
  STY WANT
  STY WANT+1
digit:
  LDA (PATHPTR),Y
  BEQ last
  SEC
  SBC #$30
  CMP #10
  BCS wrong
  PHA
  LDA WANT        ; WANT * 10 = (WANT * 4 + WANT) * 2
  STA TEN
  LDA WANT+1
  STA TEN+1
  LDX #2
twice:
  ASL TEN
  ROL TEN+1
  BCS over
  DEX
  BNE twice
  LDA TEN
  ADC WANT        ; carry is clear
  STA TEN
  LDA TEN+1
  ADC WANT+1
  BCS over
  STA TEN+1
  ASL TEN
  ROL TEN+1
  BCS over
  PLA
  ADC TEN
  STA WANT
  LDA TEN+1
  ADC #0
  STA WANT+1
  BCS wrong
  INY
  BNE digit
last:
  CPY #1          ; no digit at all is wrong
  BCC wrong
  CLC
  RTS
over:
  PLA
wrong:
  SEC
  RTS

tool:
  .text "head"
  .byte 0
m_from:
  .text "==> "
  .byte 0
m_to:
  .text " <=="
  .byte 0
m_usage:
  .text "usage: head [-n count] [file...]"
  .byte 0
