; sleep.asm — wait a number of seconds: sleep 0-255 (ADR 0113).
;
; Runs from the OS shell as /bin/sleep. It halts on the interval timer, 60
; ticks of 17050 cycles to the second, so it takes no key and typed-ahead
; input stays for the shell.

.include "../../include/kernal.asm"
.include "../../include/os.asm"

CHARCR   = $0D ; new line for KCOUT
CHARZERO = $30
DECBASE  = 10
TOOBIG   = 26   ; a value this large cannot take another digit
JIFLO    = $9A  ; 17050 cycles, 1/60 s at 1,023,000 Hz
JIFHI    = $42
PERSEC   = 60
SECS     = $40
DIGIT    = $41
TWICE    = $42

* = $0A00
sleep:
  LDY #0
  STY SECS
  LDA (ARGPTR),Y
  BEQ sl_usage
sl_digit:
  LDA (ARGPTR),Y
  BEQ sl_go
  SEC
  SBC #CHARZERO
  CMP #DECBASE
  BCS sl_usage
  STA DIGIT
  LDA SECS
  CMP #TOOBIG
  BCS sl_usage
  ASL A
  STA TWICE
  ASL A
  ASL A          ; at most 25 * 8 = 200, so carry stays clear
  CLC
  ADC TWICE      ; times ten, at most 250
  ADC DIGIT
  BCS sl_usage
  STA SECS
  INY
  BNE sl_digit
sl_go:
  LDX SECS
  BEQ sl_done
  LDA #JIFLO
  STA TMRPER
  LDA #JIFHI
  STA TMRPERH
  LDA #TMRRUN
  STA TMRCTL
sl_sec:
  LDY #PERSEC
sl_tick:
  STA TMRHALT
  STA TMRSTAT
  DEY
  BNE sl_tick
  DEX
  BNE sl_sec
sl_done:
  RTS

sl_usage:
  LDA #1
  STA EXITST
  LDX #0
sl_print:
  LDA sl_text,X
  BEQ sl_end
  JSR KCOUT      ; keeps X
  INX
  BNE sl_print
sl_end:
  LDA #CHARCR
  JMP KCOUT
sl_text:
  .text "usage: sleep seconds"
  .byte 0
