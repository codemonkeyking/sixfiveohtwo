; date.asm — print the host date and time as YYYY-MM-DD HH:MM:SS (ADR 0075).
;
; Runs from the OS shell as /bin/date. It stores to RTCSNAP once so every
; field comes from the same instant, then prints each one in decimal.

.include "../../include/kernal.asm"
.include "../../include/os.asm"

CHARCR   = $0D ; new line for KCOUT
CHARDASH = $2D
CHARCOLN = $3A
CHARSPAC = $20
CHARZERO = $30
CENTURY  = 100
DECBASE  = 10
SAVEHI   = $40 ; century part of the year
SAVELO   = $41 ; year within the century
SAVEMON  = $42
SAVEDAY  = $43
SAVEHOUR = $44
SAVEMIN  = $45
SAVESEC  = $46
DIGITS   = $47 ; tens digit while printing

* = $0800
date:
  STA RTCSNAP     ; any value captures the time
  LDA RTCYEARL
  STA $04
  LDA RTCYEARH
  STA $05
  LDA #0
  STA $06
  STA $07
  LDA #CENTURY
  STA $00
  LDA #0
  STA $01
  JSR KUDIV       ; year / 100: quotient $04, remainder $06
  LDA $04
  STA SAVEHI
  LDA $06
  STA SAVELO
  LDA RTCMONTH
  STA SAVEMON
  LDA RTCDAY
  STA SAVEDAY
  LDA RTCHOUR
  STA SAVEHOUR
  LDA RTCMIN
  STA SAVEMIN
  LDA RTCSEC
  STA SAVESEC
  LDA SAVEHI
  JSR put2
  LDA SAVELO
  JSR put2
  LDA #CHARDASH
  JSR KCOUT
  LDA SAVEMON
  JSR put2
  LDA #CHARDASH
  JSR KCOUT
  LDA SAVEDAY
  JSR put2
  LDA #CHARSPAC
  JSR KCOUT
  LDA SAVEHOUR
  JSR put2
  LDA #CHARCOLN
  JSR KCOUT
  LDA SAVEMIN
  JSR put2
  LDA #CHARCOLN
  JSR KCOUT
  LDA SAVESEC
  JSR put2
  LDA #CHARCR
  JMP KCOUT

; put2: print A (0-99) as two decimal digits. KCOUT clobbers $00-$09 and Y.
put2:
  LDX #0
p2_tens:
  CMP #DECBASE
  BCC p2_print
  SBC #DECBASE ; carry is set by CMP
  INX
  BNE p2_tens
p2_print:
  PHA
  TXA
  CLC
  ADC #CHARZERO
  JSR KCOUT
  PLA
  CLC
  ADC #CHARZERO
  JMP KCOUT
