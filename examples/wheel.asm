; wheel.asm — CLS, then SETPAL slot 0 around a hue wheel until a key.
;
; Loads at $0C00. Packed color 0 fills the page. Each frame points PALPTR
; at the next 4-byte RGBA in wheel, JSRs KSETPAL, BRK, and stops on KEYLAT.

.include "../include/kernal.asm"

ZERO    = 0
SLOT    = 0
FRAMES  = 24
RGBA    = 4

HUEIDX  = $30

* = $0C00
  LDA #ZERO
  STA PACKCOL
  JSR KCLS
  LDA #ZERO
  STA HUEIDX
; Advance HUEIDX through wheel rows until KEYLAT.
frame:
  LDA HUEIDX
  ASL A
  ASL A
  CLC
  ADC #<wheel
  STA PALPTR
  LDA #ZERO
  ADC #>wheel
  STA PALPTRH
  LDX #SLOT
  JSR KSETPAL
  BRK
  LDA KEYLAT
  BNE done
  INC HUEIDX
  LDA HUEIDX
  CMP #FRAMES
  BCC frame
  LDA #ZERO
  STA HUEIDX
  JMP frame
done:
  RTS

; wheel: 24 RGBA slots (R,G,B,A) for palette index 0.
wheel:
  .byte 0, 0, 0, 255
  .byte 255, 0, 0, 255
  .byte 255, 85, 0, 255
  .byte 255, 170, 0, 255
  .byte 255, 255, 0, 255
  .byte 170, 255, 0, 255
  .byte 85, 255, 0, 255
  .byte 0, 255, 0, 255
  .byte 0, 255, 85, 255
  .byte 0, 255, 170, 255
  .byte 0, 255, 255, 255
  .byte 0, 170, 255, 255
  .byte 0, 85, 255, 255
  .byte 0, 0, 255, 255
  .byte 85, 0, 255, 255
  .byte 170, 0, 255, 255
  .byte 255, 0, 255, 255
  .byte 255, 0, 170, 255
  .byte 255, 0, 85, 255
  .byte 255, 0, 0, 255
  .byte 170, 0, 0, 255
  .byte 85, 0, 0, 255
  .byte 0, 0, 0, 255
  .byte 85, 0, 0, 255
