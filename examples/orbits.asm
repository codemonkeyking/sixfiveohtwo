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
; 1977-08-20 heliocentric ecliptic longitudes (Earth 327.77°, Mars 44.36°,
; Jupiter 80.69°, Saturn 140.98°, Uranus 221.48°, Neptune 255.53°). These
; are from NASA/JPL Horizons (https://ssd.jpl.nasa.gov/horizons/, DE441,
; vector table, Sun-centered, ecliptic of J2000), queried for each planet
; body (399, 499, 599, 699, 799, 899) at 1977-08-20 14:29 UT, the launch
; time of Voyager 2. Each has a 24-bit
; phase (2^24 per orbit); the high 16 bits are its angle.
; Voyager 2 is a green pixel that flies by gravity: a 32-bit position and
; velocity, pulled by the Sun each frame (semi-implicit Euler). At closest
; approach inside the sphere of influence of Jupiter, Saturn, Uranus or
; Neptune, its velocity relative to the planet turns by a fixed angle (a
; patched-conic flyby). The launch velocity and the four turns are fitted
; by fit_the_constants (crates/computer/tests/orbits.rs) so the flybys fall
; near 1979-07-09, 1981-08-26, 1986-01-24 and 1989-08-25.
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
QTURN   = $40   ; a quarter turn in SANG's high byte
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
SUNX    = $41
SUNY    = $42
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
BKIX    = $6E   ; planet index across calls that clobber X
PHFR     = $30   ; planet phase fraction, one byte per planet (6)
PHLO     = $43   ; phase low (6)
PHHI     = $49   ; phase high (6)
PKIX    = $71   ; flyby planet: 0 Jupiter, 1 Saturn, 2 Uranus, 3 Neptune
PIDX    = $72   ; PKIX * 16, offset into pdata
FROZ    = $73   ; nonzero once Voyager passes 100 AU
MTFR    = $74   ; mission clock fraction (1/65536 yr)
MTLO    = $75   ; T = MTHI:MTLO, years x 256
MTHI    = $76
VOFFS   = $79   ; nonzero while Voyager is off the bitmap
PLNX     = $7C   ; planet x, 1/2^24 AU (4 bytes)
PLNY     = $80   ; planet y (4)
UVLX    = $84   ; Voyager velocity relative to the planet (4)
UVLY    = $88   ; (4)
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
VGRX    = $C0   ; Voyager x in 1/256 AU (signed 16)
VGRY    = $C2
RSQR    = $C4   ; VGRX² + VGRY² (4)
RDST    = $C8   ; distance from the Sun, 1/256 AU (2)
GPUL    = $CA   ; Sun pull for this distance (2)
PVELY     = $CC   ; planet velocity y (4)
MULA    = $D8   ; smul15 factor and result (4)
MULS    = $DC   ; smul15 sine factor (2)
MULP    = $DE   ; 48-bit product (6)
SIGN     = $E4
QNUM    = $E5   ; isqrt / divide numerator, quotient (4)
QREM    = $E9   ; remainder (4)
QTRY    = $ED   ; trial (3)
QSQR    = $F0   ; square root (2)
SANG    = $F2   ; sine angle, 65536 per turn (2)
SVAL    = $F4   ; sine result, ±32767 (2)
TMP16   = $F6   ; scratch (2)
RNDB    = $F8   ; smul15 rounding: 0 truncates, $40 rounds to nearest


* = $0A00
  JSR KGRAPH
  JSR loadpal
  LDA #CXLO
  STA SUNX
  LDA #CYVAL
  STA SUNY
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
  STX BKIX
  LDA PHLO,X
  STA SANG
  LDA PHHI,X
  STA SANG+1
  LDA poff,X
  JSR ppix
  LDX BKIX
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

; POSX/POSXH, POSY = Sun + A px at angle SANG, rounded to the nearest pixel.
ppix:
  STA RADIUS
  LDA #RNDH
  STA RNDB
  JSR cos16
  JSR marad
  JSR smul15
  CLC
  LDA #CYVAL
  ADC MULA
  STA POSY
  JSR sin16
  JSR marad
  JSR smul15
  SEC
  LDA #CXLO
  SBC MULA
  STA POSX
  LDA #ZERO
  SBC MULA+1
  STA POSXH
  LDA #ZERO
  STA RNDB
  RTS

; MULA = RADIUS, MULS = SVAL.
marad:
  LDA RADIUS
  STA MULA
  LDA #ZERO
  STA MULA+1
  STA MULA+2
  STA MULA+3
  LDA SVAL
  STA MULS
  LDA SVAL+1
  STA MULS+1
  RTS

; The Sun, drawn once on page 2.
drawsun:
  LDA SUNX
  STA BITX
  LDA #ZERO
  STA BITXH
  LDA #RSUN
  STA BLOBR
  LDY SUNY
  LDA #COLSUN
  JMP disk

; Earth through Neptune on page 1.
draw:
  LDX #ZERO
dr1:
  STX BKIX
  LDA PIXL,X
  STA BITX
  LDA PIXH,X
  STA BITXH
  LDA prad,X
  STA BLOBR
  LDY PIXY,X
  LDA pcol,X
  JSR disk
  LDX BKIX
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
; GPUL = min(kgrav / RSQR, $FFFF): the pull for this distance.
  LDX #LAST4
vskg:
  LDA kgrav,X
  STA QNUM,X
  DEX
  BPL vskg
  JSR udivr2
  LDA QNUM+2
  ORA QNUM+3
  BEQ vs1
  LDA #ALLONE
  STA QNUM
  STA QNUM+1
vs1:
  LDA QNUM
  STA GPUL
  LDA QNUM+1
  STA GPUL+1
  LDA VGRX
  STA TMP16
  LDA VGRX+1
  STA TMP16+1
  JSR accel
  CLC
  LDX #ZERO
  LDY #LONG
vsax:
  LDA VOYVX,X
  ADC MULA,X
  STA VOYVX,X
  INX
  DEY
  BNE vsax
  LDA VGRY
  STA TMP16
  LDA VGRY+1
  STA TMP16+1
  JSR accel
  CLC
  LDX #ZERO
  LDY #LONG
vsay:
  LDA VOYVY,X
  ADC MULA,X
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
  STX TMP16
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
  ADC TMP16
  STA VOYX+3
  LDX #ZERO
  LDA VOYVY+3
  BPL vsy1
  DEX
vsy1:
  STX TMP16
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
  ADC TMP16
  STA VOYY+3
  LDA #ZERO
  STA PKIX
vsf:
  JSR flyby
  INC PKIX
  LDA PKIX
  CMP #NFLY
  BNE vsf
  JMP geom

; MULA = -sign(TMP16) · ((GPUL · ((|TMP16| << 15) / RDST)) >> 11): one axis of the
; Sun's pull, 1/2^32 AU per frame².
accel:
  LDA TMP16+1
  STA SIGN
  JSR abst
  LDA #ZERO
  STA PROD0
  STA PROD1
  LDA TMP16
  STA PROD2
  LDA TMP16+1
  STA PROD3
  LSR PROD3
  ROR PROD2
  ROR PROD1
  LDA RDST
  STA MULALO
  LDA RDST+1
  STA MULAHI
  JSR KUDIV
  LDA PROD0
  STA MULBLO
  LDA PROD1
  STA MULBHI
  LDA GPUL
  STA MULALO
  LDA GPUL+1
  STA MULAHI
  JSR KUMUL
; >> 11: bytes 1-3, then three more shifts.
  LDA PROD1
  STA MULA
  LDA PROD2
  STA MULA+1
  LDA PROD3
  STA MULA+2
  LDA #ZERO
  STA MULA+3
  LDX #SHIFT3
acsh:
  LSR MULA+2
  ROR MULA+1
  ROR MULA
  DEX
  BNE acsh
  LDA SIGN
  BMI acrts
  JMP nega
acrts:
  RTS

; VGRX, VGRY = position in 1/256 AU; RSQR = VGRX² + VGRY²; RDST = √RSQR.
geom:
  LDA VOYX+2
  STA VGRX
  LDA VOYX+3
  STA VGRX+1
  LDA VOYY+2
  STA VGRY
  LDA VOYY+3
  STA VGRY+1
  LDA VGRX
  STA TMP16
  LDA VGRX+1
  STA TMP16+1
  JSR sq16
  LDX #LAST4
gm1:
  LDA PROD0,X
  STA RSQR,X
  DEX
  BPL gm1
  LDA VGRY
  STA TMP16
  LDA VGRY+1
  STA TMP16+1
  JSR sq16
  CLC
  LDX #ZERO
  LDY #LONG
gm2:
  LDA RSQR,X
  ADC PROD0,X
  STA RSQR,X
  STA QNUM,X
  INX
  DEY
  BNE gm2
  JSR isqrt
  LDA QSQR
  STA RDST
  LDA QSQR+1
  STA RDST+1
  CMP #FROZR
  BCC gm3
  LDA #ONEVAL
  STA FROZ
gm3:
  RTS

; PROD0-3 = TMP16² (TMP16 signed).
sq16:
  JSR abst
  LDA TMP16
  STA MULALO
  STA MULBLO
  LDA TMP16+1
  STA MULAHI
  STA MULBHI
  JMP KUMUL

; TMP16 = |TMP16|.
abst:
  LDA TMP16+1
  BPL abrts
  SEC
  LDA #ZERO
  SBC TMP16
  STA TMP16
  LDA #ZERO
  SBC TMP16+1
  STA TMP16+1
abrts:
  RTS

; POSX/POSXH, POSY = Sun + (VGRX, VGRY) · 17 / √(256·RDST): the square-root
; scale. VOFFS = 1 when the pixel is off the bitmap.
vdisp:
  LDA #ONEVAL
  STA VOFFS
  LDA #ZERO
  STA QNUM
  STA QNUM+3
  LDA RDST
  STA QNUM+1
  LDA RDST+1
  STA QNUM+2
  JSR isqrt
  LDA QSQR
  ORA QSQR+1
  BNE vd1
  RTS
vd1:
  LDA VGRY
  STA TMP16
  LDA VGRY+1
  STA TMP16+1
  JSR vscl
  SEC
  LDA #CXLO
  SBC MULA
  STA POSX
  LDA #ZERO
  SBC MULA+1
  STA POSXH
  LDA VGRX
  STA TMP16
  LDA VGRX+1
  STA TMP16+1
  JSR vscl
  CLC
  LDA #CYVAL
  ADC MULA
  STA POSY
  LDA #ZERO
  ADC MULA+1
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

; MULA (16-bit signed) = sign(TMP16) · round(|TMP16| · VSCALE / QSQR).
vscl:
  LDA TMP16+1
  STA SIGN
  JSR abst
  LDA TMP16
  STA MULALO
  LDA TMP16+1
  STA MULAHI
  LDA #VSCALE
  STA MULBLO
  LDA #ZERO
  STA MULBHI
  JSR KUMUL
; Round to nearest: add QSQR/2 to the product before dividing.
  LDA QSQR+1
  LSR A
  STA TMP16+1
  LDA QSQR
  ROR A
  STA TMP16
  CLC
  LDA PROD0
  ADC TMP16
  STA PROD0
  LDA PROD1
  ADC TMP16+1
  STA PROD1
  LDA PROD2
  ADC #ZERO
  STA PROD2
  LDA PROD3
  ADC #ZERO
  STA PROD3
  LDA QSQR
  STA MULALO
  LDA QSQR+1
  STA MULAHI
  JSR KUDIV
  LDA PROD0
  STA MULA
  LDA PROD1
  STA MULA+1
  LDA #ZERO
  STA MULA+2
  STA MULA+3
  LDA SIGN
  BPL vsrts
  JMP nega
vsrts:
  RTS

; ---- Flybys ---------------------------------------------------------------
; PKIX = 0 Jupiter .. 3 Neptune. Inside the planet's sphere of influence, at
; closest approach, turn Voyager's planet-relative velocity once.
flyby:
  LDX PKIX
  LDA DONE,X
  BEQ fb0
  RTS
fb0:
  TXA
  ASL A
  TAX
  SEC
  LDA RDST
  SBC gradt,X
  STA TMP16
  LDA RDST+1
  SBC gradt+1,X
  STA TMP16+1
  JSR abst
  LDA TMP16+1
  BNE fbo1
  LDA TMP16
  CMP #GATE
  BCC fbin
fbo1:
  JMP fbout
fbin:
  LDA PKIX
  ASL A
  ASL A
  ASL A
  ASL A
  STA PIDX
  JSR pang
  JSR ppos
; QNUM = ((VOYX - PLNX) >> 16)² + ((VOYY - PLNY) >> 16)²
  SEC
  LDA VOYX
  SBC PLNX
  LDA VOYX+1
  SBC PLNX+1
  LDA VOYX+2
  SBC PLNX+2
  STA TMP16
  LDA VOYX+3
  SBC PLNX+3
  STA TMP16+1
  JSR sq16
  LDX #LAST4
fbd1:
  LDA PROD0,X
  STA QNUM,X
  DEX
  BPL fbd1
  SEC
  LDA VOYY
  SBC PLNY
  LDA VOYY+1
  SBC PLNY+1
  LDA VOYY+2
  SBC PLNY+2
  STA TMP16
  LDA VOYY+3
  SBC PLNY+3
  STA TMP16+1
  JSR sq16
  CLC
  LDX #ZERO
  LDY #LONG
fbd2:
  LDA QNUM,X
  ADC PROD0,X
  STA QNUM,X
  INX
  DEY
  BNE fbd2
; Outside the sphere of influence?
  LDX PIDX
  LDA QNUM
  CMP pdata+8,X
  LDA QNUM+1
  SBC pdata+9,X
  LDA QNUM+2
  SBC pdata+10,X
  LDA QNUM+3
  SBC pdata+11,X
  BCS fbout
; Moving away again: closest approach was last frame.
  LDA PKIX
  ASL A
  ASL A
  TAX
  LDA PREV,X
  CMP QNUM
  LDA PREV+1,X
  SBC QNUM+1
  LDA PREV+2,X
  SBC QNUM+2
  LDA PREV+3,X
  SBC QNUM+3
  BCC fbturn
  LDA QNUM
  STA PREV,X
  LDA QNUM+1
  STA PREV+1,X
  LDA QNUM+2
  STA PREV+2,X
  LDA QNUM+3
  STA PREV+3,X
  RTS
fbout:
  LDA PKIX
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
  LDX PKIX
  LDA #ONEVAL
  STA DONE,X
  LDA PKIX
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
  STA UVLX,X
  INX
  DEY
  BNE fbu1
  SEC
  LDX #ZERO
  LDY #LONG
fbu2:
  LDA VOYVY,X
  SBC PVELY,X
  STA UVLY,X
  INX
  DEY
  BNE fbu2
; QNUM = UVLX·cos - UVLY·sin
  JSR maux
  LDY #TURNC
  JSR msturn
  JSR smul15
  LDX #LAST4
fbr1:
  LDA MULA,X
  STA QNUM,X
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
  LDA QNUM,X
  SBC MULA,X
  STA QNUM,X
  INX
  DEY
  BNE fbr2
; VOYVY = UVLX·sin + UVLY·cos + PVELY
  JSR maux
  LDY #TURNS
  JSR msturn
  JSR smul15
  LDX #LAST4
fbr3:
  LDA MULA,X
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
  ADC MULA,X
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
; VOYVX = QNUM + PVELX
  CLC
  LDX #ZERO
  LDY #LONG
fbr6:
  LDA QNUM,X
  ADC PVELX,X
  STA VOYVX,X
  INX
  DEY
  BNE fbr6
  RTS

maux:
  LDX #LAST4
mux1:
  LDA UVLX,X
  STA MULA,X
  DEX
  BPL mux1
  RTS

mauy:
  LDX #LAST4
muy1:
  LDA UVLY,X
  STA MULA,X
  DEX
  BPL muy1
  RTS

; MULS = the planet's turn cos (Y = 12) or sin (Y = 14).
msturn:
  TYA
  CLC
  ADC PIDX
  TAX
  LDA pdata,X
  STA MULS
  LDA pdata+1,X
  STA MULS+1
  RTS

; SANG = the flyby planet's angle.
pang:
; Jupiter is planet 2, so its phase is PHLO+2.
  LDX PKIX
  LDA PHLO+2,X
  STA SANG
  LDA PHHI+2,X
  STA SANG+1
  RTS

; PLNX, PLNY = orbit radius · (cos, sin) of SANG.
ppos:
  JSR cos16
  LDY #PRAD
  JSR mapd
  JSR smul15
  LDX #LAST4
pp1:
  LDA MULA,X
  STA PLNX,X
  DEX
  BPL pp1
  JSR sin16
  LDY #PRAD
  JSR mapd
  JSR smul15
  LDX #LAST4
pp2:
  LDA MULA,X
  STA PLNY,X
  DEX
  BPL pp2
  RTS

; PVELX, PVELY = orbital speed · (-sin, cos) of SANG.
pvel:
  JSR sin16
  LDY #PSPEED
  JSR mapd
  JSR smul15
  JSR nega
  LDX #LAST4
pv1:
  LDA MULA,X
  STA PVELX,X
  DEX
  BPL pv1
  JSR cos16
  LDY #PSPEED
  JSR mapd
  JSR smul15
  LDX #LAST4
pv2:
  LDA MULA,X
  STA PVELY,X
  DEX
  BPL pv2
  RTS

; MULA = pdata[PIDX + Y .. +3], MULS = SVAL.
mapd:
  TYA
  CLC
  ADC PIDX
  TAX
  LDA pdata,X
  STA MULA
  LDA pdata+1,X
  STA MULA+1
  LDA pdata+2,X
  STA MULA+2
  LDA pdata+3,X
  STA MULA+3
  LDA SVAL
  STA MULS
  LDA SVAL+1
  STA MULS+1
  RTS

; ---- Fixed-point helpers -------------------------------------------------
; MULA = sign(MULA·MULS) · ((|MULA| · |MULS| + RNDB·256) >> 15); MULA signed 32, MULS
; signed 16.
smul15:
  LDA MULA+3
  EOR MULS+1
  STA SIGN
  LDA MULA+3
  BPL sm1
  JSR nega
sm1:
  LDA MULS+1
  BPL sm2
  SEC
  LDA #ZERO
  SBC MULS
  STA MULS
  LDA #ZERO
  SBC MULS+1
  STA MULS+1
sm2:
  LDA MULS
  STA MULALO
  LDA MULS+1
  STA MULAHI
  LDA MULA
  STA MULBLO
  LDA MULA+1
  STA MULBHI
  JSR KUMUL
  LDX #LAST4
sm3:
  LDA PROD0,X
  STA MULP,X
  DEX
  BPL sm3
  LDA #ZERO
  STA MULP+4
  STA MULP+5
  LDA MULA+2
  ORA MULA+3
  BEQ sm4
  LDA MULS
  STA MULALO
  LDA MULS+1
  STA MULAHI
  LDA MULA+2
  STA MULBLO
  LDA MULA+3
  STA MULBHI
  JSR KUMUL
  CLC
  LDA MULP+2
  ADC PROD0
  STA MULP+2
  LDA MULP+3
  ADC PROD1
  STA MULP+3
  LDA PROD2
  ADC #ZERO
  STA MULP+4
  LDA PROD3
  ADC #ZERO
  STA MULP+5
sm4:
  CLC
  LDA MULP+1
  ADC RNDB
  STA MULP+1
  LDX #MPMID
smr:
  LDA MULP,X
  ADC #ZERO
  STA MULP,X
  INX
  CPX #MPLEN
  BNE smr
  ASL MULP+1
  ROL MULP+2
  ROL MULP+3
  ROL MULP+4
  ROL MULP+5
  LDX #LAST4
sm5:
  LDA MULP+2,X
  STA MULA,X
  DEX
  BPL sm5
  LDA SIGN
  BPL sm6
  JMP nega
sm6:
  RTS

; MULA = -MULA (32-bit).
nega:
  SEC
  LDX #ZERO
  LDY #LONG
ng1:
  LDA #ZERO
  SBC MULA,X
  STA MULA,X
  INX
  DEY
  BNE ng1
  RTS

; SVAL = cos(SANG) = sin(SANG + $4000); SANG is left unchanged.
cos16:
  CLC
  LDA SANG+1
  ADC #QTURN
  STA SANG+1
  JSR sin16
  SEC
  LDA SANG+1
  SBC #QTURN
  STA SANG+1
  RTS

; SVAL = 32767·sin(SANG·2π/65536): quarter table with linear interpolation.
sin16:
  LDA SANG
  STA TMP16
  LDA SANG+1
  AND #QMASK
  STA TMP16+1
  LDA SANG+1
  AND #QTURN
  BEQ sn1
  SEC
  LDA #ZERO
  SBC TMP16
  STA TMP16
  LDA #QTURN
  SBC TMP16+1
  STA TMP16+1
sn1:
  LDA TMP16+1
  ASL A
  TAX
  SEC
  LDA sin16t+2,X
  SBC sin16t,X
  STA MULALO
  LDA sin16t+3,X
  SBC sin16t+1,X
  STA MULAHI
  LDA TMP16
  STA MULBLO
  LDA #ZERO
  STA MULBHI
  JSR KUMUL
  CLC
  LDA sin16t,X
  ADC PROD1
  STA SVAL
  LDA sin16t+1,X
  ADC PROD2
  STA SVAL+1
  LDA SANG+1
  BPL sn2
  SEC
  LDA #ZERO
  SBC SVAL
  STA SVAL
  LDA #ZERO
  SBC SVAL+1
  STA SVAL+1
sn2:
  RTS

; QSQR = floor(√QNUM), 32-bit in, 16-bit out. QNUM is consumed.
isqrt:
  LDA #ZERO
  STA QSQR
  STA QSQR+1
  STA QREM
  STA QREM+1
  STA QREM+2
  LDX #SQBITS
isq1:
  ASL QNUM
  ROL QNUM+1
  ROL QNUM+2
  ROL QNUM+3
  ROL QREM
  ROL QREM+1
  ROL QREM+2
  ASL QNUM
  ROL QNUM+1
  ROL QNUM+2
  ROL QNUM+3
  ROL QREM
  ROL QREM+1
  ROL QREM+2
  ASL QSQR
  ROL QSQR+1
  LDA QSQR
  ASL A
  ORA #ONEVAL
  STA QTRY
  LDA QSQR+1
  ROL A
  STA QTRY+1
  LDA #ZERO
  ROL A
  STA QTRY+2
  LDA QREM
  CMP QTRY
  LDA QREM+1
  SBC QTRY+1
  LDA QREM+2
  SBC QTRY+2
  BCC isq2
  LDA QREM
  SEC
  SBC QTRY
  STA QREM
  LDA QREM+1
  SBC QTRY+1
  STA QREM+1
  LDA QREM+2
  SBC QTRY+2
  STA QREM+2
  INC QSQR
isq2:
  DEX
  BNE isq1
  RTS

; QNUM = floor(QNUM / RSQR), 32-bit by 32-bit.
udivr2:
  LDA #ZERO
  STA QREM
  STA QREM+1
  STA QREM+2
  STA QREM+3
  LDX #DIVBITS
ud1:
  ASL QNUM
  ROL QNUM+1
  ROL QNUM+2
  ROL QNUM+3
  ROL QREM
  ROL QREM+1
  ROL QREM+2
  ROL QREM+3
  SEC
  LDA QREM
  SBC RSQR
  STA QTRY
  LDA QREM+1
  SBC RSQR+1
  STA QTRY+1
  LDA QREM+2
  SBC RSQR+2
  STA QTRY+2
  LDA QREM+3
  SBC RSQR+3
  BCC ud2
  STA QREM+3
  LDA QTRY+2
  STA QREM+2
  LDA QTRY+1
  STA QREM+1
  LDA QTRY
  STA QREM
  INC QNUM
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
; BKIX is the character index; HCHAR keeps BITX, so it steps by one cell.
title:
  LDA #COLTTL
  STA HCHINK
  LDA #ZERO
  STA HCHFLAG
  STA BITXH
  STA BKIX
  LDA #TTLEFT
  STA BITX
nextch:
  LDX BKIX
  LDA ttext,X
  BEQ titled
  LDY #TTTOP
  JSR KHCHAR
  CLC
  LDA BITX
  ADC #CHARW
  STA BITX
  INC BKIX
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
  STA BKIX
  LDA #HCHPAINT
  STA HCHFLAG
  LDA #TTLEFT
  STA BITX
lblchar:
  LDX BKIX
  LDA lblbuf,X
  BEQ lbldone
  JSR putch
  INC BKIX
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
  STX BKIX
  LDA pcol,X
  TAX
  JSR KSETPAL
  CLC
  LDA PALPTR
  ADC #LONG
  STA PALPTR
  LDX BKIX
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
  .byte $15, $8B, $61, $41, $7F, $B6
phh0:
  .byte $E9, $1F, $39, $64, $9D, $B5

; ---- Generated by fit_the_constants (crates/computer/tests/orbits.rs) -----
; Sun's pull: GM·dt²·2^44, so kgrav / R2 is in 1/2^28 AU/frame²
kgrav:
  .byte $3E, $58, $42, $7D
; Voyager x, y (1/2^24 AU) at Earth on 1977-08-20; vx, vy (1/2^32 AU per
; frame) fitted
vinit:
  .byte $00, $8A, $D8, $00, $00, $7E, $77, $FF
  .byte $12, $5A, $BC, $01, $B6, $AB, $3A, $03
; Jupiter, Saturn, Uranus, Neptune orbit radius, 1/256 AU
gradt:
  .byte $34, $05, $89, $09, $31, $13, $12, $1E
; per flyby planet: orbit radius (1/2^24 AU), speed (1/2^32 AU/frame), sphere of
; influence² (1/65536 AU²), flyby turn cos, sin (1/32768)
pdata:
  .byte $98, $DD, $33, $05, $B2, $1E, $3A, $01
  .byte $95, $1A, $00, $00, $A3, $0A, $8E, $7F
  .byte $63, $7F, $89, $09, $0E, $F8, $E7, $00
  .byte $0B, $22, $00, $00, $0C, $0B, $85, $7F
  .byte $09, $F9, $30, $13, $20, $72, $A3, $00
  .byte $A8, $1E, $00, $00, $23, $72, $EF, $39
  .byte $FC, $A9, $11, $1E, $73, $A0, $82, $00
  .byte $E8, $55, $00, $00, $A6, $59, $A4, $A4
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
