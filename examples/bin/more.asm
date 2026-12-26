; more.asm - show files, or standard input, a page at a time: more [file...]
; (ADR 0151).
;
; It pauses with --More-- after 23 rows: Space shows a page, Return one row, q
; quits. The keys come from the keyboard also when the input is redirected.
; Output that goes to a file or a pipe has no pauses.

.include "../lib/bin/tool.asm"

TCURCOL  = $24 ; the cursor's column
ROWS     = $C0 ; rows since the last pause
COLS     = $C1 ; columns of this row

main:
  LDA #0
  STA ROWS
  STA COLS
  JSR args
  LDX #0
  JSR infirst
file:
  JSR innext
  BCS done
next:
  JSR getb
  BCS file
  PHA
  JSR out
  PLA
  BIT STDSTAT
  BMI next
  CMP #$0A
  BEQ row
  CMP #$0D
  BEQ row
  INC COLS
  LDA COLS
  CMP #80
  BCC next
row:
  LDA #0
  STA COLS
  INC ROWS
  LDA ROWS
  CMP #23
  BCC next
  LDA #<m_more
  LDX #>m_more
  JSR puts
key:
  LDA #STDHOLD
  STA STDSTAT
  JSR $FD0C       ; RDKEY
  LDX #0
  STX STDSTAT
  CMP #$20
  BEQ page
  LDX #22
  CMP #$0D
  BEQ page
  CMP #$71
  BNE key
erase:
  LDA #0
  STA TCURCOL
  LDA #<m_blank
  LDX #>m_blank
  JSR puts
  LDA #0
  STA TCURCOL
done:
  RTS
page:
  STX ROWS
  JSR erase
  JMP next

tool:
  .text "more"
  .byte 0
m_more:
  .text "--More--"
  .byte 0
m_blank:
  .text "        "
  .byte 0
