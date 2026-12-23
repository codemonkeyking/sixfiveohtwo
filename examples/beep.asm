; beep.asm — play three notes on the sound device (ADR 0121).
;
; SNDPER is the length of one wave in processor cycles, so at 1,023,000 Hz
; the period of a note is 1,023,000 / Hz. SNDON starts a square wave, and
; SNDPUL alone releases it, so that it fades in a few milliseconds. The timer
; ticks 60 times a second and TMRHALT sleeps a tick at a time.

.include "../include/kernal.asm"

JIFLO    = $9A   ; 17050 cycles, 1/60 s
JIFHI    = $42
NOTELEN  = 15    ; ticks: a quarter second
NOTES    = 3
NOTE     = $80
LEFT     = $81

* = $0A00
main:
  LDA #JIFLO
  STA TMRPER
  LDA #JIFHI
  STA TMRPERH
  LDA #0
  STA NOTE
next:
  LDX NOTE
  LDA periodlo,X
  STA SNDPER
  LDA periodhi,X
  STA SNDPERH
  LDA #SNDON
  STA SNDCTL
  STA TMRCTL     ; TMRRUN: count from the start of the note
  LDA #NOTELEN
  STA LEFT
hold:
  STA TMRHALT
  STA TMRSTAT    ; acknowledge, or the next halt returns at once
  DEC LEFT
  BNE hold
  LDA #SNDPUL
  STA SNDCTL     ; let the note go
  INC NOTE
  LDA NOTE
  CMP #NOTES
  BCC next
  STA TMRHALT    ; time for the last note to fade
  LDA #0
  STA TMRCTL
  RTS

; A4, C sharp 5, E5: an A major chord.
periodlo:
  .byte $15,$37,$10
periodhi:
  .byte $09,$07,$06
