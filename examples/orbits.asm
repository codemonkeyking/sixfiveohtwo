; orbits.asm — the Sun, Earth through Neptune, and Voyager 2 on 320x200 8 bpp.
;
; GRAPH, SETPAL, then each frame BCOPY page 2 over page 1 and fill disks on
; hires page 1. Mercury and Venus are left out: they crowd the Sun.
; Distances use a square-root scale: a body r AU from the Sun is drawn
; 17·√r px from it (Earth 17, Mars 21, Jupiter 39, Saturn 52, Uranus 74,
; Neptune 93), so Neptune's whole orbit fits. The view is turned a quarter
; clockwise, so an offset (dx, dy) from the Sun is drawn at (-dy, dx): Voyager's
; escape, which runs up, runs right. The Sun sits at (100, 100), left of
; center, so that escape has the width of the screen.
; Planets move on circles at their real periods, starting at their
; 1977-08-20 heliocentric longitudes (Earth 327.7°, Mars 44.3°, Jupiter
; 80.7°, Saturn 141.0°, Uranus 221.5°, Neptune 255.5°). Each has a 24-bit
; phase (2^24 per orbit); the high 16 bits are its angle.
; Voyager 2 is a green pixel that flies by gravity: a 32-bit position and
; velocity, pulled by the Sun each frame (semi-implicit Euler). At closest
; approach inside the sphere of influence of Jupiter, Saturn, Uranus or
; Neptune, its velocity relative to the planet turns by a fixed angle (a
; patched-conic flyby). The launch velocity and the four turns are fitted
; by TestOrbitsFit (internal/computer) so the flybys fall near 1979-07-09,
; 1981-08-26, 1986-01-24 and 1989-08-25.
; Page 2 (BANKSEL 3) holds the Sun and Voyager's trail; each frame BCOPY
; lays it over page 1 and the planets are drawn on top, so the frame costs
; the same however long the trail grows.
; One Earth year is about 1 minute of host clock. BRK per frame; KEYLAT
; then TEXT.
; The title "Grand Tour Voyager 2" is drawn once on page 2 in green with
; HCHAR, so BCOPY carries it onto every frame.
; The mission date, as YYYY-MM, is drawn in the lower right corner of page 2
; whenever the month changes, over a black background, so BCOPY carries it
; to every frame. It starts at 1977-08 (1977-08-20) and follows the mission clock.
; The lower left corner holds a label: "Launch 1977-08" from the start, then
; the planet and the date at each flyby ("Jupiter 1979-07"). Each label is
; cleared one mission year after its event.
; The six planet colors have palette alpha 128: the display blends page 1
; over page 2 by alpha, so Voyager's trail shows through a planet.

.include "../include/kernal.asm"

ZERO    = 0
ONEVAL  = 1
ALLONE  = $FF
LONG    = 4     ; bytes in a 32-bit value
LAST4   = 3     ; index of its last byte
SHIFT3  = 3     ; >> 3 after >> 8 makes >> 11
MPMID   = 2     ; first product byte the rounding carry reaches
MPLEN   = 6     ; bytes in the 48-bit product
VINITL  = 15    ; last byte of vinit
PREVL   = 15    ; last byte of PREV
NPLAN   = 6     ; Earth, Mars, Jupiter, Saturn, Uranus, Neptune
NFLY    = 4     ; flyby planets: Jupiter .. Neptune
NPLAST  = 5     ; index of the last planet
NFLAST  = 3     ; index of the last flyby planet
SQBITS  = 16    ; root bits from isqrt
DIVBITS = 32    ; quotient bits from udivr2
PRAD    = 0     ; pdata offsets: orbit radius
PSPEED  = 4     ; orbital speed
TURNC   = 12    ; flyby turn cos
TURNS   = 14    ; flyby turn sin
BANKP1  = 2     ; BANKSEL: hires page 1 (shown)
BANKP2  = 3     ; BANKSEL: hires page 2 (the Sun and Voyager's trail)
QTURN   = $40   ; a quarter turn in SA's high byte
QMASK   = $3F   ; angle within a quarter, high byte
RNDH    = $40   ; smul15 rounding: + $4000 before >> 15
XLIMLO  = 64    ; POSX < 320 when POSXH is 1
YLIM    = 200   ; bitmap rows
CXLO    = 100
CYVAL   = 100
VSCALE  = 17    ; px per √AU, for Voyager and the planet offsets
RSUN    = 4
COLSUN  = 14
COLVY   = 5
COLTTL  = 12    ; palette slot of the title text
TTLEFT  = 8     ; title left edge, px
TTTOP   = 4     ; title top edge, px
CHARW   = 8     ; HCHAR cell width, px
DATEXLO = 0     ; date left edge 256 = 1:0, so 7 cells end 8 px from the right
DATEXHI = 1
DATEY   = 188   ; date top edge: 200 - 8 - 4 px
STARTP  = 162   ; 1977-08-20 as 1/256 of a year: (7 + 19/31) / 12
YEAR0LO = $B9   ; launch year 1977 = $07B9
YEAR0HI = $07
THOUSND = 1000
HUNDRED = 100
LBLLEN  = 15    ; label cells: 7 name + space + 7 date
NAMEW   = 8     ; bytes per name table entry (name, NUL)
LAUNCH  = 5     ; ENCNEW value for the launch label
SPACE   = $20
HCHPAINT = $80  ; HCHFLAG bit 7: paint clear pixels with HCHBACK
ZCHAR   = $30   ; '0'
DASH    = $2D   ; '-'
GATE    = 112   ; flyby check only within 112/256 AU of a planet's orbit
FROZR   = $64   ; stop Voyager's physics at 100 AU ($6400 / 256)
; Earth's phase step per frame, in 1/65536 orbit. It is also the mission
; clock step: 65536/STEPL = 575 frames per year. A frame is about 107000
; cycles at 1023000 Hz, so one year is about one minute. The other
; planets' steps are in the stepf/stepl/steph tables, from their periods.
STEPL   = $72
STEPH   = 0
RADIUS  = $3B
SX      = $41
SY      = $42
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
FRLO    = $66
FRHI    = $67
PIXY     = $68   ; planet pixel y, one byte per planet (6)
BK      = $6E   ; planet index across calls that clobber X
PHFR     = $30   ; planet phase fraction, one byte per planet (6)
PHLO     = $43   ; phase low (6)
PHHI     = $49   ; phase high (6)
PK      = $71   ; flyby planet: 0 Jupiter, 1 Saturn, 2 Uranus, 3 Neptune
PIDX    = $72   ; PK * 16, offset into pdata
FROZ    = $73   ; nonzero once Voyager passes 100 AU
MTFR    = $74   ; mission clock fraction (1/65536 yr)
MTLO    = $75   ; T = MTHI:MTLO, years x 256
MTHI    = $76
VOFFS   = $79   ; nonzero while Voyager is off the bitmap
PLNX     = $7C   ; planet x, 1/2^24 AU (4 bytes)
PLNY     = $80   ; planet y (4)
UX      = $84   ; Voyager velocity relative to the planet (4)
UY      = $88   ; (4)
PVELX     = $8C   ; planet velocity, 1/2^32 AU per frame (4)
PREV    = $90   ; last distance² to each flyby planet inside its sphere (4 x 4)
DPOS    = $61   ; position in the year, 1/256, launch offset added
DYEAR   = $62   ; two-digit year
DACC    = $63   ; DPOS * 4, then * 12 (2 bytes)
DACCH   = $64
DSHF    = $65   ; DPOS * 8 (2 bytes)
DSHFH   = $6F
YTENS   = $70   ; date digits
YONES   = $77
MTENS   = $78
MONES   = $7A
LASTMON = $7B   ; month digit last drawn; $FF forces the first draw
DONE    = $A0   ; flyby done, one byte per flyby planet (4)
PIXL     = $A4   ; planet pixel x low (6)
PIXH     = $AA   ; planet pixel x high (6)
VOYX     = $B0   ; Voyager x, 1/2^24 AU (4 bytes)
VOYY     = $B4   ; Voyager y (4)
VOYVX     = $B8   ; Voyager velocity x, 1/2^32 AU per frame (4)
VOYVY     = $BC   ; (4)
GX      = $C0   ; Voyager x in 1/256 AU (signed 16)
GY      = $C2
R2      = $C4   ; GX² + GY² (4)
RR      = $C8   ; distance from the Sun, 1/256 AU (2)
GG      = $CA   ; Sun pull for this distance (2)
PVELY     = $CC   ; planet velocity y (4)
MA      = $D8   ; smul15 factor and result (4)
MS      = $DC   ; smul15 sine factor (2)
MP      = $DE   ; 48-bit product (6)
SIGN     = $E4
QN      = $E5   ; isqrt / divide numerator, quotient (4)
QR      = $E9   ; remainder (4)
QT      = $ED   ; trial (3)
QQ      = $F0   ; square root (2)
SA      = $F2   ; sine angle, 65536 per turn (2)
SV      = $F4   ; sine result, ±32767 (2)
T16     = $F6   ; scratch (2)
RNDB    = $F8   ; smul15 rounding: 0 truncates, $40 rounds to nearest


* = $0800
  JSR KGRAPH
  JSR loadpal
  LDA #CXLO
  STA SX
  LDA #CYVAL
  STA SY
  LDX #NPLAST
phinit:
  LDA phf0,X
  STA PHFR,X
  LDA phl0,X
  STA PHLO,X
  LDA phh0,X
  STA PHHI,X
  DEX
  BPL phinit
  LDA #ZERO
  STA FRLO
  STA FRHI
  STA MTFR
  STA MTLO
  STA MTHI
  STA FROZ
  STA RNDB
  LDA #ALLONE
  STA LASTMON
  LDA #LAUNCH
  STA encnew
  LDA #ZERO
  STA clrhi
  LDX #NFLAST
dinit:
  STA DONE,X
  DEX
  BPL dinit
; Voyager starts at Earth with the fitted launch velocity.
  LDX #VINITL
vinitl:
  LDA vinit,X
  STA VOYX,X
  DEX
  BPL vinitl
  LDX #PREVL
  LDA #ALLONE
previ:
  STA PREV,X
  DEX
  BPL previ
  JSR geom
  JSR bodies
  JSR vdisp
; Page 2 keeps what never moves: the Sun and Voyager's trail. Clear it and
; draw the Sun once.
  LDA #BANKP2
  STA BANKSEL
  JSR KBCLS
  JSR drawsun
  JSR title
; Each frame: Voyager's new pixel joins the trail on page 2, BCOPY lays
; page 2 over page 1, and the planets are drawn on page 1 on top.
frame:
  LDA #BANKP2
  STA BANKSEL
  JSR plotvoy
  JSR date
  JSR label
  JSR KBCOPY
  LDA #BANKP1
  STA BANKSEL
  JSR draw
  BRK
  LDA KEYLAT
  BNE done
  JSR step
  JMP frame
done:
  LDA #BANKP1
  STA BANKSEL
  JSR KTEXT
  RTS

; Advance phases and the mission clock, fly Voyager, then map to pixels.
step:
  LDX #NPLAST
stph:
  CLC
  LDA PHFR,X
  ADC stepf,X
  STA PHFR,X
  LDA PHLO,X
  ADC stepl,X
  STA PHLO,X
  LDA PHHI,X
  ADC steph,X
  STA PHHI,X
  DEX
  BPL stph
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
  JSR vstep
  JSR bodies
  JSR vdisp
  RTS

; Each planet's pixel from its phase's high 16 bits and its drawn radius.
bodies:
  LDX #ZERO
bd1:
  STX BK
  LDA PHLO,X
  STA SA
  LDA PHHI,X
  STA SA+1
  LDA poff,X
  JSR ppix
  LDX BK
  LDA POSX
  STA PIXL,X
  LDA POSXH
  STA PIXH,X
  LDA POSY
  STA PIXY,X
  INX
  CPX #NPLAN
  BNE bd1
  RTS

; POSX/POSXH, POSY = Sun + A px at angle SA, rounded to the nearest pixel.
ppix:
  STA RADIUS
  LDA #RNDH
  STA RNDB
  JSR cos16
  JSR marad
  JSR smul15
  CLC
  LDA #CYVAL
  ADC MA
  STA POSY
  JSR sin16
  JSR marad
  JSR smul15
  SEC
  LDA #CXLO
  SBC MA
  STA POSX
  LDA #ZERO
  SBC MA+1
  STA POSXH
  LDA #ZERO
  STA RNDB
  RTS

; MA = RADIUS, MS = SV.
marad:
  LDA RADIUS
  STA MA
  LDA #ZERO
  STA MA+1
  STA MA+2
  STA MA+3
  LDA SV
  STA MS
  LDA SV+1
  STA MS+1
  RTS

; The Sun, drawn once on page 2.
drawsun:
  LDA SX
  STA BITX
  LDA #ZERO
  STA BITXH
  LDA #RSUN
  STA BLOBR
  LDY SY
  LDA #COLSUN
  JMP disk

; Earth through Neptune on page 1.
draw:
  LDX #ZERO
dr1:
  STX BK
  LDA PIXL,X
  STA BITX
  LDA PIXH,X
  STA BITXH
  LDA prad,X
  STA BLOBR
  LDY PIXY,X
  LDA pcol,X
  JSR disk
  LDX BK
  INX
  CPX #NPLAN
  BNE dr1
  RTS

; Voyager 2's pixel joins its trail on page 2 while it is on the bitmap.
plotvoy:
  LDA VOFFS
  BNE voyrts
  LDA POSX
  STA BITX
  LDA POSXH
  STA BITXH
  LDY POSY
  LDA #COLVY
  JSR KHPLOT
voyrts:
  RTS

; ---- Voyager physics ----------------------------------------------------
; One frame: v += Sun's pull, x += v, flyby checks, then the new distance.
vstep:
  LDA FROZ
  BEQ vs0
  RTS
vs0:
; GG = min(kgrav / R2, $FFFF): the pull for this distance.
  LDX #LAST4
vskg:
  LDA kgrav,X
  STA QN,X
  DEX
  BPL vskg
  JSR udivr2
  LDA QN+2
  ORA QN+3
  BEQ vs1
  LDA #ALLONE
  STA QN
  STA QN+1
vs1:
  LDA QN
  STA GG
  LDA QN+1
  STA GG+1
  LDA GX
  STA T16
  LDA GX+1
  STA T16+1
  JSR accel
  CLC
  LDX #ZERO
  LDY #LONG
vsax:
  LDA VOYVX,X
  ADC MA,X
  STA VOYVX,X
  INX
  DEY
  BNE vsax
  LDA GY
  STA T16
  LDA GY+1
  STA T16+1
  JSR accel
  CLC
  LDX #ZERO
  LDY #LONG
vsay:
  LDA VOYVY,X
  ADC MA,X
  STA VOYVY,X
  INX
  DEY
  BNE vsay
; x += vx >> 8, y += vy >> 8 (arithmetic shift).
  LDX #ZERO
  LDA VOYVX+3
  BPL vsx1
  DEX
vsx1:
  STX T16
  CLC
  LDA VOYX
  ADC VOYVX+1
  STA VOYX
  LDA VOYX+1
  ADC VOYVX+2
  STA VOYX+1
  LDA VOYX+2
  ADC VOYVX+3
  STA VOYX+2
  LDA VOYX+3
  ADC T16
  STA VOYX+3
  LDX #ZERO
  LDA VOYVY+3
  BPL vsy1
  DEX
vsy1:
  STX T16
  CLC
  LDA VOYY
  ADC VOYVY+1
  STA VOYY
  LDA VOYY+1
  ADC VOYVY+2
  STA VOYY+1
  LDA VOYY+2
  ADC VOYVY+3
  STA VOYY+2
  LDA VOYY+3
  ADC T16
  STA VOYY+3
  LDA #ZERO
  STA PK
vsf:
  JSR flyby
  INC PK
  LDA PK
  CMP #NFLY
  BNE vsf
  JMP geom

; MA = -sign(T16) · ((GG · ((|T16| << 15) / RR)) >> 11): one axis of the
; Sun's pull, 1/2^32 AU per frame².
accel:
  LDA T16+1
  STA SIGN
  JSR abst
  LDA #ZERO
  STA PROD0
  STA PROD1
  LDA T16
  STA PROD2
  LDA T16+1
  STA PROD3
  LSR PROD3
  ROR PROD2
  ROR PROD1
  LDA RR
  STA MULALO
  LDA RR+1
  STA MULAHI
  JSR KUDIV
  LDA PROD0
  STA MULBLO
  LDA PROD1
  STA MULBHI
  LDA GG
  STA MULALO
  LDA GG+1
  STA MULAHI
  JSR KUMUL
; >> 11: bytes 1-3, then three more shifts.
  LDA PROD1
  STA MA
  LDA PROD2
  STA MA+1
  LDA PROD3
  STA MA+2
  LDA #ZERO
  STA MA+3
  LDX #SHIFT3
acsh:
  LSR MA+2
  ROR MA+1
  ROR MA
  DEX
  BNE acsh
  LDA SIGN
  BMI acrts
  JMP nega
acrts:
  RTS

; GX, GY = position in 1/256 AU; R2 = GX² + GY²; RR = √R2.
geom:
  LDA VOYX+2
  STA GX
  LDA VOYX+3
  STA GX+1
  LDA VOYY+2
  STA GY
  LDA VOYY+3
  STA GY+1
  LDA GX
  STA T16
  LDA GX+1
  STA T16+1
  JSR sq16
  LDX #LAST4
gm1:
  LDA PROD0,X
  STA R2,X
  DEX
  BPL gm1
  LDA GY
  STA T16
  LDA GY+1
  STA T16+1
  JSR sq16
  CLC
  LDX #ZERO
  LDY #LONG
gm2:
  LDA R2,X
  ADC PROD0,X
  STA R2,X
  STA QN,X
  INX
  DEY
  BNE gm2
  JSR isqrt
  LDA QQ
  STA RR
  LDA QQ+1
  STA RR+1
  CMP #FROZR
  BCC gm3
  LDA #ONEVAL
  STA FROZ
gm3:
  RTS

; PROD0-3 = T16² (T16 signed).
sq16:
  JSR abst
  LDA T16
  STA MULALO
  STA MULBLO
  LDA T16+1
  STA MULAHI
  STA MULBHI
  JMP KUMUL

; T16 = |T16|.
abst:
  LDA T16+1
  BPL abrts
  SEC
  LDA #ZERO
  SBC T16
  STA T16
  LDA #ZERO
  SBC T16+1
  STA T16+1
abrts:
  RTS

; POSX/POSXH, POSY = Sun + (GX, GY) · 17 / √(256·RR): the square-root
; scale. VOFFS = 1 when the pixel is off the bitmap.
vdisp:
  LDA #ONEVAL
  STA VOFFS
  LDA #ZERO
  STA QN
  STA QN+3
  LDA RR
  STA QN+1
  LDA RR+1
  STA QN+2
  JSR isqrt
  LDA QQ
  ORA QQ+1
  BNE vd1
  RTS
vd1:
  LDA GY
  STA T16
  LDA GY+1
  STA T16+1
  JSR vscl
  SEC
  LDA #CXLO
  SBC MA
  STA POSX
  LDA #ZERO
  SBC MA+1
  STA POSXH
  LDA GX
  STA T16
  LDA GX+1
  STA T16+1
  JSR vscl
  CLC
  LDA #CYVAL
  ADC MA
  STA POSY
  LDA #ZERO
  ADC MA+1
  BNE vdrts
; X 0-319: POSXH 0, or 1 with POSX < 64.
  LDA POSXH
  BEQ vdy
  CMP #ONEVAL
  BNE vdrts
  LDA POSX
  CMP #XLIMLO
  BCS vdrts
vdy:
  LDA POSY
  CMP #YLIM
  BCS vdrts
  LDA #ZERO
  STA VOFFS
vdrts:
  RTS

; MA (16-bit signed) = sign(T16) · round(|T16| · VSCALE / QQ).
vscl:
  LDA T16+1
  STA SIGN
  JSR abst
  LDA T16
  STA MULALO
  LDA T16+1
  STA MULAHI
  LDA #VSCALE
  STA MULBLO
  LDA #ZERO
  STA MULBHI
  JSR KUMUL
; Round to nearest: add QQ/2 to the product before dividing.
  LDA QQ+1
  LSR A
  STA T16+1
  LDA QQ
  ROR A
  STA T16
  CLC
  LDA PROD0
  ADC T16
  STA PROD0
  LDA PROD1
  ADC T16+1
  STA PROD1
  LDA PROD2
  ADC #ZERO
  STA PROD2
  LDA PROD3
  ADC #ZERO
  STA PROD3
  LDA QQ
  STA MULALO
  LDA QQ+1
  STA MULAHI
  JSR KUDIV
  LDA PROD0
  STA MA
  LDA PROD1
  STA MA+1
  LDA #ZERO
  STA MA+2
  STA MA+3
  LDA SIGN
  BPL vsrts
  JMP nega
vsrts:
  RTS

; ---- Flybys ---------------------------------------------------------------
; PK = 0 Jupiter .. 3 Neptune. Inside the planet's sphere of influence, at
; closest approach, turn Voyager's planet-relative velocity once.
flyby:
  LDX PK
  LDA DONE,X
  BEQ fb0
  RTS
fb0:
  TXA
  ASL A
  TAX
  SEC
  LDA RR
  SBC gradt,X
  STA T16
  LDA RR+1
  SBC gradt+1,X
  STA T16+1
  JSR abst
  LDA T16+1
  BNE fbo1
  LDA T16
  CMP #GATE
  BCC fbin
fbo1:
  JMP fbout
fbin:
  LDA PK
  ASL A
  ASL A
  ASL A
  ASL A
  STA PIDX
  JSR pang
  JSR ppos
; QN = ((VOYX - PLNX) >> 16)² + ((VOYY - PLNY) >> 16)²
  SEC
  LDA VOYX
  SBC PLNX
  LDA VOYX+1
  SBC PLNX+1
  LDA VOYX+2
  SBC PLNX+2
  STA T16
  LDA VOYX+3
  SBC PLNX+3
  STA T16+1
  JSR sq16
  LDX #LAST4
fbd1:
  LDA PROD0,X
  STA QN,X
  DEX
  BPL fbd1
  SEC
  LDA VOYY
  SBC PLNY
  LDA VOYY+1
  SBC PLNY+1
  LDA VOYY+2
  SBC PLNY+2
  STA T16
  LDA VOYY+3
  SBC PLNY+3
  STA T16+1
  JSR sq16
  CLC
  LDX #ZERO
  LDY #LONG
fbd2:
  LDA QN,X
  ADC PROD0,X
  STA QN,X
  INX
  DEY
  BNE fbd2
; Outside the sphere of influence?
  LDX PIDX
  LDA QN
  CMP pdata+8,X
  LDA QN+1
  SBC pdata+9,X
  LDA QN+2
  SBC pdata+10,X
  LDA QN+3
  SBC pdata+11,X
  BCS fbout
; Moving away again: closest approach was last frame.
  LDA PK
  ASL A
  ASL A
  TAX
  LDA PREV,X
  CMP QN
  LDA PREV+1,X
  SBC QN+1
  LDA PREV+2,X
  SBC QN+2
  LDA PREV+3,X
  SBC QN+3
  BCC fbturn
  LDA QN
  STA PREV,X
  LDA QN+1
  STA PREV+1,X
  LDA QN+2
  STA PREV+2,X
  LDA QN+3
  STA PREV+3,X
  RTS
fbout:
  LDA PK
  ASL A
  ASL A
  TAX
  LDA #ALLONE
  STA PREV,X
  STA PREV+1,X
  STA PREV+2,X
  STA PREV+3,X
  RTS
fbturn:
  LDX PK
  LDA #ONEVAL
  STA DONE,X
  LDA PK
  CLC
  ADC #ONEVAL
  STA encnew
  JSR pvel
; U = V - planet velocity
  SEC
  LDX #ZERO
  LDY #LONG
fbu1:
  LDA VOYVX,X
  SBC PVELX,X
  STA UX,X
  INX
  DEY
  BNE fbu1
  SEC
  LDX #ZERO
  LDY #LONG
fbu2:
  LDA VOYVY,X
  SBC PVELY,X
  STA UY,X
  INX
  DEY
  BNE fbu2
; QN = UX·cos - UY·sin
  JSR maux
  LDY #TURNC
  JSR msturn
  JSR smul15
  LDX #LAST4
fbr1:
  LDA MA,X
  STA QN,X
  DEX
  BPL fbr1
  JSR mauy
  LDY #TURNS
  JSR msturn
  JSR smul15
  SEC
  LDX #ZERO
  LDY #LONG
fbr2:
  LDA QN,X
  SBC MA,X
  STA QN,X
  INX
  DEY
  BNE fbr2
; VOYVY = UX·sin + UY·cos + PVELY
  JSR maux
  LDY #TURNS
  JSR msturn
  JSR smul15
  LDX #LAST4
fbr3:
  LDA MA,X
  STA VOYVY,X
  DEX
  BPL fbr3
  JSR mauy
  LDY #TURNC
  JSR msturn
  JSR smul15
  CLC
  LDX #ZERO
  LDY #LONG
fbr4:
  LDA VOYVY,X
  ADC MA,X
  STA VOYVY,X
  INX
  DEY
  BNE fbr4
  CLC
  LDX #ZERO
  LDY #LONG
fbr5:
  LDA VOYVY,X
  ADC PVELY,X
  STA VOYVY,X
  INX
  DEY
  BNE fbr5
; VOYVX = QN + PVELX
  CLC
  LDX #ZERO
  LDY #LONG
fbr6:
  LDA QN,X
  ADC PVELX,X
  STA VOYVX,X
  INX
  DEY
  BNE fbr6
  RTS

maux:
  LDX #LAST4
mux1:
  LDA UX,X
  STA MA,X
  DEX
  BPL mux1
  RTS

mauy:
  LDX #LAST4
muy1:
  LDA UY,X
  STA MA,X
  DEX
  BPL muy1
  RTS

; MS = the planet's turn cos (Y = 12) or sin (Y = 14).
msturn:
  TYA
  CLC
  ADC PIDX
  TAX
  LDA pdata,X
  STA MS
  LDA pdata+1,X
  STA MS+1
  RTS

; SA = the flyby planet's angle.
pang:
; Jupiter is planet 2, so its phase is PHLO+2.
  LDX PK
  LDA PHLO+2,X
  STA SA
  LDA PHHI+2,X
  STA SA+1
  RTS

; PLNX, PLNY = orbit radius · (cos, sin) of SA.
ppos:
  JSR cos16
  LDY #PRAD
  JSR mapd
  JSR smul15
  LDX #LAST4
pp1:
  LDA MA,X
  STA PLNX,X
  DEX
  BPL pp1
  JSR sin16
  LDY #PRAD
  JSR mapd
  JSR smul15
  LDX #LAST4
pp2:
  LDA MA,X
  STA PLNY,X
  DEX
  BPL pp2
  RTS

; PVELX, PVELY = orbital speed · (-sin, cos) of SA.
pvel:
  JSR sin16
  LDY #PSPEED
  JSR mapd
  JSR smul15
  JSR nega
  LDX #LAST4
pv1:
  LDA MA,X
  STA PVELX,X
  DEX
  BPL pv1
  JSR cos16
  LDY #PSPEED
  JSR mapd
  JSR smul15
  LDX #LAST4
pv2:
  LDA MA,X
  STA PVELY,X
  DEX
  BPL pv2
  RTS

; MA = pdata[PIDX + Y .. +3], MS = SV.
mapd:
  TYA
  CLC
  ADC PIDX
  TAX
  LDA pdata,X
  STA MA
  LDA pdata+1,X
  STA MA+1
  LDA pdata+2,X
  STA MA+2
  LDA pdata+3,X
  STA MA+3
  LDA SV
  STA MS
  LDA SV+1
  STA MS+1
  RTS

; ---- Fixed-point helpers -------------------------------------------------
; MA = sign(MA·MS) · ((|MA| · |MS| + RNDB·256) >> 15); MA signed 32, MS
; signed 16.
smul15:
  LDA MA+3
  EOR MS+1
  STA SIGN
  LDA MA+3
  BPL sm1
  JSR nega
sm1:
  LDA MS+1
  BPL sm2
  SEC
  LDA #ZERO
  SBC MS
  STA MS
  LDA #ZERO
  SBC MS+1
  STA MS+1
sm2:
  LDA MS
  STA MULALO
  LDA MS+1
  STA MULAHI
  LDA MA
  STA MULBLO
  LDA MA+1
  STA MULBHI
  JSR KUMUL
  LDX #LAST4
sm3:
  LDA PROD0,X
  STA MP,X
  DEX
  BPL sm3
  LDA #ZERO
  STA MP+4
  STA MP+5
  LDA MA+2
  ORA MA+3
  BEQ sm4
  LDA MS
  STA MULALO
  LDA MS+1
  STA MULAHI
  LDA MA+2
  STA MULBLO
  LDA MA+3
  STA MULBHI
  JSR KUMUL
  CLC
  LDA MP+2
  ADC PROD0
  STA MP+2
  LDA MP+3
  ADC PROD1
  STA MP+3
  LDA PROD2
  ADC #ZERO
  STA MP+4
  LDA PROD3
  ADC #ZERO
  STA MP+5
sm4:
  CLC
  LDA MP+1
  ADC RNDB
  STA MP+1
  LDX #MPMID
smr:
  LDA MP,X
  ADC #ZERO
  STA MP,X
  INX
  CPX #MPLEN
  BNE smr
  ASL MP+1
  ROL MP+2
  ROL MP+3
  ROL MP+4
  ROL MP+5
  LDX #LAST4
sm5:
  LDA MP+2,X
  STA MA,X
  DEX
  BPL sm5
  LDA SIGN
  BPL sm6
  JMP nega
sm6:
  RTS

; MA = -MA (32-bit).
nega:
  SEC
  LDX #ZERO
  LDY #LONG
ng1:
  LDA #ZERO
  SBC MA,X
  STA MA,X
  INX
  DEY
  BNE ng1
  RTS

; SV = cos(SA) = sin(SA + $4000); SA is left unchanged.
cos16:
  CLC
  LDA SA+1
  ADC #QTURN
  STA SA+1
  JSR sin16
  SEC
  LDA SA+1
  SBC #QTURN
  STA SA+1
  RTS

; SV = 32767·sin(SA·2π/65536): quarter table with linear interpolation.
sin16:
  LDA SA
  STA T16
  LDA SA+1
  AND #QMASK
  STA T16+1
  LDA SA+1
  AND #QTURN
  BEQ sn1
  SEC
  LDA #ZERO
  SBC T16
  STA T16
  LDA #QTURN
  SBC T16+1
  STA T16+1
sn1:
  LDA T16+1
  ASL A
  TAX
  SEC
  LDA sin16t+2,X
  SBC sin16t,X
  STA MULALO
  LDA sin16t+3,X
  SBC sin16t+1,X
  STA MULAHI
  LDA T16
  STA MULBLO
  LDA #ZERO
  STA MULBHI
  JSR KUMUL
  CLC
  LDA sin16t,X
  ADC PROD1
  STA SV
  LDA sin16t+1,X
  ADC PROD2
  STA SV+1
  LDA SA+1
  BPL sn2
  SEC
  LDA #ZERO
  SBC SV
  STA SV
  LDA #ZERO
  SBC SV+1
  STA SV+1
sn2:
  RTS

; QQ = floor(√QN), 32-bit in, 16-bit out. QN is consumed.
isqrt:
  LDA #ZERO
  STA QQ
  STA QQ+1
  STA QR
  STA QR+1
  STA QR+2
  LDX #SQBITS
isq1:
  ASL QN
  ROL QN+1
  ROL QN+2
  ROL QN+3
  ROL QR
  ROL QR+1
  ROL QR+2
  ASL QN
  ROL QN+1
  ROL QN+2
  ROL QN+3
  ROL QR
  ROL QR+1
  ROL QR+2
  ASL QQ
  ROL QQ+1
  LDA QQ
  ASL A
  ORA #ONEVAL
  STA QT
  LDA QQ+1
  ROL A
  STA QT+1
  LDA #ZERO
  ROL A
  STA QT+2
  LDA QR
  CMP QT
  LDA QR+1
  SBC QT+1
  LDA QR+2
  SBC QT+2
  BCC isq2
  LDA QR
  SEC
  SBC QT
  STA QR
  LDA QR+1
  SBC QT+1
  STA QR+1
  LDA QR+2
  SBC QT+2
  STA QR+2
  INC QQ
isq2:
  DEX
  BNE isq1
  RTS

; QN = floor(QN / R2), 32-bit by 32-bit.
udivr2:
  LDA #ZERO
  STA QR
  STA QR+1
  STA QR+2
  STA QR+3
  LDX #DIVBITS
ud1:
  ASL QN
  ROL QN+1
  ROL QN+2
  ROL QN+3
  ROL QR
  ROL QR+1
  ROL QR+2
  ROL QR+3
  SEC
  LDA QR
  SBC R2
  STA QT
  LDA QR+1
  SBC R2+1
  STA QT+1
  LDA QR+2
  SBC R2+2
  STA QT+2
  LDA QR+3
  SBC R2+3
  BCC ud2
  STA QR+3
  LDA QT+2
  STA QR+2
  LDA QT+1
  STA QR+1
  LDA QT
  STA QR
  INC QN
ud2:
  DEX
  BNE ud1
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

; The title text on page 2 (BANKSEL is BANKP2), green, left to right.
; BK is the character index; HCHAR keeps BITX, so it steps by one cell.
title:
  LDA #COLTTL
  STA HCHINK
  LDA #ZERO
  STA HCHFLAG
  STA BITXH
  STA BK
  LDA #TTLEFT
  STA BITX
nextch:
  LDX BK
  LDA ttext,X
  BEQ titled
  LDY #TTTOP
  JSR KHCHAR
  CLC
  LDA BITX
  ADC #CHARW
  STA BITX
  INC BK
  JMP nextch
titled:
  RTS

; The date on page 2 (BANKSEL is BANKP2): YYYY-MM from the mission clock.
; MTLO is the year fraction in 1/256, MTHI the whole years since launch.
; The month is (position * 12) >> 8; the carry out of the position adds a year.
; Months follow each other, so the month's last digit changes whenever the
; month does; the date is redrawn only then.
date:
  CLC
  LDA MTLO
  ADC #STARTP
  STA DPOS
  LDA MTHI
  ADC #YEAR0LO
  STA DYEAR
  LDA #YEAR0HI
  ADC #ZERO
  STA yhigh
  LDX #ZERO
ythou:
  SEC
  LDA DYEAR
  SBC #<THOUSND
  TAY
  LDA yhigh
  SBC #>THOUSND
  BCC ythoud
  STA yhigh
  STY DYEAR
  INX
  JMP ythou
ythoud:
  STX ythousd
  LDX #ZERO
yhund:
  SEC
  LDA DYEAR
  SBC #HUNDRED
  TAY
  LDA yhigh
  SBC #ZERO
  BCC yhundd
  STA yhigh
  STY DYEAR
  INX
  JMP yhund
yhundd:
  STX yhundr
  LDX #ZERO
ytens:
  LDA DYEAR
  CMP #10
  BCC ytdone
  SBC #10
  STA DYEAR
  INX
  JMP ytens
ytdone:
  STX YTENS
  STA YONES
  LDA DPOS
  STA DACC
  LDA #ZERO
  STA DACCH
  ASL DACC
  ROL DACCH
  ASL DACC
  ROL DACCH
  LDA DACC
  STA DSHF
  LDA DACCH
  STA DSHFH
  ASL DSHF
  ROL DSHFH
  CLC
  LDA DACC
  ADC DSHF
  LDA DACCH
  ADC DSHFH
  CLC
  ADC #ONEVAL
  LDX #ZERO
  CMP #10
  BCC mtdone
  SBC #10
  INX
mtdone:
  STX MTENS
  STA MONES
  CMP LASTMON
  BNE newdate
  RTS
newdate:
  STA LASTMON
  LDA #COLTTL
  STA HCHINK
  LDA #ZERO
  STA HCHBACK
  LDA #HCHPAINT
  STA HCHFLAG
  LDA #DATEXLO
  STA BITX
  LDA #DATEXHI
  STA BITXH
  LDA ythousd
  JSR putdig
  LDA yhundr
  JSR putdig
  LDA YTENS
  JSR putdig
  LDA YONES
  JSR putdig
  LDA #DASH
  JSR putch
  LDA MTENS
  JSR putdig
  LDA MONES
  JSR putdig
  RTS

; The label in the lower left of page 2: Launch from the start, then the
; planet at each flyby, each with the date shown then (`Jupiter 1979-07`).
; ENCNEW is 0 for none, 1-4 for Jupiter to Neptune, 5 for Launch. A label is
; cleared one mission year later: CLRHI:CLRLO is that time, CLRHI 0 for none.
; The date digits were set by `date` this frame.
label:
  LDA encnew
  BNE lblmake
  LDA clrhi
  BEQ lblrts
  LDA MTLO
  CMP clrlo
  LDA MTHI
  SBC clrhi
  BCC lblrts
  LDX #ZERO
lblblank:
  LDA #SPACE
  STA lblbuf,X
  INX
  CPX #LBLLEN
  BNE lblblank
  LDA #ZERO
  STA lblbuf,X
  STA clrhi
  JMP lbldraw
lblrts:
  RTS
lblmake:
  SEC
  SBC #ONEVAL
  ASL A
  ASL A
  ASL A
  TAX
  LDY #ZERO
lblname:
  LDA names,X
  BEQ lblnamed
  STA lblbuf,Y
  INX
  INY
  JMP lblname
lblnamed:
  LDA #SPACE
  STA lblbuf,Y
  INY
  LDA ythousd
  JSR lbldig
  LDA yhundr
  JSR lbldig
  LDA YTENS
  JSR lbldig
  LDA YONES
  JSR lbldig
  LDA #DASH
  STA lblbuf,Y
  INY
  LDA MTENS
  JSR lbldig
  LDA MONES
  JSR lbldig
lblpad:
  CPY #LBLLEN
  BCS lblpadd
  LDA #SPACE
  STA lblbuf,Y
  INY
  JMP lblpad
lblpadd:
  LDA #ZERO
  STA lblbuf,Y
  STA encnew
  LDA MTLO
  STA clrlo
  CLC
  LDA MTHI
  ADC #ONEVAL
  STA clrhi
lbldraw:
  LDA #COLTTL
  STA HCHINK
  LDA #ZERO
  STA HCHBACK
  STA BITXH
  STA BK
  LDA #HCHPAINT
  STA HCHFLAG
  LDA #TTLEFT
  STA BITX
lblchar:
  LDX BK
  LDA lblbuf,X
  BEQ lbldone
  JSR putch
  INC BK
  JMP lblchar
lbldone:
  RTS

; Store digit A (0-9) as text at lblbuf,Y and step Y.
lbldig:
  CLC
  ADC #ZCHAR
  STA lblbuf,Y
  INY
  RTS

; Draw digit A (0-9), then step right one cell.
putdig:
  CLC
  ADC #ZCHAR
; Draw character A at BITX, DATEY, then step right one cell.
putch:
  LDY #DATEY
  JSR KHCHAR
  CLC
  LDA BITX
  ADC #CHARW
  STA BITX
  RTS

loadpal:
  LDA #<palt
  STA PALPTR
  LDA #>palt
  STA PALPTRH
  LDX #COLTTL
  JSR KSETPAL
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
  LDA #<palp
  STA PALPTR
  LDA #>palp
  STA PALPTRH
  LDX #ZERO
lp1:
  STX BK
  LDA pcol,X
  TAX
  JSR KSETPAL
  CLC
  LDA PALPTR
  ADC #LONG
  STA PALPTR
  LDX BK
  INX
  CPX #NPLAN
  BNE lp1
  RTS

; Palette entries, RGBA. The Sun (pal) and Voyager (palg) are opaque; the
; planets use alpha 128 so the display blends page 1 half over page 2,
; where the trail and Sun still show through them (ADR 0070).
pal:
  .byte 220, 180, 40, 255
palg:
  .byte 40, 220, 80, 255
; The title is a brighter green than Voyager's pixel.
palt:
  .byte 80, 255, 100, 255
yhigh:
  .byte 0           ; high byte of the year while its digits are split off
ythousd:
  .byte 0           ; year thousands digit
yhundr:
  .byte 0           ; year hundreds digit
encnew:
  .byte 0           ; label event, see `label`
clrlo:
  .byte 0           ; mission time at which the label clears
clrhi:
  .byte 0           ; 0 when no label is up
names:
  .text "Jupiter"
  .byte 0
  .text "Saturn"
  .byte 0, 0
  .text "Uranus"
  .byte 0, 0
  .text "Neptune"
  .byte 0
  .text "Launch"
  .byte 0, 0
lblbuf:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
ttext:
  .text "Grand Tour Voyager 2"
  .byte 0
; Earth, Mars, Jupiter, Saturn, Uranus, Neptune
palp:
  .byte 40, 80, 200, 128
  .byte 200, 70, 40, 128
  .byte 200, 120, 60, 128
  .byte 220, 200, 140, 128
  .byte 120, 220, 230, 128
  .byte 60, 90, 230, 128
; Palette slot and drawn disk radius, per planet.
pcol:
  .byte 3, 2, 8, 11, 9, 10
prad:
  .byte 1, 1, 3, 2, 2, 2
; Drawn orbit radius in px: 17·√a, rounded.
poff:
  .byte 17, 21, 39, 52, 74, 93
; Start phase (1977-08-20): fraction, low, high bytes of a 24-bit orbit.
phf0:
  .byte 0, 0, 0, 0, 0, 0
phl0:
  .byte $01, $83, $5B, $4D, $7F, $B4
phh0:
  .byte $E9, $1F, $39, $64, $9D, $B5

; ---- Generated by TestOrbitsFit (ORBITS_FIT=1) ----------------------------
; Sun's pull: GM·dt²·2^44, so kgrav / R2 is in 1/2^28 AU/frame²
kgrav:
  .byte $3E, $58, $42, $7D
; Voyager x, y (1/2^24 AU) at Earth on 1977-08-20; vx, vy (1/2^32 AU per
; frame) fitted
vinit:
  .byte $00, $48, $D8, $00, $00, $12, $77, $FF
  .byte $A8, $6A, $BD, $01, $CA, $14, $3A, $03
; Jupiter, Saturn, Uranus, Neptune orbit radius, 1/256 AU
gradt:
  .byte $34, $05, $89, $09, $31, $13, $12, $1E
; per flyby planet: orbit radius (1/2^24 AU), speed (1/2^32 AU/frame), sphere of
; influence² (1/65536 AU²), flyby turn cos, sin (1/32768)
pdata:
  .byte $98, $DD, $33, $05, $B2, $1E, $3A, $01
  .byte $95, $1A, $00, $00, $FA, $09, $9B, $7F
  .byte $63, $7F, $89, $09, $0E, $F8, $E7, $00
  .byte $0B, $22, $00, $00, $62, $0B, $7D, $7F
  .byte $09, $F9, $30, $13, $20, $72, $A3, $00
  .byte $A8, $1E, $00, $00, $1B, $72, $FE, $39
  .byte $FC, $A9, $11, $1E, $73, $A0, $82, $00
  .byte $E8, $55, $00, $00, $1E, $59, $20, $A4
; Phase step per frame (2^24 per orbit), byte f: Earth, Mars, Jupiter ..
stepf:
  .byte $00, $9D, $9C, $DF, $5B, $B1
; Phase step per frame (2^24 per orbit), byte l: Earth, Mars, Jupiter ..
stepl:
  .byte $72, $3C, $09, $03, $01, $00
; Phase step per frame (2^24 per orbit), byte h: Earth, Mars, Jupiter ..
steph:
  .byte $00, $00, $00, $00, $00, $00
; Quarter-wave sine, 32767·sin(i·π/128), i = 0-64, last entry repeated.
sin16t:
  .byte $00, $00, $24, $03, $48, $06, $6A, $09, $8C, $0C, $AB, $0F
  .byte $C8, $12, $E2, $15, $F9, $18, $0B, $1C, $1A, $1F, $23, $22
  .byte $28, $25, $26, $28, $1F, $2B, $11, $2E, $FB, $30, $DF, $33
  .byte $BA, $36, $8C, $39, $56, $3C, $17, $3F, $CE, $41, $7A, $44
  .byte $1C, $47, $B4, $49, $3F, $4C, $BF, $4E, $33, $51, $9B, $53
  .byte $F5, $55, $42, $58, $82, $5A, $B3, $5C, $D7, $5E, $EB, $60
  .byte $F1, $62, $E8, $64, $CF, $66, $A6, $68, $6D, $6A, $23, $6C
  .byte $C9, $6D, $5E, $6F, $E2, $70, $54, $72, $B5, $73, $04, $75
  .byte $41, $76, $6B, $77, $84, $78, $89, $79, $7C, $7A, $5C, $7B
  .byte $29, $7C, $E3, $7C, $89, $7D, $1D, $7E, $9C, $7E, $09, $7F
  .byte $61, $7F, $A6, $7F, $D8, $7F, $F5, $7F, $FF, $7F, $FF, $7F
