; wheel.asm — CLS, then SETPAL slot 0 through the visible spectrum until a key.
;
; Loads at $0C00. Packed color 0 fills the page. Each frame points PALPTR
; at the next 4-byte RGBA in wheel, JSRs KSETPAL, BRK, and stops on KEYLAT.
; The table runs violet to red like light from about 380 nm to 700 nm,
; then wraps back to violet.

.include "../include/kernal.asm"

ZERO    = 0
SLOT    = 0
FRAMES  = 32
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

; wheel: 32 RGBA slots (R,G,B,A) for palette index 0, one every
; 320/31 nm from 380 nm (violet) to 700 nm (deep red). Colors follow Dan
; Bruton's wavelength-to-RGB approximation with gamma 0.8, dimmed toward
; both ends where the eye is less sensitive.
wheel:
  .byte 97, 0, 97, 255   ; 380 nm
  .byte 122, 0, 142, 255   ; 390 nm
  .byte 131, 0, 183, 255   ; 401 nm
  .byte 124, 0, 222, 255   ; 411 nm
  .byte 100, 0, 255, 255   ; 421 nm
  .byte 53, 0, 255, 255   ; 432 nm
  .byte 0, 19, 255, 255   ; 442 nm
  .byte 0, 83, 255, 255   ; 452 nm
  .byte 0, 135, 255, 255   ; 463 nm
  .byte 0, 182, 255, 255   ; 473 nm
  .byte 0, 227, 255, 255   ; 483 nm
  .byte 0, 255, 218, 255   ; 494 nm
  .byte 0, 255, 99, 255   ; 504 nm
  .byte 27, 255, 0, 255   ; 514 nm
  .byte 72, 255, 0, 255   ; 525 nm
  .byte 111, 255, 0, 255   ; 535 nm
  .byte 147, 255, 0, 255   ; 545 nm
  .byte 181, 255, 0, 255   ; 555 nm
  .byte 213, 255, 0, 255   ; 566 nm
  .byte 244, 255, 0, 255   ; 576 nm
  .byte 255, 235, 0, 255   ; 586 nm
  .byte 255, 201, 0, 255   ; 597 nm
  .byte 255, 166, 0, 255   ; 607 nm
  .byte 255, 128, 0, 255   ; 617 nm
  .byte 241, 83, 0, 255   ; 628 nm
  .byte 222, 37, 0, 255   ; 638 nm
  .byte 203, 0, 0, 255   ; 648 nm
  .byte 183, 0, 0, 255   ; 659 nm
  .byte 163, 0, 0, 255   ; 669 nm
  .byte 142, 0, 0, 255   ; 679 nm
  .byte 120, 0, 0, 255   ; 690 nm
  .byte 97, 0, 0, 255   ; 700 nm
