; mandel.asm — Mandelbrot set on the 320x200 8 bpp aux plane.
;
; Loads at $0C00. GRAPH, BCLS, SETPAL a dim ramp, then for each
; pixel iterate z -> z^2 + c until |z|^2 > 4 or MAXIT. Store the
; iteration in a 320-byte row and HLINE it and the conjugate row.
; BRK after each pair so the host can paint. RTS when KEYLAT is set.
; Q4.12. View Re in [-2.25, 0.75], Im symmetric about 0.
; https://en.wikipedia.org/wiki/Mandelbrot_set

.include "../include/kernal.asm"

ZERO    = 0
ONEVAL  = 1
MAXIT   = 16
WIDLO   = $40
WIDHI   = $01
HALFRW  = 100
MIRROR  = 199
DXVAL   = 38
DYVAL   = 52
XMINL   = $00
XMINH   = $DC
YMINL   = $CA
YMINH   = $EB
ESCVAL  = $40
TWOQHI  = $20
NEGTWO  = $E0
ONEHI   = $10
QTRHI   = $04
P2LIMH  = $01

PIXLO   = $30
PIXHI   = $31
ROWY    = $32
ITER    = $33
ZXLO    = $34
ZXHI    = $35
ZYLO    = $36
ZYHI    = $37
CXLO    = $38
CXHI    = $39
CYLO    = $3A
CYHI    = $3B
SQXLO   = $3C
SQXHI   = $3D
SQYLO   = $3E
SQYHI   = $3F
TMPLO   = $4E
TMPHI   = $4F
ROWBUF  = $1000
PALSLOTS = 17

* = $0C00
  JSR KGRAPH
  JSR KBCLS
  JSR loadpal
  LDA #YMINL
  STA CYLO
  LDA #YMINH
  STA CYHI
  LDA #ZERO
  STA ROWY
rowloop:
  LDA #XMINL
  STA CXLO
  LDA #XMINH
  STA CXHI
  LDA #ZERO
  STA PIXLO
collo:
  JSR iterate
  LDY PIXLO
  LDA ITER
  STA ROWBUF,Y
  JSR stepx
  INC PIXLO
  BNE collo
colhi:
  JSR iterate
  LDY PIXLO
  LDA ITER
  STA ROWBUF+$100,Y
  JSR stepx
  INC PIXLO
  LDA PIXLO
  CMP #WIDLO
  BNE colhi
  LDY ROWY
  JSR blitrow
  LDA #MIRROR
  SEC
  SBC ROWY
  TAY
  JSR blitrow
  BRK
  LDA KEYLAT
  BNE finished
  CLC
  LDA CYLO
  ADC #DYVAL
  STA CYLO
  LDA CYHI
  ADC #ZERO
  STA CYHI
  INC ROWY
  LDA ROWY
  CMP #HALFRW
  BNE rowloop
finished:
  JSR KRDKEY
  JSR KTEXT
  RTS

stepx:
  CLC
  LDA CXLO
  ADC #DXVAL
  STA CXLO
  LDA CXHI
  ADC #ZERO
  STA CXHI
  RTS

blitrow:
  LDA #ZERO
  STA BITX
  STA BITXH
  LDA #<ROWBUF
  STA LINPTR
  LDA #>ROWBUF
  STA LINPTRH
  LDA #WIDLO
  STA LINLEN
  LDA #WIDHI
  STA LINLENH
  JMP KHLINE

; ITER = count for c (Q4.12). z starts at c.
iterate:
  LDA CXLO
  STA ZXLO
  LDA CXHI
  STA ZXHI
  LDA CYLO
  STA ZYLO
  LDA CYHI
  STA ZYHI
  LDA #ONEVAL
  STA ITER
  JSR farout
  BCC itchk
  JMP escaped
itchk:
  JSR inbulb
  BCC itloop
  JMP inset
itloop:
  LDA ZXLO
  STA MULALO
  LDA ZXHI
  STA MULAHI
  JSR q12sq
  LDA MULALO
  STA SQXLO
  LDA MULAHI
  STA SQXHI
  LDA ZYLO
  STA MULALO
  LDA ZYHI
  STA MULAHI
  JSR q12sq
  LDA MULALO
  STA SQYLO
  LDA MULAHI
  STA SQYHI
  CLC
  LDA SQXLO
  ADC SQYLO
  LDA SQXHI
  ADC SQYHI
  BCS escaped
  CMP #ESCVAL
  BCS escaped
  SEC
  LDA SQXLO
  SBC SQYLO
  STA TMPLO
  LDA SQXHI
  SBC SQYHI
  STA TMPHI
  CLC
  LDA TMPLO
  ADC CXLO
  STA TMPLO
  LDA TMPHI
  ADC CXHI
  STA TMPHI
  LDA ZXLO
  STA MULALO
  LDA ZXHI
  STA MULAHI
  LDA ZYLO
  STA MULBLO
  LDA ZYHI
  STA MULBHI
  JSR q12mul
  ASL MULALO
  ROL MULAHI
  CLC
  LDA MULALO
  ADC CYLO
  STA ZYLO
  LDA MULAHI
  ADC CYHI
  STA ZYHI
  LDA TMPLO
  STA ZXLO
  LDA TMPHI
  STA ZXHI
  INC ITER
  LDA ITER
  CMP #MAXIT
  BEQ inset
  JMP itloop
inset:
  LDA #ZERO
  STA ITER
  RTS
escaped:
  RTS

; C set if |cx|>2 or |cy|>2 (then |c|^2>4).
farout:
  LDA CXHI
  BPL farxp
  CMP #NEGTWO
  BCC faryes
  JMP fary
farxp:
  CMP #TWOQHI
  BCC fary
  BNE faryes
  LDA CXLO
  BEQ fary
faryes:
  SEC
  RTS
fary:
  LDA CYHI
  BPL faryp
  CMP #NEGTWO
  BCC faryes
  CLC
  RTS
faryp:
  CMP #TWOQHI
  BCC farno
  BNE faryes
  LDA CYLO
  BNE faryes
farno:
  CLC
  RTS

; C set if c is in the period-2 bulb or main cardioid.
inbulb:
  LDA CYLO
  STA MULALO
  LDA CYHI
  STA MULAHI
  JSR q12sq
  LDA MULALO
  STA SQYLO
  LDA MULAHI
  STA SQYHI
  CLC
  LDA CXLO
  ADC #ZERO
  STA MULALO
  LDA CXHI
  ADC #ONEHI
  STA MULAHI
  JSR q12sq
  CLC
  LDA MULALO
  ADC SQYLO
  STA TMPLO
  LDA MULAHI
  ADC SQYHI
  BCS incard
  CMP #P2LIMH
  BCS incard
  JMP inyes
incard:
  SEC
  LDA CXLO
  SBC #ZERO
  STA TMPLO
  LDA CXHI
  SBC #QTRHI
  STA TMPHI
  LDA TMPLO
  STA MULALO
  LDA TMPHI
  STA MULAHI
  JSR q12sq
  CLC
  LDA MULALO
  ADC SQYLO
  STA SQXLO
  LDA MULAHI
  ADC SQYHI
  STA SQXHI
  CLC
  LDA SQXLO
  ADC TMPLO
  STA MULBLO
  LDA SQXHI
  ADC TMPHI
  STA MULBHI
  LDA SQXLO
  STA MULALO
  LDA SQXHI
  STA MULAHI
  JSR q12mul
  LDA SQYHI
  LSR A
  STA TMPHI
  LDA SQYLO
  ROR A
  STA TMPLO
  LSR TMPHI
  ROR TMPLO
  LDA MULAHI
  BMI inyes
  LDA MULALO
  CMP TMPLO
  LDA MULAHI
  SBC TMPHI
  BCC inyes
  CLC
  RTS
inyes:
  SEC
  RTS

; Square (abs + UMUL body) then Q4.12 shift.
q12sq:
  LDA MULAHI
  BPL sqpos
  LDA #ZERO
  SEC
  SBC MULALO
  STA MULALO
  LDA #ZERO
  SBC MULAHI
  STA MULAHI
sqpos:
  LDA MULALO
  STA MULBLO
  LDA MULAHI
  STA MULBHI
  JSR UMULBD
  JMP q12shr

; SMUL body then Q4.12 shift.
q12mul:
  JSR SMULBD
q12shr:
  LDA PROD1
  STA PROD0
  LDA PROD2
  STA PROD1
  LDA PROD3
  STA PROD2
  CMP #$80
  LDA #ZERO
  BCC q12pos
  LDA #$FF
q12pos:
  STA PROD3
  LDA PROD3
  CMP #$80
  ROR PROD3
  ROR PROD2
  ROR PROD1
  ROR PROD0
  LDA PROD3
  CMP #$80
  ROR PROD3
  ROR PROD2
  ROR PROD1
  ROR PROD0
  LDA PROD3
  CMP #$80
  ROR PROD3
  ROR PROD2
  ROR PROD1
  ROR PROD0
  LDA PROD3
  CMP #$80
  ROR PROD3
  ROR PROD2
  ROR PROD1
  ROR PROD0
  LDA PROD0
  STA MULALO
  LDA PROD1
  STA MULAHI
  RTS

loadpal:
  LDX #ZERO
palone:
  TXA
  ASL A
  ASL A
  CLC
  ADC #<pal
  STA PALPTR
  LDA #ZERO
  ADC #>pal
  STA PALPTRH
  JSR KSETPAL
  INX
  CPX #PALSLOTS
  BNE palone
  RTS

; Dim escape-time colors (R,G,B,A); slot 0 is the interior.
pal:
  .byte 0, 0, 0, 255
  .byte 8, 8, 24, 255
  .byte 12, 16, 40, 255
  .byte 16, 24, 48, 255
  .byte 20, 20, 56, 255
  .byte 32, 16, 48, 255
  .byte 40, 8, 40, 255
  .byte 48, 12, 32, 255
  .byte 40, 20, 24, 255
  .byte 28, 28, 16, 255
  .byte 16, 36, 24, 255
  .byte 8, 36, 36, 255
  .byte 4, 32, 48, 255
  .byte 8, 24, 40, 255
  .byte 12, 16, 32, 255
  .byte 8, 8, 20, 255
  .byte 4, 4, 12, 255
