; rscroll.asm — fill 24 numbered rows, then RSCROLL so the page moves down.
;
; Loads at $A000. Prints "ROW nn" on each row, BRK, RSCROLL three times,
; then RDKEY.

.include "../include/kernal.asm"

ZERO   = 0
ROWS   = 24
TENVAL = 10
PAGEINK = $70
CH_R   = $52
CH_O   = $4F
CH_W   = $57
SPACE  = $20
ASCII0 = $30

TENS   = $10

* = $A000
  LDA #PAGEINK
  STA PACKCOL
  JSR KCLS
  LDX #ZERO
; One "ROW nn" line per X in 0..ROWS-1.
row:
  STX CURROW
  LDA #ZERO
  STA CURCOL
  LDA #CH_R
  JSR KCHROUT
  LDA #CH_O
  JSR KCHROUT
  LDA #CH_W
  JSR KCHROUT
  LDA #SPACE
  JSR KCHROUT
  LDA #ASCII0
  STA TENS
  TXA
tens:
  CMP #TENVAL
  BCC ones
  SEC
  SBC #TENVAL
  INC TENS
  JMP tens
ones:
  PHA
  LDA TENS
  JSR KCHROUT
  PLA
  CLC
  ADC #ASCII0
  JSR KCHROUT
  INX
  CPX #ROWS
  BNE row
  BRK
  JSR KRSCROLL
  BRK
  JSR KRSCROLL
  BRK
  JSR KRSCROLL
  JSR KRDKEY
  RTS
