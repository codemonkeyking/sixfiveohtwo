; orbits.asm — Sun plus Mercury through Saturn on 320x200 8 bpp.
;
; GRAPH, SETPAL, then each frame BCLS and fill disks.
; Circular Kepler about a fixed Sun (1 AU = 16 px, Saturn 9.5 AU = 152 px).
; Mercury's 0.39 AU is 6 px, inside the sun disk (r=4); orbit is drawn at
; 8 px (one sun radius of clearance). 16-bit X so Saturn does not wrap
; at column 256. Start at Voyager 1 launch (1977-09-05 heliocentric:
; Mercury 342°, Venus 78°, Earth 342°, Mars 53°, Jupiter 82°, Saturn
; 141°). Voyager 1 is a green pixel: Earth→Jupiter→Saturn then outbound;
; the path is stored at $4000 and redrawn after BCLS so it stays.
; One Earth year is 1 minute of host clock. BRK per frame; KEYLAT then TEXT.

.include "../include/kernal.asm"

ZERO    = 0
ONEVAL  = 1
CXLO    = 160
CYVAL   = 100
HOFF    = 8
VOFF    = 12
EOFF    = 16
MOFF    = 24
JOFF    = 80
SATOFF  = 152
RSUN    = 4
RJUP    = 3
RSAT    = 2
REARTH  = 1
RVEN    = 1
RMARS   = 1
RMERC   = 1
COLSUN  = 14
COLHG   = 6
COLV    = 7
COLE    = 3
COLM    = 2
COLJ    = 8
COLSAT  = 11
COLVY   = 5
DRJS    = 72
VBASE   = $4000
VEND    = $4C00 ; 1024 trail points, one every 4 frames (~6.8 years)
TRAILM  = 3     ; record when the frame count AND TRAILM is 0
; Voyager 1 mission clock, years x 256 (one Earth orbit is one year):
; launch 1977-09-05, Jupiter 1979-03-05 (546 days, 1.495 yr), Saturn
; 1980-11-12 (1164 days, 3.187 yr). Outbound ~3.5 AU/yr = 56 px/yr.
TJLO    = $7F   ; TJ = 383
TJHI    = $01
TSLO    = $30   ; TS = 816
TSHI    = $03
TSJLO   = $B1   ; TS - TJ = 433
TSJHI   = $01
OUTV    = 7     ; outbound px = (T - TS) * 7 / 32
OUTMXL  = $D7   ; (T - TS) >= 471 puts Voyager past radius 255
OUTMXH  = $01
JENCLO  = $73
JENCHI  = $5A
SENCLO  = $44
SENCHI  = $80
RADMX   = 64
MASK6   = $3F
QUADBT  = $40
SIGNBT  = $80
SHSIX   = 6
; ~102000 cycles/frame at 1023000 Hz → ~603 frames / 1 min. BCLS is one
; memory-manager fill (ADR 0067), so a frame is mostly the bodies.
STEPL   = $6D
STEPH   = 0
HSTEPL  = $C3
HSTEPH  = 1
VSTEPL  = $B1
VSTEPH  = 0
MSTEPL  = $3A
MSTEPH  = 0
STEPJ   = 9     ; Jupiter 9 + $30/256 = 9.1875 per frame: 11.864 yr
STEPJF  = $30
SSTEP   = 3     ; Saturn 3 + $B3/256 = 3.699 per frame: 29.466 yr
SSTEPF  = $B3
HPHLO   = $E1
HPHHI   = $F2
VPHLO   = $84
VPHHI   = $37
EPHLO   = $6D
EPHHI   = $F3
MPHLO   = $74
MPHHI   = $25
JPHLO   = $19
JPHHI   = $3A
SPHLO   = $6C
SPHHI   = $64

VANGLO  = $30
VANGHI  = $31
EANGLO  = $32
EANGHI  = $33
MANGLO  = $34
MANGHI  = $35
JANGLO  = $36
JANGHI  = $37
SANGLO  = $38
SANGHI  = $39
ANGLE   = $3A
RADIUS  = $3B
COSEV   = $3C
COSEVH  = $3D
SINEV   = $3E
SINEVH  = $3F
TABIX   = $40
SX      = $41
SY      = $42
VX      = $43
VXHI    = $44
VY      = $45
EX      = $46
EXHI    = $47
EY      = $48
MX      = $49
MXHI    = $4A
MY      = $4B
JX      = $4C
JXHI    = $4D
JY      = $4E
SATX    = $4F
SATXH   = $50
SATY    = $51
QUADX   = $52
SCRCNT  = $53
BLOBR   = $54
COLR    = $55
CENTX   = $56
CENTXH  = $57
CENTY   = $58
DYOFF   = $59
HALFW   = $5A
R2LO    = $5B
R2HI    = $5C
ROWY    = $5D
POSX    = $5E
POSXH   = $5F
POSY    = $60
HANGLO  = $61
HANGHI  = $62
MERX    = $63
MERXHI  = $64
MERY    = $65
FRLO    = $66
FRHI    = $67
VNEXT   = $68
VNEXTH  = $69
WALK    = $6A
WALKH   = $6B
UVAL    = $6C
STALO   = $6D
STAHI   = $6E
ENDLO   = $6F
ENDHI   = $70
MTFR    = $74   ; mission clock fraction (1/65536 yr)
MTLO    = $75   ; T = MTHI:MTLO, years x 256
MTHI    = $76
JFRAC   = $77   ; Jupiter phase fraction byte
SFRAC   = $78   ; Saturn phase fraction byte
DIVLO   = $79   ; makeu divisor (outside the kernal's $00-$09)
DIVHI   = $7A
TMPV    = $7B

* = $0800
  JSR KGRAPH
  JSR loadpal
  LDA #CXLO
  STA SX
  LDA #CYVAL
  STA SY
  LDA #HPHLO
  STA HANGLO
  LDA #HPHHI
  STA HANGHI
  LDA #VPHLO
  STA VANGLO
  LDA #VPHHI
  STA VANGHI
  LDA #EPHLO
  STA EANGLO
  LDA #EPHHI
  STA EANGHI
  LDA #MPHLO
  STA MANGLO
  LDA #MPHHI
  STA MANGHI
  LDA #JPHLO
  STA JANGLO
  LDA #JPHHI
  STA JANGHI
  LDA #SPHLO
  STA SANGLO
  LDA #SPHHI
  STA SANGHI
  LDA #ZERO
  STA FRLO
  STA FRHI
  STA MTFR
  STA MTLO
  STA MTHI
  STA JFRAC
  STA SFRAC
  LDA #<VBASE
  STA VNEXT
  LDA #>VBASE
  STA VNEXTH
  JSR bodies
frame:
  JSR KBCLS
  JSR draw
  JSR plotvoy
  BRK
  LDA KEYLAT
  BNE done
  JSR step
  JMP frame
done:
  JSR KTEXT
  RTS

; Advance phases, then map to pixels.
step:
  CLC
  LDA HANGLO
  ADC #HSTEPL
  STA HANGLO
  LDA HANGHI
  ADC #HSTEPH
  STA HANGHI
  CLC
  LDA VANGLO
  ADC #VSTEPL
  STA VANGLO
  LDA VANGHI
  ADC #VSTEPH
  STA VANGHI
  CLC
  LDA EANGLO
  ADC #STEPL
  STA EANGLO
  LDA EANGHI
  ADC #STEPH
  STA EANGHI
  CLC
  LDA MANGLO
  ADC #MSTEPL
  STA MANGLO
  LDA MANGHI
  ADC #MSTEPH
  STA MANGHI
  CLC
  LDA JFRAC
  ADC #STEPJF
  STA JFRAC
  LDA JANGLO
  ADC #STEPJ
  STA JANGLO
  LDA JANGHI
  ADC #ZERO
  STA JANGHI
  CLC
  LDA SFRAC
  ADC #SSTEPF
  STA SFRAC
  LDA SANGLO
  ADC #SSTEP
  STA SANGLO
  LDA SANGHI
  ADC #ZERO
  STA SANGHI
; Mission clock: Earth's step, unwrapped.
  CLC
  LDA MTFR
  ADC #STEPL
  STA MTFR
  LDA MTLO
  ADC #STEPH
  STA MTLO
  LDA MTHI
  ADC #ZERO
  STA MTHI
  INC FRLO
  BNE fr1
  INC FRHI
fr1:
  JSR bodies
  RTS

; Polar map each planet from its phase high byte.
bodies:
  LDA HANGHI
  STA ANGLE
  LDA #HOFF
  STA RADIUS
  JSR polar
  JSR addxy
  LDA POSX
  STA MERX
  LDA POSXH
  STA MERXHI
  LDA POSY
  STA MERY
  LDA VANGHI
  STA ANGLE
  LDA #VOFF
  STA RADIUS
  JSR polar
  JSR addxy
  LDA POSX
  STA VX
  LDA POSXH
  STA VXHI
  LDA POSY
  STA VY
  LDA EANGHI
  STA ANGLE
  LDA #EOFF
  STA RADIUS
  JSR polar
  JSR addxy
  LDA POSX
  STA EX
  LDA POSXH
  STA EXHI
  LDA POSY
  STA EY
  LDA MANGHI
  STA ANGLE
  LDA #MOFF
  STA RADIUS
  JSR polar
  JSR addxy
  LDA POSX
  STA MX
  LDA POSXH
  STA MXHI
  LDA POSY
  STA MY
  LDA JANGHI
  STA ANGLE
  LDA #JOFF
  STA RADIUS
  JSR polar
  JSR addxy
  LDA POSX
  STA JX
  LDA POSXH
  STA JXHI
  LDA POSY
  STA JY
  LDA SANGHI
  STA ANGLE
  LDA #SATOFF
  STA RADIUS
  JSR polar
  JSR addxy
  LDA POSX
  STA SATX
  LDA POSXH
  STA SATXH
  LDA POSY
  STA SATY
  RTS

; CX/CY plus 16-bit signed sin/cos.
addxy:
  CLC
  LDA #CXLO
  ADC COSEV
  STA POSX
  LDA #ZERO
  ADC COSEVH
  STA POSXH
  CLC
  LDA #CYVAL
  ADC SINEV
  STA POSY
  RTS

; ANGLE 0-255 → 16-bit signed SINEV/COSEV (radius * sin/cos / 64).
polar:
  LDA ANGLE
  CLC
  ADC #QUADBT
  JSR sine8
  LDA SINEV
  STA COSEV
  LDA SINEVH
  STA COSEVH
  LDA ANGLE
  JSR sine8
  RTS

; A = phase 0-255. 16-bit signed result in SINEV/SINEVH.
sine8:
  STA QUADX
  AND #MASK6
  STA TABIX
  LDA QUADX
  AND #QUADBT
  BEQ sinedn
  LDA #RADMX
  SEC
  SBC TABIX
  STA TABIX
sinedn:
  LDX TABIX
  LDA sintab,X
  STA MULALO
  LDA RADIUS
  STA MULBLO
  LDA #ZERO
  STA MULAHI
  STA MULBHI
  JSR KUMUL
  LDA #SHSIX
  STA SCRCNT
shr6:
  LSR PROD1
  ROR PROD0
  DEC SCRCNT
  BNE shr6
  LDA QUADX
  AND #SIGNBT
  BEQ sinpos
  LDA #ZERO
  SEC
  SBC PROD0
  STA SINEV
  LDA #ZERO
  SBC PROD1
  STA SINEVH
  RTS
sinpos:
  LDA PROD0
  STA SINEV
  LDA PROD1
  STA SINEVH
  RTS

draw:
  LDA SX
  STA BITX
  LDA #ZERO
  STA BITXH
  LDA #RSUN
  STA BLOBR
  LDY SY
  LDA #COLSUN
  JSR disk
  LDA MERX
  STA BITX
  LDA MERXHI
  STA BITXH
  LDA #RMERC
  STA BLOBR
  LDY MERY
  LDA #COLHG
  JSR disk
  LDA VX
  STA BITX
  LDA VXHI
  STA BITXH
  LDA #RVEN
  STA BLOBR
  LDY VY
  LDA #COLV
  JSR disk
  LDA EX
  STA BITX
  LDA EXHI
  STA BITXH
  LDA #REARTH
  STA BLOBR
  LDY EY
  LDA #COLE
  JSR disk
  LDA MX
  STA BITX
  LDA MXHI
  STA BITXH
  LDA #RMARS
  STA BLOBR
  LDY MY
  LDA #COLM
  JSR disk
  LDA JX
  STA BITX
  LDA JXHI
  STA BITXH
  LDA #RJUP
  STA BLOBR
  LDY JY
  LDA #COLJ
  JSR disk
  LDA SATX
  STA BITX
  LDA SATXH
  STA BITXH
  LDA #RSAT
  STA BLOBR
  LDY SATY
  LDA #COLSAT
  JSR disk
  RTS

; Voyager 1: lerp Earth→Jupiter→Saturn on the mission clock, then outbound;
; a trail point every 4 frames at $4000.
plotvoy:
  JSR voypos
  LDA FRLO
  AND #TRAILM
  BNE voydraw
  LDA VNEXT
  CMP #<VEND
  LDA VNEXTH
  SBC #>VEND
  BCS voydraw
voyok:
  LDY #ZERO
  LDA POSX
  STA (VNEXT),Y
  INY
  LDA POSXH
  STA (VNEXT),Y
  INY
  LDA POSY
  STA (VNEXT),Y
  CLC
  LDA VNEXT
  ADC #3
  STA VNEXT
  LDA VNEXTH
  ADC #ZERO
  STA VNEXTH
voydraw:
  LDA #<VBASE
  STA WALK
  LDA #>VBASE
  STA WALKH
voylp:
  LDA WALK
  CMP VNEXT
  LDA WALKH
  SBC VNEXTH
  BCS voyrts
  LDY #ZERO
  LDA (WALK),Y
  STA BITX
  INY
  LDA (WALK),Y
  STA BITXH
  INY
  LDA (WALK),Y
  TAY
  LDA #COLVY
  JSR KHPLOT
  CLC
  LDA WALK
  ADC #3
  STA WALK
  LDA WALKH
  ADC #ZERO
  STA WALKH
  JMP voylp
voyrts:
  RTS

; Voyager's position from the mission clock T (years x 256).
voypos:
  LDA MTLO
  CMP #TJLO
  LDA MTHI
  SBC #TJHI
  BCC vseg1
  LDA MTLO
  CMP #TSLO
  LDA MTHI
  SBC #TSHI
  BCC vseg2
; After Saturn: outward along Saturn's encounter angle at 7/32 px per
; 1/256 year (56 px per year).
  LDA #SENCHI
  STA ANGLE
  SEC
  LDA MTLO
  SBC #TSLO
  STA MULALO
  LDA MTHI
  SBC #TSHI
  STA MULAHI
  LDA MULALO
  CMP #OUTMXL
  LDA MULAHI
  SBC #OUTMXH
  BCS voymax
  LDA #OUTV
  STA MULBLO
  LDA #ZERO
  STA MULBHI
  JSR KUMUL
  LDA PROD1
  ASL A
  ASL A
  ASL A
  STA TMPV
  LDA PROD0
  LSR A
  LSR A
  LSR A
  LSR A
  LSR A
  ORA TMPV
  CLC
  ADC #SATOFF
  BCS voymax
  STA RADIUS
  JMP voygo
voymax:
  LDA #$FF
  STA RADIUS
  JMP voygo
; Launch to Jupiter: u = T * 255 / TJ.
vseg1:
  LDA MTLO
  STA MULALO
  LDA MTHI
  STA MULAHI
  LDA #TJLO
  STA DIVLO
  LDA #TJHI
  STA DIVHI
  JSR makeu
  LDA #EPHLO
  STA STALO
  LDA #EPHHI
  STA STAHI
  LDA #JENCLO
  STA ENDLO
  LDA #JENCHI
  STA ENDHI
  JSR lerpang
  LDA UVAL
  LSR A
  LSR A
  CLC
  ADC #EOFF
  STA RADIUS
  JMP voygo
; Jupiter to Saturn: u = (T - TJ) * 255 / (TS - TJ).
vseg2:
  SEC
  LDA MTLO
  SBC #TJLO
  STA MULALO
  LDA MTHI
  SBC #TJHI
  STA MULAHI
  LDA #TSJLO
  STA DIVLO
  LDA #TSJHI
  STA DIVHI
  JSR makeu
  LDA #JENCLO
  STA STALO
  LDA #JENCHI
  STA STAHI
  LDA #SENCLO
  STA ENDLO
  LDA #SENCHI
  STA ENDHI
  JSR lerpang
  LDA UVAL
  STA MULALO
  LDA #ZERO
  STA MULAHI
  LDA #DRJS
  STA MULBLO
  LDA #ZERO
  STA MULBHI
  JSR KUMUL
  CLC
  LDA #JOFF
  ADC PROD1
  STA RADIUS
voygo:
  JSR polar
  JMP addxy

; UVAL = MULAHI:MULALO * 255 / DIVHI:DIVLO (caller keeps the quotient <= 255).
makeu:
  LDA #$FF
  STA MULBLO
  LDA #ZERO
  STA MULBHI
  JSR KUMUL
  LDA DIVLO
  STA MULALO
  LDA DIVHI
  STA MULAHI
  JSR KUDIV
  LDA PROD0
  STA UVAL
  RTS

lerpang:
  SEC
  LDA ENDLO
  SBC STALO
  STA MULBLO
  LDA ENDHI
  SBC STAHI
  STA MULBHI
  LDA UVAL
  STA MULALO
  LDA #ZERO
  STA MULAHI
  JSR KSMUL
  CLC
  LDA STALO
  ADC PROD1
  STA STALO
  LDA STAHI
  ADC PROD2
  STA ANGLE
  RTS

; Filled disk: center BITX/Y, radius BLOBR, color A. HPLOT clips.
disk:
  STA COLR
  STY CENTY
  LDA BITX
  STA CENTX
  LDA BITXH
  STA CENTXH
  LDA #ZERO
  STA DYOFF
drow:
  LDA BLOBR
  STA MULALO
  STA MULBLO
  LDA #ZERO
  STA MULAHI
  STA MULBHI
  JSR KUMUL
  LDA PROD0
  STA R2LO
  LDA PROD1
  STA R2HI
  LDA DYOFF
  STA MULALO
  STA MULBLO
  LDA #ZERO
  STA MULAHI
  STA MULBHI
  JSR KUMUL
  SEC
  LDA R2LO
  SBC PROD0
  STA MULALO
  LDA R2HI
  SBC PROD1
  STA MULAHI
  JSR KUSQRT
  LDA MULALO
  STA HALFW
  LDA CENTY
  CLC
  ADC DYOFF
  JSR dspan
  LDA DYOFF
  BEQ dnext
  LDA CENTY
  SEC
  SBC DYOFF
  JSR dspan
dnext:
  INC DYOFF
  LDA DYOFF
  CMP BLOBR
  BCC drow
  BEQ drow
  RTS

dspan:
  STA ROWY
  LDA CENTX
  SEC
  SBC HALFW
  STA BITX
  LDA CENTXH
  SBC #ZERO
  STA BITXH
  LDA HALFW
  ASL A
  CLC
  ADC #ONEVAL
  TAX
dpix:
  LDA COLR
  LDY ROWY
  JSR KHPLOT
  INC BITX
  BNE dinc
  INC BITXH
dinc:
  DEX
  BNE dpix
  RTS

loadpal:
  LDA #<pal
  STA PALPTR
  LDA #>pal
  STA PALPTRH
  LDX #COLSUN
  JSR KSETPAL
  LDA #<palg
  STA PALPTR
  LDA #>palg
  STA PALPTRH
  LDX #COLVY
  JSR KSETPAL
  LDA #<palh
  STA PALPTR
  LDA #>palh
  STA PALPTRH
  LDX #COLHG
  JSR KSETPAL
  LDA #<palv
  STA PALPTR
  LDA #>palv
  STA PALPTRH
  LDX #COLV
  JSR KSETPAL
  LDA #<pale
  STA PALPTR
  LDA #>pale
  STA PALPTRH
  LDX #COLE
  JSR KSETPAL
  LDA #<palm
  STA PALPTR
  LDA #>palm
  STA PALPTRH
  LDX #COLM
  JSR KSETPAL
  LDA #<palj
  STA PALPTR
  LDA #>palj
  STA PALPTRH
  LDX #COLJ
  JSR KSETPAL
  LDA #<pals
  STA PALPTR
  LDA #>pals
  STA PALPTRH
  LDX #COLSAT
  JSR KSETPAL
  RTS

pal:
  .byte 220, 180, 40, 255
palg:
  .byte 40, 220, 80, 255
palh:
  .byte 180, 180, 190, 255
palv:
  .byte 230, 210, 160, 255
pale:
  .byte 40, 80, 200, 255
palm:
  .byte 200, 70, 40, 255
palj:
  .byte 200, 120, 60, 255
pals:
  .byte 220, 200, 140, 255

; 0..90 degrees in 64 steps, amplitude 64.
sintab:
  .byte 0, 2, 3, 5, 6, 8, 9, 11, 12, 14, 16, 17, 19, 20, 22, 23
  .byte 24, 26, 27, 29, 30, 32, 33, 34, 36, 37, 38, 39, 41, 42, 43, 44
  .byte 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 56, 57, 58, 59
  .byte 59, 60, 60, 61, 61, 62, 62, 62, 63, 63, 63, 64, 64, 64, 64, 64
  .byte 64
