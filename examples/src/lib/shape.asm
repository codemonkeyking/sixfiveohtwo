; shape.asm - polygons and strokes from tables of small numbers (ADR 0180).
;
; A table has places around a point of its own, and the program says where on the
; page that point is. shape_size makes all of them larger, smaller or turned over.

SHFPOLY = $E3FD

; void shape_size(signed char sixteenths): 16 is as large as in the table, and -16
; the same upside down.
F_shape_size:
  LDY #$00
  LDA (MCSP),Y
  STA SHSIZE
  RTS

; unsigned char shape_fill(const signed char* points, unsigned char n, int x, int y,
; unsigned char color): 0, or $FF for more than 16 points.
F_shape_fill:
  LDY #$06
  LDA (MCSP),Y
  BEQ SHRET             ; nothing
  CMP #$11
  BCC SHFILL1
  LDA #$FF
  JMP SHRET
SHFILL1:
  STA SHCOUNT
  ASL A
  STA SHLEFT            ; numbers
  LDY #$08
  JSR SHREAD
  LDA #$01              ; signed
  STA SHSIGN
  JSR SHPLACE

; Fill SHCOUNT points of SHPTS with the color, which is the last argument.
SHDRAW:
  LDA #<SHPTS
  STA $16
  LDA #>SHPTS
  STA $17
  LDA MCSP              ; a page to work in, below the soft stack
  STA $18
  LDX MCSP+1
  DEX
  STX $19
  LDY #$00
  LDA (MCSP),Y
  LDY SHCOUNT
  JSR SHFPOLY
  LDA #$00

; Return A.
SHRET:
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

; MCZA = the pointer at Y in the arguments.
SHREAD:
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  RTS

; SHPTS = SHLEFT numbers from MCZA on, x and y in turn, in the size and at the
; place of the arguments at 4 and 2.
SHPLACE:
  LDA #$00
  STA SHAT
SHPLA1:
  LDY SHAT
  LDA (MCZA),Y
  JSR SHSCALE
  LDA SHAT
  LSR A
  LDY #$04              ; x, or y for the odd ones
  BCC SHPLA2
  LDY #$02
SHPLA2:
  LDA SHAT
  ASL A
  TAX
  CLC
  LDA MCT0
  ADC (MCSP),Y
  STA SHPTS,X
  INY
  LDA MCT0+1
  ADC (MCSP),Y
  STA SHPTS+1,X
  INC SHAT
  DEC SHLEFT
  BNE SHPLA1
  RTS

; MCT0 = A * SHSIZE / 16. A is signed when SHSIGN is 1.
SHSCALE:
  LDX #$00              ; 1 when the result is below 0
  LDY SHSIGN
  BEQ SHSCA1
  CMP #$00
  BPL SHSCA1
  INX
  EOR #$FF
  CLC
  ADC #$01
SHSCA1:
  STA MCT1
  LDA SHSIZE
  BPL SHSCA2
  INX
  EOR #$FF
  CLC
  ADC #$01
SHSCA2:
  STA MCT1+1
  LDA #$00
  STA MCT0
  LDY #$08              ; A and MCT0 = the product
SHSCA3:
  LSR MCT1
  BCC SHSCA4
  CLC
  ADC MCT1+1
SHSCA4:
  ROR A
  ROR MCT0
  DEY
  BNE SHSCA3
  LDY #$04
SHSCA5:
  LSR A
  ROR MCT0
  DEY
  BNE SHSCA5
  STA MCT0+1
  TXA
  LSR A
  BCC SHSCA6
  SEC
  LDA #$00
  SBC MCT0
  STA MCT0
  LDA #$00
  SBC MCT0+1
  STA MCT0+1
SHSCA6:
  RTS

; const unsigned char* shape_stroke(const unsigned char* s, int x, int y, unsigned
; char color): one stroke of a brush of three pixels, from s[0], s[1] to s[2],
; s[3]. Returns the place of the next one, or 0 when s is at the 255 of the end.
F_shape_stroke:
  LDY #$06
  JSR SHREAD
  LDY #$00
  LDA (MCZA),Y
  CMP #$FF
  BNE SHSTR1
  LDA #$00
  JMP SHRET
SHSTR1:
  STY SHSIGN
  LDA #$04
  STA SHLEFT
  STA SHCOUNT
  JSR SHPLACE
  LDX #$00              ; how far it goes to the side, and down
  JSR SHFAR
  STA MCT2
  LDX #$02
  JSR SHFAR
  STA MCT3
  CMP MCT2
  BCS SHSTR3
  LDX #$02              ; more to the side: wide up and down
  LDA MCT3
  BNE SHSTR2
  LDX #$00
  JSR SHCAP
  LDX #$02
SHSTR2:
  JMP SHSTR4
SHSTR3:
  LDX #$00
  LDA MCT2
  BNE SHSTR4
  LDX #$02
  JSR SHCAP
  LDX #$00
SHSTR4:
  STX MCT4
  LDX #$03              ; the other side of the brush goes back
SHSTR5:
  LDA SHPTS,X
  STA SHPTS+12,X
  LDA SHPTS+4,X
  STA SHPTS+8,X
  DEX
  BPL SHSTR5
  LDX MCT4
  JSR SHDEC
  INX
  INX
  INX
  INX
  JSR SHDEC
  INX
  INX
  INX
  INX
  JSR SHINC
  INX
  INX
  INX
  INX
  JSR SHINC
  JSR SHDRAW
  CLC
  LDY #$06
  LDA (MCSP),Y
  ADC #$04
  STA MCAC
  INY
  LDA (MCSP),Y
  ADC #$00
  STA MCACH
  RTS

; A = how far the two ends are apart in x, or y for X = 2, up to 255.
SHFAR:
  SEC
  LDA SHPTS+4,X
  SBC SHPTS,X
  TAY
  LDA SHPTS+5,X
  SBC SHPTS+1,X
  BEQ SHFAR2
  CMP #$FF
  BNE SHFAR1
  TYA
  BEQ SHFAR1
  EOR #$FF
  CLC
  ADC #$01
  RTS
SHFAR1:
  LDA #$FF
  RTS
SHFAR2:
  TYA
  RTS

; A level or upright stroke is a pixel longer at both ends.
SHCAP:
  LDA SHPTS+4,X
  CMP SHPTS,X
  LDA SHPTS+5,X
  SBC SHPTS+1,X
  BVC SHCAP1
  EOR #$80
SHCAP1:
  BMI SHCAP2
  JSR SHDEC
  INX
  INX
  INX
  INX
  JMP SHINC
SHCAP2:
  JSR SHINC
  INX
  INX
  INX
  INX
  JMP SHDEC

SHDEC:
  LDA SHPTS,X
  BNE SHDEC1
  DEC SHPTS+1,X
SHDEC1:
  DEC SHPTS,X
  RTS

SHINC:
  INC SHPTS,X
  BNE SHINC1
  INC SHPTS+1,X
SHINC1:
  RTS

SHSIZE:
  .byte $10
SHCOUNT:
  .byte 0
SHLEFT:
  .byte 0
SHAT:
  .byte 0
SHSIGN:
  .byte 0
SHPTS:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
