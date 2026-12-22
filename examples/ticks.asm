; ticks.asm — count seconds with a timer interrupt (ADR 0113).
;
; The timer raises an IRQ 60 times a second. The handler only counts; the
; main loop sleeps on the timer and prints 1 to 5 as the seconds pass.
; A handler must not call the kernal or use $00-$09.

.include "../include/kernal.asm"

CHARCR   = $0D
CHARSPAC = $20
CHARZERO = $30
JIFLO    = $9A  ; 17050 cycles, 1/60 s at 1,023,000 Hz
JIFHI    = $42
PERSEC   = 60
LASTSEC  = 5
BOTHBITS = $03  ; TMRRUN and TMRIRQ
TICKS    = $80  ; counted by the handler
SECS     = $81

* = $0A00
main:
  LDA #0
  STA TICKS
  STA SECS
  LDA #<tick
  STA TMRVEC
  LDA #>tick
  STA TMRVECH
  LDA #JIFLO
  STA TMRPER
  LDA #JIFHI
  STA TMRPERH
  LDA #BOTHBITS
  STA TMRCTL
  CLI
wait:
  STA TMRHALT    ; the IRQ is taken on waking
  LDA TICKS
  CMP #PERSEC
  BCC wait
  SEC
  SBC #PERSEC
  STA TICKS
  INC SECS
  LDA SECS
  CLC
  ADC #CHARZERO
  JSR KCOUT
  LDA #CHARSPAC
  JSR KCOUT
  LDA SECS
  CMP #LASTSEC
  BCC wait
  LDA #0
  STA TMRCTL
  LDA #CHARCR
  JMP KCOUT

tick:
  INC TICKS
  STA TMRSTAT    ; acknowledge; A is unchanged
  RTI
