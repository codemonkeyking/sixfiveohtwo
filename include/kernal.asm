; include/kernal.asm — shared symbols for user programs (not firmware).
;
; rom/kernal.asm is the executable image at $F800. This file only names
; jump-table and RDKEY addresses plus well-known zero-page slots so
; examples can `.include "../include/kernal.asm"`.
;
; Three-letter names are mnemonics to the assembler and cannot be `=`
; labels. Use KCLS for CLS, KRND for RND, KRDKEY for a longer RDKEY alias.

; Jump table (JMP stubs except RDKEY, which is the body at $FD0C).
KRDKEY   = $FD0C ; A = key $00-$7F; clears KEYLAT
KUMUL    = $FFB0 ; unsigned ($00/$01)*($02/$03) -> $04-$07 (32-bit)
KSMUL    = $FFB3 ; signed 16x16 -> 32 at $04-$07
KUDIV    = $FFB6 ; unsigned 32/16 -> quot $04/$05 rem $06/$07; C=1 if /0
KSDIV    = $FFB9 ; signed 32/16 -> quot $04/$05; C=1 if /0
KUSQRT   = $FFBC ; floor(sqrt($00/$01)) -> $00/$01
KFOVAL   = $FF00 ; filled oval in color A: center (BITX, Y), radii OVALRX, OVALRY
UMULBD   = $FE00 ; UMUL body (no JMP stub)
SMULBD   = $FFB3 ; SMUL (body follows UMUL at $FE00)
KTEXT    = $FFC0 ; VIDMOD = 0 (text)
KGRAPH   = $FFC3 ; VIDMOD = 1 (bitmap)
KBCLS    = $FFC6 ; fill the BANKSEL hires bank (320x200) with 0
KHPLOT   = $FFC9 ; bank[Y*320+BITX] = A in the BANKSEL bank; BITX $12/$13, Y row
KHLINE   = $FFCC ; copy LINLEN bytes from LINPTR onto the BANKSEL bank at (BITX, Y)
KWRAP    = $FFCF ; word-wrap NUL text at TXTPTR; X,Y origin; A last col (0=79)
KCHROUT  = $FFD2 ; write A at CURCOL,CURROW; advance
KRSCROLL = $FFD5 ; move the 80x24 page down one row
KSETCOL  = $FFD8 ; PACKCOL = A
KGETCOL  = $FFDB ; A = PACKCOL
KSETPAL  = $FFDE ; copy 4 bytes at PALPTR into palette slot X
KGETPAL  = $FFE1 ; copy palette slot X to PALPTR
KWAIT    = $FCA8 ; A = jiffies (17050 cycles each); keeps X, Y; A = 0 on return
KRND     = $FFE4 ; next seed byte in A (RNDSEED / RNDSEEDH)
KCOUT    = $FDED ; KCHROUT, but CR is a new line and BS moves back one cell
KCLS     = $FFE7 ; blank glyphs/colors; home cursor
KSCROLL  = $FFEA ; move the page up one row
KPLOT    = $FFED ; CURCOL = X, CURROW = Y
KBCOPY   = $FFF0 ; copy the BANKSEL hires bank (2 or 3) over the other one
KHCHAR   = $FFF3 ; draw glyph A at BITX, Y on the BANKSEL bank; HCHINK, HCHBACK, HCHFLAG
KLINE    = $FFF6 ; line in color A from (BITX, Y) to (LINEX1, LINEY1) on the BANKSEL bank

; Block entries (ADR 0116), a second jump table. PRINT and PRINTN write as
; KCOUT does, but take $0A as a new line too, and clobber A, X, Y and SCRATCH.
; They read main memory: keep the text outside $2000-$9FFF while RAMRD is on.
KPRINT   = $E400 ; print the NUL-terminated string at TXTPTR
KPRINTN  = $E403 ; print LINLEN bytes at TXTPTR, NUL included
KMCOPY   = $E406 ; copy LINLEN bytes from main LINPTR to main BLKDST, overlap-safe
KMFILL   = $E409 ; store A in LINLEN bytes at main BLKDST

; Shape entries (ADR 0118), below the block entries. They draw in color A on
; the BANKSEL hires bank, cut off at the page edge, and clobber A, X, Y,
; SCRATCH, $12-$23 and $2F, as KFOVAL does. X is signed. Equal radii or sides
; give a circle or a square.
KOVAL    = $E3F1 ; outline of the KFOVAL oval
KRECT    = $E3F4 ; outline of the rectangle with corners (BITX, Y) and (LINEX1, LINEY1)
KFRECT   = $E3F7 ; the same rectangle, filled
KPOLY    = $E3FA ; join the Y points at POLYPTR, the last to the first
KFPOLY   = $E3FD ; the same polygon, filled by the even-odd rule; POLYWRK; C=1 if over 16 points

; Sprite entries (ADR 0119). A sprite is 16x16 pixels of 4 bits: 16 rows of 8
; bytes, the left pixel in the high nibble. Numbers are 0-31; C=1 means a
; higher one, and nothing done. They clobber A, X, Y and SCRATCH only. Sprites
; outlive the program that wrote them, so write yours before drawing.
KSPRPUT  = $EDF7 ; copy 128 bytes from main LINPTR to sprite A
KSPRPLOT = $EDFA ; pixel Y (row * 16 + column) of sprite X = color A, 0-15
KSPRDRAW = $EDFD ; draw sprite A at (BITX signed, Y); rows 241-255 are -15 to -1; X = palette row * 16 + flips; color 0 is see-through
SPRFLIPH = $01   ; KSPRDRAW and KTRNDRAW X bit: mirror left to right
SPRFLIPV = $02   ; KSPRDRAW and KTRNDRAW X bit: mirror top to bottom

; Turned sprites (ADR 0120). KSPRTURN renders a sprite, turned, into one of 64
; pictures of 24x24 pixels, 12 bytes a row, numbered 0-63. That takes about
; five frames, so do it once and draw the pictures. C=1 means a bad number, and
; nothing done. They clobber A, X, Y and SCRATCH only.
KSPRTURN = $EDF4 ; turn sprite A clockwise by Y/256 of a turn into picture X
KTRNDRAW = $EDF1 ; draw picture A as KSPRDRAW draws the unturned sprite, about the same center; rows 237-255 are -19 to -1; flips come after the turn

; Zero page used by the kernal (do not keep pointers in SCRATCH across JSR).
SCRATCH  = $00 ; $00-$09 clobbered by CHROUT, SCROLL, RSCROLL, CLS, SETPAL, GETPAL, RND, WRAP, PRINT, PRINTN, BCLS, HPLOT, HLINE, UMUL, SMUL, UDIV, SDIV, USQRT, LINE, the shapes, and the sprites
MULALO   = $00 ; UMUL/SMUL factor A lo
MULAHI   = $01
MULBLO   = $02
MULBHI   = $03
PROD0    = $04 ; product lo
PROD1    = $05
PROD2    = $06
PROD3    = $07
PALPTR   = $0A ; lo; PALPTRH is the hi byte of the SETPAL/GETPAL pointer
PALPTRH  = $0B
RNDSEED  = $0C ; lo; RNDSEEDH is hi; a zero seed becomes 1
RNDSEEDH = $0D
TXTPTR   = $0E ; lo; WRAP, PRINT and PRINTN text pointer
TXTPTRH  = $0F
WRAPMG   = $10 ; WRAP left margin (SCROLL clobbers $00-$09, not these)
WRAPLT   = $11 ; WRAP last column while WRAP runs
BITX     = $12 ; HPLOT/HLINE X lo
BITXH    = $13
LINLEN   = $14 ; HLINE, PRINTN, MCOPY and MFILL count lo
LINLENH  = $15
LINPTR   = $16 ; HLINE, MCOPY and SPRPUT source lo (main)
LINPTRH  = $17
BLKDST   = $18 ; MCOPY and MFILL destination lo (shares OVALRX)
BLKDSTH  = $19
OVALRX   = $18 ; FOVAL and OVAL horizontal radius, 0-255
OVALRXH  = $19 ; ignored
OVALRY   = $1A ; FOVAL and OVAL vertical radius, 0-255
HCHINK   = $1B ; HCHAR ink color
HCHBACK  = $1C ; HCHAR clear-pixel color
HCHFLAG  = $1D ; HCHAR: bit 7 set paints clear pixels with HCHBACK
LINEX1   = $14 ; LINE end X lo (shares HLINE's LINLEN)
LINEX1H  = $15
LINEY1   = $16 ; LINE end Y
POLYPTR  = $16 ; POLY and FPOLY point table lo: X then Y, 16-bit signed, -4096 to 4095
POLYPTRH = $17
POLYWRK  = $18 ; FPOLY work area lo (main, 16 bytes for each point)
POLYWRKH = $19
CURCOL   = $24 ; 0-79
CURROW   = $25 ; 0-23 (CHROUT treats 24 as scroll then write on 23)
PACKCOL  = $26 ; (fg << 4) | bg
KEYLAT   = $27 ; $00 empty; else bit 7 set and key in bits 0-6
VIDMOD   = $28 ; $00 text, $01 bitmap
; Soft switches in the I/O page $0800-$09FF (ADR 0105). $D000-$FFFF is ROM.
; Three aux banks hold video memory (ADR 0067): bank 1 the text bank, bank 2
; hires page 1, bank 3 hires page 2. RAMRD/RAMWRT turn on the $2000-$9FFF
; window onto the bank BANKSEL names; PAGE2 picks the hires page shown.
RAMRDF   = $0802 ; RAMRD off (main)
RAMRDO   = $0803 ; RAMRD on (window reads the BANKSEL bank)
RAMWRF   = $0804 ; RAMWRT off
RAMWRO   = $0805 ; RAMWRT on (window writes the BANKSEL bank)
; 12 KB of RAM lie under the ROM (ADR 0158), as the language card of an Apple
; II did. Stores can go there while the kernal stays usable. While loads read
; the RAM there is no kernal, no syscall and no IRQ handler but your own, so
; store to LCRDF before you call one or return.
LCRDF    = $0808 ; loads from $D000-$FFFF read the ROM
LCRDO    = $0809 ; ... read the RAM
LCWRF    = $080A ; stores to $D000-$FFFF are ignored
LCWRO    = $080B ; ... write the RAM
LCRDST   = $0811 ; load: $80 while loads read the RAM
LCWRST   = $0812 ; load: $80 while stores write it
PAGE1SW  = $0854 ; PAGE2 off: show hires page 1 (bank 2)
PAGE2SW  = $0855 ; PAGE2 on: show hires page 2 (bank 3)
BANKSEL  = $0870 ; bits 1-0 window bank 1-3, bit 2 high 32KiB half; reset $02
; Memory manager (ADR 0067): set the registers, then store a command at
; MMCMD; the host runs it before the next instruction. MMCMD reads back $00
; when it ran and $FF when it was refused (bank not 1-3, unknown command).
MMMAIN   = $0880 ; main address lo, hi
MMOFF    = $0882 ; bank offset lo, hi
MMBANK   = $0884 ; bank 1-3
MMLEN    = $0885 ; length lo, hi (0 moves nothing)
MMCMD    = $0887 ; command, below
MMFILL   = $0888 ; fill value
MMDST    = $0889 ; move/copy destination offset lo, hi
MMDBANK  = $088B ; copy destination bank 1-3
MMSTASH  = $00   ; main -> bank
MMFETCH  = $01   ; bank -> main (never into $0800-$09FF or $D000-$FFFF)
MMFILLC  = $02   ; fill bank with MMFILL
MMMOVE   = $03   ; bank MMOFF -> bank MMDST, overlap-safe
MMMAINM  = $05   ; main MMMAIN -> main MMDST, overlap-safe (not into I/O or ROM)
MMMAINF  = $06   ; fill main at MMMAIN with MMFILL (not into I/O or ROM)
MMRECT   = $07   ; MMROWS rows of MMLEN bytes, MMBANK MMOFF -> MMDBANK MMDST
MMRECTK  = $08   ; the same, leaving out bytes equal to MMKEY
; Rectangle registers (ADR 0116). MMBANK 0 reads main memory at MMOFF. The
; strides are added to the two offsets after each row (320 on a hires page).
MMROWS   = $0860 ; rows (0 copies nothing)
MMSSTR   = $0861 ; source stride lo
MMSSTRH  = $0862
MMDSTR   = $0863 ; destination stride lo
MMDSTRH  = $0864
MMKEY    = $0865 ; the see-through color of MMRECTK
; The packed copy (ADR 0119) reads two 4-bit pixels a byte, the left one in
; the high nibble. MMLEN counts pixels. A nonzero nibble is written with the
; palette row above it; a zero one is left out. Do not overlap the two areas.
MMRECTP  = $09   ; MMROWS rows of MMLEN packed pixels, MMBANK MMOFF -> MMDBANK MMDST
MMPAL    = $0866 ; bits 7-4 palette row, bit 0 start at the low nibble, bit 1 read right to left
; Standard-I/O port (ADR 0068), served by the OS shell's mounted root.
; While output is redirected CHROUT and COUT write to the file; while input
; is redirected RDKEY reads from it ($04 at the end). Reads $00 otherwise.
STDSTAT  = $08A0 ; bit 7 output redirected, bit 6 input redirected, bit 0 hold
STDPUT   = $08A1 ; store: append a byte to the output file
STDGET   = $08A2 ; load: next input byte
STDOUT   = $80   ; STDSTAT bit: output goes to the file (hold off)
STDIN    = $40   ; STDSTAT bit: input comes from the file (hold off)
STDHOLD  = $01   ; store to STDSTAT: 1 reaches the real screen and keyboard
; Real-time clock (ADR 0075). Store any value to RTCSNAP to capture the host's
; local date and time; the fields below then hold that one instant, in binary.
; Read before the first store gives $00. The fields are read-only.
RTCSNAP  = $08B0 ; store: capture the time
RTCYEARL = $08B1 ; year lo
RTCYEARH = $08B2 ; year hi
RTCMONTH = $08B3 ; 1-12
RTCDAY   = $08B4 ; 1-31
RTCHOUR  = $08B5 ; 0-23
RTCMIN   = $08B6 ; 0-59
RTCSEC   = $08B7 ; 0-59
MMCOPY   = $04   ; bank MMBANK MMOFF -> bank MMDBANK MMDST
; Interval timer (ADR 0113): counts processor cycles. Set the period, then
; store to TMRCTL. With TMRIRQ on, the ROM IRQ handler jumps to TMRVEC (CLI
; first). A handler saves A, X and Y, stores to TMRSTAT and ends in RTI; it
; must not call the kernal, use $00-$09 or use the memory manager. A store to
; TMRHALT sleeps until the next tick; then store to TMRSTAT, or the next one
; returns at once. The timer stops when the program ends.
TMRCTL   = $0890 ; TMRRUN, TMRIRQ; a store with TMRRUN restarts the count
TMRSTAT  = $0891 ; load: $80 when a tick passed; store: acknowledge
TMRPER   = $0892 ; period in cycles lo (0 = 65536)
TMRPERH  = $0893
TMRCNT   = $0894 ; ticks lo; load it before TMRCNTH
TMRCNTH  = $0895
TMRHALT  = $0896 ; store: halt until the next tick
TMRVEC   = $0898 ; IRQ handler lo
TMRVECH  = $0899
TMRRUN   = $01   ; TMRCTL bit: count
TMRIRQ   = $02   ; TMRCTL bit: raise an IRQ at each tick
; Joystick and mouse (ADR 0157), in a window; without one all read $00. The held
; arrow keys and the space bar are the joystick. A store to JOYHIT or MOUHIT
; clears it. Load MOUX first: that captures the place for the other bytes.
JOYSTK   = $08E0 ; held: JOYUP, JOYDOWN, JOYLEFT, JOYRIGHT, JOYFIRE
JOYHIT   = $08E1 ; the same bits: pressed since the last store here
JOYCTL   = $08E2 ; store JOYONLY: the keys of the joystick are not typed
MOUBTN   = $08E4 ; held: MOULEFT, MOURIGHT, MOUMID; MOUON on the picture
MOUHIT   = $08E5 ; buttons pressed since the last store here
MOUX     = $08E6 ; hires column lo, 0 to 319
MOUXH    = $08E7
MOUY     = $08E8 ; hires row, 0 to 199
MOUCOL   = $08E9 ; text column, 0 to 79
MOUROW   = $08EA ; text row, 0 to 23
MOUWHL   = $08EB ; rows the wheel turned since the last store here: 1 to 127 down, $FF to $80 up
MOUCTL   = $08EC ; store MOUTYPED: a click or a turn types MOUKEY, once until a store to
                 ;   MOUHIT or MOUWHL (ADR 0188)
JOYUP    = $01
JOYDOWN  = $02
JOYLEFT  = $04
JOYRIGHT = $08
JOYFIRE  = $10
JOYONLY  = $01
MOULEFT  = $01
MOURIGHT = $02
MOUMID   = $04
MOUON    = $80
MOUTYPED = $01
MOUKEY   = $1D   ; the key that KRDKEY gives then
; Serial line (ADR 0160), with the registers and status bits of a 6551. six has
; one with -serial. It has no baud rate and raises no IRQ: look at SERSTAT.
SERDATA  = $08F0 ; store: send a byte; load: take the next one, $00 without one
SERSTAT  = $08F1 ; load: the bits below; store: clear the next two
SERCMD   = $08F2 ; reads back, does nothing
SERCTL   = $08F3 ; the same
SERRX    = $08   ; SERSTAT bit: a byte has come in
SERTX    = $10   ; SERSTAT bit: there is room to send
SERDCD   = $20   ; SERSTAT bit: nobody is connected
SERDSR   = $40   ; SERSTAT bit: no line is attached
; DCC port to a model railroad (ADR 0201). six has one with -dcc. It tells what is new
; on the track, and turns commands into packets.
DCCSTAT  = $08D0 ; load: the bits below; store: take the next event
DCCKIND  = $08D1 ; load: what the event is: DCCTURN, DCCSTOP or DCCPOWER
DCCNUM   = $08D2 ; lo, hi. Load: the turnout of the event; store: that of a command
DCCVAL   = $08D4 ; the same for its value: DCCCLOSE, 1 for power on, and DCCON for a command
DCCCMD   = $08D5 ; store: a command; load: 0, or $FF when it was refused
DCCCOUNT = $08D6 ; load: good packets or messages so far; $FF goes on to $00
DCCERRS  = $08D7 ; load: how many were not good, up to $FF
DCCEVENT = $80   ; DCCSTAT bit: an event is there
DCCNONE  = $40   ; DCCSTAT bit: no line is attached
DCCAWAY  = $20   ; DCCSTAT bit: nobody is connected
DCCROOM  = $10   ; DCCSTAT bit: all is sent, and there is room for more
DCCTELLS = $08   ; DCCSTAT bit: the line tells of the power, so silence means nothing
DCCTURN  = $01   ; a turnout has moved, or is to move
DCCSTOP  = $02   ; all engines stop at once
DCCPOWER = $03   ; only an event: the track power went on or off
DCCNEW   = $03   ; command: forget the turnouts, the counts and what has come
DCCCLOSE = $01   ; DCCVAL bit: closed, not thrown
DCCON    = $02   ; DCCVAL bit of a command: the output goes on, not off
; Sound (ADR 0121): three voices, a filter, a volume and a reverb. SNDPER is the period
; of a wave in processor cycles (below 2 is silent); every store acts at once.
; Storing a waveform with SNDGATE starts a note's envelope, and storing the
; waveform alone lets it fade. Voices 2 and 3 have the same registers. At
; power-on and when a program ends the volume is 15, SNDDUTY $80 and SNDSR $F0,
; so SNDPER and SNDON are enough for a square wave.
SNDCTL   = $0900 ; SNDGATE, SNDSYNC, SNDRING, SNDTEST and waveform bits
SNDDUTY  = $0901 ; pulse width in 1/256 of a wave
SNDPER   = $0902 ; period in cycles lo
SNDPERH  = $0903
SNDAD    = $0904 ; attack time in the high 4 bits, decay in the low
SNDSR    = $0905 ; sustain level in the high 4 bits, release time in the low
SNDCTL2  = $0910 ; voice 2
SNDDUTY2 = $0911
SNDPER2  = $0912
SNDPER2H = $0913
SNDAD2   = $0914
SNDSR2   = $0915
SNDCTL3  = $0920 ; voice 3
SNDDUTY3 = $0921
SNDPER3  = $0922
SNDPER3H = $0923
SNDAD3   = $0924
SNDSR3   = $0925
SNDVOL   = $0930 ; volume 0 to 15
SNDFLT   = $0931 ; bits 0-2 send voices 1-3 through the filter; its outputs
SNDCUT   = $0932 ; cutoff, as the period of its frequency lo
SNDCUTH  = $0933
SNDRES   = $0934 ; resonance 0 to 15
SNDROOM  = $0935 ; how long a room rings in the high 4 bits, how loud in the low
SNDGATE  = $01   ; SNDCTL bit: hold the note
SNDSYNC  = $02   ; SNDCTL bit: restart with voice 3 (voice 2: 1, voice 3: 2)
SNDRING  = $04   ; SNDCTL bit: ring modulate the triangle with that voice
SNDTEST  = $08   ; SNDCTL bit: hold the wave at its start
SNDTRI   = $10   ; SNDCTL bit: triangle
SNDSAW   = $20   ; SNDCTL bit: sawtooth
SNDPUL   = $40   ; SNDCTL bit: pulse
SNDNOI   = $80   ; SNDCTL bit: noise
SNDON    = $41   ; SNDPUL and SNDGATE
SNDLOW   = $10   ; SNDFLT bit: low-pass output
SNDBAND  = $20   ; SNDFLT bit: band-pass output
SNDHIGH  = $40   ; SNDFLT bit: high-pass output
SNDMUTE3 = $80   ; SNDFLT bit: silence voice 3 beside the filter
SNDSMP   = $08   ; SNDFLT bit: send the samples through the filter

; Samples (ADR 0122, 0126): recorded sound beside the voices. KWAVPLAY starts a
; .wav or MP3 file and the device plays it to its end by itself. To play sound from memory,
; set the format, period, address and length, then store SMPPUT to SMPCMD.
SMPCTL   = $0940 ; SMPRUN, SMP16, SMPSTER; SMPBUSY reads 1 while samples are left
SMPVOL   = $0941 ; level 0 to 15 (power-on 15); 4 is about as loud as a voice
SMPPER   = $0942 ; period of a sample in 1/256 cycles lo; 0 holds
SMPPERH  = $0943
SMPPTR   = $0944 ; block in main memory lo
SMPPTRH  = $0945
SMPLEN   = $0946 ; bytes in the block lo
SMPLENH  = $0947
SMPCMD   = $0948 ; store: a command; load: $00, or $FF when it was refused
SMPLEFT  = $0949 ; block bytes still queued lo, of at most 8192; read it before the high byte
SMPLEFTH = $094A
SMPHND   = $094B ; handle of the open file to take over
SMPSIZE  = $094C ; bytes of that file to play, 4 bytes
SMPRUN   = $01   ; SMPCTL bit: play
SMP16    = $02   ; SMPCTL bit: signed 16-bit samples, low byte first (else unsigned bytes)
SMPSTER  = $04   ; SMPCTL bit: left and right, heard as their average
SMPBUSY  = $80   ; SMPCTL bit, read only: something is still to be heard
SMPPUT   = 1     ; SMPCMD: copy the block into the queue
SMPCLR   = 2     ; SMPCMD: drop everything
SMPFILE  = 3     ; SMPCMD: play the open file SMPHND from its position, and free the handle
SMPMP3   = 4     ; SMPCMD: play the open MP3 file SMPHND from its start, set SMPCTL and SMPPER for it, and free the handle
KWAVPLAY = $EA73 ; play the .wav or MP3 file named at TXTPTR; C=1 and an error code in A when it cannot
KWAVSTOP = $EA76 ; stop it
; Text bank offsets (bank 1). With BANKSEL $01 and the window on they
; appear at CPU $2000 + offset.
TXGLYPH  = $0400 ; 80x24 glyphs
TXCOLOR  = $0B80 ; 80x24 colors (fg << 4) | bg
TXPAL    = $1300 ; 256 x RGBA palette
TXSPRITE = $2000 ; 32 sprites x 128 bytes, to $2FFF
TXTURNED = $3000 ; 64 turned pictures x 288 bytes, to $77FF
