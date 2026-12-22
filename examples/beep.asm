; beep.asm — play three notes on the sound device (ADR 0114).
;
; SNDPER is the length of one wave in processor cycles, so at 1,023,000 Hz
; the period of a note is 1,023,000 / Hz. A store to SNDCTL starts it. The
; timer ticks 60 times a second and TMRHALT sleeps a tick at a time.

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
  INC NOTE
  LDA NOTE
  CMP #NOTES
  BCC next
  LDA #0
  STA SNDCTL
  STA TMRCTL
  RTS

; A4, C sharp 5, E5: an A major chord.
periodlo:
  .byte $15,$37,$10
periodhi:
  .byte $09,$07,$06
