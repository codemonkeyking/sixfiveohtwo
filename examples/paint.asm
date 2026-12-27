; paint.asm — draw with the mouse (ADR 0157).
;
; The bar at the top has the sixteen colors; a click picks one, and black
; erases. Below it a line follows the pointer while the left button is held:
; each frame draws from the last place to the new one, so a fast stroke has no
; gaps. MOUHIT tells of a click that was over before the frame, which leaves a
; dot. C wipes the page and any other key ends the program. It needs a window.

.include "../include/kernal.asm"

ZERO    = 0
ONEVAL  = 1
JIFLO   = $9A   ; 17050 cycles, 1/60 s at 1,023,000 Hz
JIFHI   = $42
BARROWS = 16    ; the colors are rows 0 to 15
BARLAST = 15
SWATCH  = 20    ; columns of each color
SWEND   = 19
COLORS  = 16
FIRSTC  = 15    ; white
KEYBITS = $5F   ; a latched letter without bit 7, as a capital
LETTERC = $43

NEWX    = $40   ; where the pointer is
NEWXH   = $41
NEWY    = $42
OLDX    = $43   ; where it was
OLDXH   = $44
OLDY    = $45
COLOR   = $46
DRAWS   = $47   ; 1 during a stroke

* = $0A00
  JSR KGRAPH
  LDA #FIRSTC
  STA COLOR
  LDA #JIFLO
  STA TMRPER
  LDA #JIFHI
  STA TMRPERH
  LDA #TMRRUN
  STA TMRCTL
wipe:
  JSR KBCLS
  JSR bar
  LDA #ZERO
  STA DRAWS

frame:
  STA TMRHALT    ; sleep until the next 1/60 s
  STA TMRSTAT    ; acknowledge, or the next halt returns at once
  BRK
  LDA KEYLAT
  BEQ nokey
  LDX #ZERO
  STX KEYLAT
  AND #KEYBITS
  CMP #LETTERC
  BEQ wipe
  STX TMRCTL
  JMP KTEXT

nokey:
  LDA MOUX       ; first, as it captures the others
  STA NEWX
  LDA MOUXH
  STA NEWXH
  LDA MOUY
  STA NEWY
  LDA MOUHIT
  STA MOUHIT
  AND #MOULEFT
  BEQ held
  LDA NEWY
  CMP #BARROWS
  BCC pick
  LDA #ONEVAL
  STA DRAWS
  JSR moved
held:
  LDA DRAWS
  BEQ frame
  LDA NEWY       ; a stroke stops at the bar
  CMP #BARROWS
  BCS below
  LDA #BARROWS
  STA NEWY
below:
  LDA OLDX
  STA BITX
  LDA OLDXH
  STA BITXH
  LDA NEWX
  STA LINEX1
  LDA NEWXH
  STA LINEX1H
  LDA NEWY
  STA LINEY1
  LDY OLDY
  LDA COLOR
  JSR KLINE
  JSR moved
  LDA MOUBTN
  AND #MOULEFT
  STA DRAWS
  JMP frame

; Take the color under the pointer: count the swatches left of it.
pick:
  LDX #ZERO
  STX DRAWS
next:
  SEC
  LDA NEWX
  SBC #SWATCH
  STA NEWX
  LDA NEWXH
  SBC #ZERO
  STA NEWXH
  BCC found
  INX
  BNE next
found:
  STX COLOR
  JMP frame

moved:
  LDA NEWX
  STA OLDX
  LDA NEWXH
  STA OLDXH
  LDA NEWY
  STA OLDY
  RTS

; The sixteen colors.
bar:
  LDA #ZERO
  STA NEWX
  STA NEWXH
  TAX
swat:
  STX OLDX
  LDA NEWX
  STA BITX
  LDA NEWXH
  STA BITXH
  CLC
  LDA NEWX
  ADC #SWEND
  STA LINEX1
  LDA NEWXH
  ADC #ZERO
  STA LINEX1H
  LDA #BARLAST
  STA LINEY1
  LDY #ZERO
  TXA
  JSR KFRECT
  CLC
  LDA NEWX
  ADC #SWATCH
  STA NEWX
  BCC same
  INC NEWXH
same:
  LDX OLDX
  INX
  CPX #COLORS
  BNE swat
  RTS
