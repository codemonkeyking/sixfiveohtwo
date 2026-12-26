; wc.asm - count lines, words and bytes of files, or of standard input:
; wc [-lwc] [file...] (ADR 0151). The counts have 24 bits.

.include "../lib/bin/tool.asm"

NUMB     = $42 ; SYSNUM8 prints $42-$44
COUNTS   = $C0 ; lines, words and bytes, 3 bytes each
SUMS     = $E0 ; and of all files
WHICH    = $C9 ; which to print: 1 lines, 2 words, 4 bytes
INWORD   = $CA ; nonzero inside a word
MANY     = $CB ; nonzero with several files
MASK     = $CC

main:
  LDA #0
  STA WHICH
  STA MANY
  LDX #8
zero:
  STA SUMS,X
  DEX
  BPL zero
  JSR args
  LDX #0
option:
  CPX ARGC
  BCS start
  JSR setpath
  LDY #0
  LDA (PATHPTR),Y
  CMP #$2D
  BNE start
letter:
  INY
  LDA (PATHPTR),Y
  BEQ after
  CMP #$6C
  BNE not_l
  LDA #1
  BNE set
not_l:
  CMP #$77
  BNE not_w
  LDA #2
  BNE set
not_w:
  CMP #$63
  BNE bad
  LDA #4
set:
  ORA WHICH
  STA WHICH
  BNE letter
after:
  INX
  BNE option
bad:
  LDA #1
  STA EXITST
  LDA #<m_usage
  LDX #>m_usage
  JMP putline
start:
  LDA WHICH
  BNE some
  LDA #7
  STA WHICH
some:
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
  BCS total
  LDA #0
  STA INWORD
  LDX #8
clean:
  STA COUNTS,X
  DEX
  BPL clean
byte:
  JSR getb
  BCS show
  INC COUNTS+6
  BNE counted
  INC COUNTS+7
  BNE counted
  INC COUNTS+8
counted:
  CMP #$21
  BCC blank
  LDX INWORD
  BNE byte
  INC INWORD
  INC COUNTS+3
  BNE byte
  INC COUNTS+4
  BNE byte
  INC COUNTS+5
  JMP byte
blank:
  LDX #0
  STX INWORD
  CMP #$0A
  BNE byte
  INC COUNTS
  BNE byte
  INC COUNTS+1
  BNE byte
  INC COUNTS+2
  JMP byte
show:
  LDX #0
add:
  CLC
  LDA SUMS,X
  ADC COUNTS,X
  STA SUMS,X
  LDA SUMS+1,X
  ADC COUNTS+1,X
  STA SUMS+1,X
  LDA SUMS+2,X
  ADC COUNTS+2,X
  STA SUMS+2,X
  INX
  INX
  INX
  CPX #9
  BCC add
  JSR print
  LDA INKIND
  BEQ ended       ; standard input has no name
  LDA #$20
  JSR out
  LDA PATHPTR
  LDX PATHPTRH
  JSR puts
ended:
  JSR crout
  JMP file
total:
  LDA MANY
  BEQ done
  LDX #8
sum:
  LDA SUMS,X
  STA COUNTS,X
  DEX
  BPL sum
  JSR print
  LDA #<m_total
  LDX #>m_total
  JMP putline
done:
  RTS

; Print the wanted ones of COUNTS.
print:
  LDA WHICH
  STA MASK
  LDX #0
column:
  LSR MASK
  BCC skip
  LDA COUNTS,X
  STA NUMB
  LDA COUNTS+1,X
  STA NUMB+1
  LDA COUNTS+2,X
  STA NUMB+2
  TXA
  PHA
  JSR SYSNUM8
  PLA
  TAX
skip:
  INX
  INX
  INX
  CPX #9
  BCC column
  RTS

tool:
  .text "wc"
  .byte 0
m_total:
  .text " total"
  .byte 0
m_usage:
  .text "usage: wc [-lwc] [file...]"
  .byte 0
