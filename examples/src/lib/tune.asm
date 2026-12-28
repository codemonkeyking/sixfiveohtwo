; tune.asm - plays tables of notes on the three sound voices (ADR 0178).
;
; Each voice counts the units that are left of its note, and one counter the
; ticks that are left of the unit. So a length needs no multiplication, and a
; tick between two units only looks for a breath or a sway. X is the voice, 0 to
; 2, and Y its place in the sound registers.
;
; Only $C0-$D7 of the zero page is used, which irq.asm keeps. So an interrupt
; handler may call tune_tick, if the program itself does not.

TNCTL   = $0900
TNDTY   = $0901
TNPLO   = $0902
TNPHI   = $0903
TNADR   = $0904
TNSRR   = $0905
TNTCTL  = $0890
TNTSTA  = $0891
TNTPER  = $0892
TNTCNT  = $0894
TNGATE  = $01
TNLAST  = $02           ; the last voice

; void tune_open(void): the timer ticks 60 times a second.
F_tune_open:
  LDA #$9A              ; 17,050 cycles
  STA TNTPER
  LDA #$42
  STA TNTPER+1
  LDA #$01
  STA TNTCTL
  RTS

; void tune_close(void): the voices and the timer are off.
F_tune_close:
  LDA #$00
  STA TNON
  STA TNTCTL
  STA TNCTL
  STA TNCTL+$10
  STA TNCTL+$20
  RTS

; void tune_voice(unsigned char voice, const struct tune_voice* how)
F_tune_voice:
  JSR TNARG
  LDA TNREG,X
  TAX                   ; the registers
  LDA (MCZA),Y
  STA TNCTL,X
  INY
  LDA (MCZA),Y
  STA TNDTY,X
  INY
  LDA (MCZA),Y
  STA TNADR,X
  INY
  LDA (MCZA),Y
  STA TNSRR,X
  JSR TNARG
  LDA (MCZA),Y
  STA TNWAVE,X
  INY
  LDA (MCZA),Y
  STA TNDUTY,X
  STA TNWIDTH,X
  INY
  INY
  LDA (MCZA),Y
  STA TNSUS,X
  INY
  LDA (MCZA),Y
  STA TNSHIFT,X
  INY
  LDA (MCZA),Y
  STA TNBREA,X
  INY
  LDA (MCZA),Y
  STA TNQUICK,X
  INY
  LDA (MCZA),Y
  STA TNSWAY,X
  INY
  LDA (MCZA),Y
  STA TNWIDE,X
  LDA #$01
  STA TNSTEP,X
  RTS

; The arguments voice and pointer: X = the voice from 0, MCZA = the pointer and
; Y = 0.
TNARG:
  LDY #$01
  LDA (MCSP),Y
  STA MCZA+1
  INY
  LDA (MCSP),Y
  TAX
  DEX
  LDY #$00
  LDA (MCSP),Y
  STA MCZA
  RTS

; void tune_part(unsigned char voice, const unsigned char* notes): what the voice
; plays from the next tune_start on, or 0 to leave the voice alone.
F_tune_part:
  JSR TNARG
  LDA MCZA
  STA TNHOME,X
  LDA MCZA+1
  STA TNHOMEH,X
  RTS

; void tune_start(unsigned char tempo, unsigned char rounds): from the next tick
; on, with so many ticks to a unit. 0 rounds go on for ever.
F_tune_start:
  LDA #$00
  STA TNON
  LDY #$02
  LDA (MCSP),Y
  STA TNTEMPO
  LDX #TNLAST
TNST1:
  LDY #$00
  LDA (MCSP),Y
  STA TNROUND,X
  TYA
  STA TNNOTE,X
  STA TNNEW,X
  LDA TNHOME,X
  STA TNAT,X
  LDA TNHOMEH,X
  STA TNATH,X
  LDA #$01
  STA TNLEFT,X
  DEX
  BPL TNST1
  LDA TNTCNT
  STA TNSEEN
  LDA #$01
  STA TNCNT
  STA TNON
  RTS

; unsigned char tune_run(void): plays the ticks that the timer has made since the
; last call or the start, and returns 1 when the tune is over.
F_tune_run:
  LDA TNSEEN
  CMP TNTCNT
  BEQ TNRUN1
  INC TNSEEN
  JSR F_tune_tick
  JMP F_tune_run
TNRUN1:
  LDA TNON
  EOR #$01
  JMP TNRET

; unsigned char tune_note(unsigned char voice): the note of its table that it
; plays, or 0.
F_tune_note:
  LDY #$00
  LDA (MCSP),Y
  TAX
  DEX
  LDA TNNOTE,X

; Return A.
TNRET:
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

; unsigned tune_period(unsigned char note): in cycles.
F_tune_period:
  LDY #$00
  LDA (MCSP),Y
  JSR TNPERI
  LDA MCT0
  STA MCAC
  LDA MCT0+1
  STA MCACH
  RTS

; MCT0 = the period of note A. X stays.
TNPERI:
  STX MCT1
  LDY #$00
  SEC
  SBC #$01
TNPER1:
  CMP #12
  BCC TNPER2
  SBC #12
  INY                   ; octaves above the lowest
  BNE TNPER1
TNPER2:
  TAX
  LDA TNOCTH,X
  STA MCT0+1
  LDA TNOCT,X
  LDX MCT1
  CPY #$00
  BEQ TNPER4
TNPER3:
  LSR MCT0+1
  ROR A
  DEY
  BNE TNPER3
  ADC #$00              ; rounded by the last bit
  BCC TNPER4
  INC MCT0+1
TNPER4:
  STA MCT0
  RTS

; void tune_stop(void): the tune is over, and its voices let go.
F_tune_stop:
  LDX #TNLAST
TNSTOP1:
  LDA TNHOMEH,X
  BEQ TNSTOP2
  LDY TNREG,X
  LDA TNSUS,X
  STA TNSRR,Y
  LDA TNWAVE,X
  STA TNCTL,Y
TNSTOP2:
  LDA #$00
  STA TNNOTE,X
  DEX
  BPL TNSTOP1
  STA TNON
  RTS

; unsigned char tune_tick(void): plays one tick, and returns 1 when the tune is
; over.
F_tune_tick:
  LDA TNON
  BNE TNTICK1
  LDA #$01
  JMP TNRET
TNTICK1:
  INC TNTURN
  DEC TNCNT
  BEQ TNUNIT
  JMP TNSHAPE

; A new unit. First the notes that end, then all gates at once.
TNUNIT:
  LDA TNTEMPO
  STA TNCNT
  LDX #TNLAST
TNUN1:
  LDA TNHOMEH,X
  BEQ TNUN0
  DEC TNLEFT,X
  BEQ TNUN2
TNUN0:
  JMP TNUN7
TNUN2:
  LDA TNAT,X
  STA MCZA
  LDA TNATH,X
  STA MCZA+1
  LDY #$01
  LDA (MCZA),Y
  BNE TNUN4
  LDA TNROUND,X         ; the end of the table
  BEQ TNUN3
  DEC TNROUND,X
  BNE TNUN3
  JSR F_tune_stop
  LDA #$01
  JMP TNRET
TNUN3:
  LDA TNHOME,X
  STA TNAT,X
  LDA TNHOMEH,X
  STA TNATH,X
  JMP TNUN2
TNUN4:
  STA TNLEFT,X
  DEY
  TYA
  STA TNHELD,X
  LDA (MCZA),Y
  STA TNNOTE,X
  CLC
  LDA MCZA
  ADC #$02
  STA TNAT,X
  BCC TNUN5
  INC TNATH,X
TNUN5:
  LDA TNNOTE,X
  BEQ TNUN6
  CLC
  ADC TNSHIFT,X
  JSR TNPERI
  LDY TNREG,X
  LDA MCT0
  STA TNPER,X
  STA TNPLO,Y
  LDA MCT0+1
  STA TNPERH,X
  STA TNPHI,Y
  LDA #$01
  STA TNNEW,X
  JMP TNUN7
TNUN6:                  ; a rest: the note fades at its pitch
  LDY TNREG,X
  LDA TNSUS,X
  STA TNSRR,Y
  LDA TNWAVE,X
  STA TNCTL,Y
TNUN7:
  DEX
  BMI TNUNG
  JMP TNUN1
TNUNG:
  LDX #TNLAST
TNUN8:
  LDA TNNEW,X
  BEQ TNUN9
  DEC TNNEW,X
  LDY TNREG,X
  LDA TNSUS,X
  STA TNSRR,Y
  LDA TNWAVE,X          ; closed and open, so that the attack starts anew
  STA TNCTL,Y
  ORA #TNGATE
  STA TNCTL,Y
TNUN9:
  DEX
  BPL TNUN8

; The breath and the two sways.
TNSHAPE:
  LDX #TNLAST
TNSH1:
  LDA TNHOMEH,X
  BNE TNSH2
  JMP TNSH9
TNSH2:
  LDY TNREG,X
  STY MCT1
  LDA TNLEFT,X
  CMP #$01
  BNE TNSH4
  LDA TNCNT
  CMP TNBREA,X
  BNE TNSH4
  LDA TNAT,X            ; does the same note come next?
  STA MCZA
  LDA TNATH,X
  STA MCZA+1
  LDY #$01
  LDA (MCZA),Y
  BEQ TNSH3
  DEY
  LDA TNNOTE,X
  BEQ TNSH3
  CMP (MCZA),Y
  BNE TNSH3
  LDY MCT1
  LDA TNQUICK,X
  STA TNSRR,Y
  LDA TNWAVE,X
  STA TNCTL,Y
TNSH3:
  LDY MCT1
TNSH4:
  LDA TNWIDE,X
  BEQ TNSH6
  LDA TNTURN
  LSR A
  BCC TNSH6
  LDA TNWIDTH,X         ; a step every other tick
  ADC TNSTEP,X          ; carry is set, so it is taken off again
  SEC
  SBC #$01
  STA TNWIDTH,X
  STA TNDTY,Y
  CMP TNWIDE,X
  BEQ TNSH5
  CMP TNDUTY,X
  BNE TNSH6
TNSH5:
  LDA TNSTEP,X          ; $01 or $FF
  EOR #$FE
  STA TNSTEP,X
TNSH6:
  LDA TNSWAY,X
  BEQ TNSH9
  INC TNHELD,X
  BNE TNSH7
  LDA #$80
  STA TNHELD,X
TNSH7:
  CMP TNHELD,X
  BCS TNSH9
  LDA TNHELD,X
  LSR A
  AND #$07
  TAY
  LDA TNPERH,X          ; 1/256 of the period, 0 to 2 times
  STA MCT0
  LDA TNWAY,Y
  BEQ TNSHZ
  LSR A
  BCS TNSHY
  ASL MCT0
  JMP TNSHY
TNSHZ:
  STA MCT0
TNSHY:
  CPY #$04              ; the second half is upward
  LDY MCT1
  BCS TNSH8
  LDA TNPER,X
  ADC MCT0
  STA TNPLO,Y
  LDA TNPERH,X
  ADC #$00
  STA TNPHI,Y
  JMP TNSH9
TNSH8:
  LDA TNPER,X
  SBC MCT0
  STA TNPLO,Y
  LDA TNPERH,X
  SBC #$00
  STA TNPHI,Y
TNSH9:
  DEX
  BMI TNSHX
  JMP TNSH1
TNSHX:
  LDA #$00
  JMP TNRET

TNWAY:
  .byte 0, 1, 2, 1, 0, 1, 2, 1
TNREG:
  .byte $00, $10, $20
; The periods of the octave from C1 up, 1,023,000 / Hz.
TNOCT:
  .byte <31281, <29526, <27869, <26304, <24828, <23435, <22119, <20878, <19706, <18600, <17556, <16571
TNOCTH:
  .byte >31281, >29526, >27869, >26304, >24828, >23435, >22119, >20878, >19706, >18600, >17556, >16571

; What the tune has.
TNON:                   ; 1 while it plays
  .byte 0
TNTEMPO:
  .byte 0
TNCNT:                  ; ticks left of the unit
  .byte 0
TNTURN:                 ; ticks since the program started
  .byte 0
TNSEEN:                 ; the timer's count that was played
  .byte 0
; What each voice has: its table and the place in it, and the units left.
TNHOME:
  .byte 0, 0, 0
TNHOMEH:                ; 0 when the voice has no part
  .byte 0, 0, 0
TNAT:
  .byte 0, 0, 0
TNATH:
  .byte 0, 0, 0
TNLEFT:
  .byte 0, 0, 0
TNROUND:
  .byte 0, 0, 0
TNNOTE:
  .byte 0, 0, 0
TNNEW:                  ; 1 when a note starts on this tick
  .byte 0, 0, 0
TNPER:
  .byte 0, 0, 0
TNPERH:
  .byte 0, 0, 0
TNHELD:                 ; ticks since the note started
  .byte 0, 0, 0
TNWIDTH:                ; the pulse width now, and its step
  .byte 0, 0, 0
TNSTEP:
  .byte 0, 0, 0
; And its struct tune_voice.
TNWAVE:
  .byte 0, 0, 0
TNDUTY:
  .byte 0, 0, 0
TNSUS:
  .byte 0, 0, 0
TNSHIFT:
  .byte 0, 0, 0
TNBREA:
  .byte 0, 0, 0
TNQUICK:
  .byte 0, 0, 0
TNSWAY:
  .byte 0, 0, 0
TNWIDE:
  .byte 0, 0, 0
