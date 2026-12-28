; search.asm - the ways from a railroad's track, for ../../bin/rails.c (ADR 0177).
;
; unsigned char search(unsigned char kind, unsigned start, unsigned goal)
;
; Finds the ways from all that the railroad has, or from one milepost, until the
; one to goal is known. Returns what it costs, or FAR. The mileposts with the
; least cost are done before those that cost more. It leaves the costs in cost[]
; and the directions in from[]. kind is at MCSP+4, start at MCSP+2, goal at MCSP.
;
; While it looks, open[] has 1 + the cost of the best way so far, 255 where none
; leads yet, and 0 once the cost is known.

RSPOSTS = 608           ; as in rails.c: two pages and
RSREST  = 96            ; this many mileposts more
RSROW   = 33            ; a row and one: what the pointers are before a milepost
; GV_name+65503 below is RSROW before the name: a sum has 16 bits.
RSRUN   = 1             ; TO_RUN
RSJOIN  = 2             ; TO_JOIN
RSCITY  = 3             ; CITYFEE

RSOPEN  = $D8           ; pointers to open[], toll[], from[] and cost[], RSROW before
RSTOLL  = $DA           ; the milepost
RSFROM  = $DC
RSCOST  = $DE
RSTRACK = $E0           ; to its track in one direction
RSN     = $E2           ; the milepost
RSGOAL  = $E4
RSWAIT  = $E6           ; mileposts with a way whose cost is not known
RSLEVEL = $E8           ; 1 + the cost that is looked at
RSHOW   = $E9           ; kind
RSBACK  = $EA           ; a way led back to before the place of the search
RSHERE  = $EB           ; the toll of the milepost
RSWAY   = $EC           ; index of the neighbor in RSOFF
RSEND   = $ED           ; and where the neighbors of this row end
RSVALUE = $EE

F_search:
  LDY #$00
  STY RSBACK
  STY RSWAIT
  STY RSWAIT+1
  LDA (MCSP),Y
  STA RSGOAL
  INY
  LDA (MCSP),Y
  STA RSGOAL+1
  INY
  LDA (MCSP),Y
  STA RSN
  INY
  LDA (MCSP),Y
  STA RSN+1
  INY
  LDA (MCSP),Y
  STA RSHOW
  LDA #$FF
  LDX #$00
RSCLEAR:
  STA GV_open,X
  STA GV_open+256,X
  STA GV_open+352,X
  STA GV_cost,X
  STA GV_cost+256,X
  STA GV_cost+352,X
  INX
  BNE RSCLEAR
  LDA RSN
  ORA RSN+1
  BEQ RSOWN
  LDA #<GV_open
  CLC
  ADC RSN
  STA RSOPEN
  LDA #>GV_open
  ADC RSN+1
  STA RSOPEN+1
  LDY #$00
  LDA #$01
  STA (RSOPEN),Y
  STA RSWAIT
  BNE RSSTART
; All mileposts of the railroad are the start.
RSOWN:
  LDY #$01
RSOWN0:
  LDA GV_net,X
  AND GV_bit
  BEQ RSOWN1
  TYA
  STA GV_open,X
  JSR RSMORE
RSOWN1:
  LDA GV_net+256,X
  AND GV_bit
  BEQ RSOWN2
  TYA
  STA GV_open+256,X
  JSR RSMORE
RSOWN2:
  CPX #RSREST
  BCS RSOWN3
  LDA GV_net+512,X
  AND GV_bit
  BEQ RSOWN3
  TYA
  STA GV_open+512,X
  JSR RSMORE
RSOWN3:
  INX
  BNE RSOWN0
RSSTART:
  LDA #$01
  STA RSLEVEL
; Look for the mileposts of the level, a page at a time. RSFOUND comes back to
; the page it was in, with X at the milepost.
RSLOOK:
  LDX #$00
  LDA RSLEVEL
RSPAGE0:
  CMP GV_open,X
  BEQ RSHIT0
RSNEXT0:
  INX
  BNE RSPAGE0
RSPAGE1:
  CMP GV_open+256,X
  BEQ RSHIT1
RSNEXT1:
  INX
  BNE RSPAGE1
RSPAGE2:
  CMP GV_open+512,X
  BEQ RSHIT2
RSNEXT2:
  INX
  CPX #RSREST
  BNE RSPAGE2
  LDY #$00
  LDA RSBACK
  STY RSBACK
  BNE RSLOOK
  INC RSLEVEL
  BNE RSLOOK
RSHIT0:
  LDA #$00
  STA GV_open,X
  JSR RSFOUND
  JMP RSNEXT0
RSHIT1:
  LDA #$00
  STA GV_open+256,X
  LDA #$01
  JSR RSFOUND
  JMP RSNEXT1
RSHIT2:
  LDA #$00
  STA GV_open+512,X
  LDA #$02
  JSR RSFOUND
  JMP RSNEXT2

RSMORE:
  INC RSWAIT
  BNE RSMORE1
  INC RSWAIT+1
RSMORE1:
  RTS

; The cost of milepost X of page A is known. Look at its neighbors, and come back
; with the level in A.
RSFOUND:
  STX RSN
  STA RSN+1
  CLC
  LDA #<GV_cost+65503
  ADC RSN
  STA RSCOST
  LDA #>GV_cost+65503
  ADC RSN+1
  STA RSCOST+1
  LDX RSLEVEL
  DEX
  TXA
  LDY #RSROW
  STA (RSCOST),Y
  LDA RSN
  CMP RSGOAL
  BNE RSGOON
  LDA RSN+1
  CMP RSGOAL+1
  BNE RSGOON
  TXA                   ; it is the goal
RSDONE:
  STA MCAC
  LDA #$00
  STA MCACH
  PLA                   ; the call of RSFOUND
  PLA
  RTS
RSGOON:
  LDA RSWAIT
  BNE RSGOON1
  DEC RSWAIT+1
RSGOON1:
  DEC RSWAIT
  CLC
  LDA #<GV_open+65503
  ADC RSN
  STA RSOPEN
  LDA #>GV_open+65503
  ADC RSN+1
  STA RSOPEN+1
  CLC
  LDA #<GV_from+65503
  ADC RSN
  STA RSFROM
  LDA #>GV_from+65503
  ADC RSN+1
  STA RSFROM+1
  CLC
  LDA #<GV_toll+65503
  ADC RSN
  STA RSTOLL
  LDA #>GV_toll+65503
  ADC RSN+1
  STA RSTOLL+1
  LDA (RSTOLL),Y
  STA RSHERE
  LDX #$00              ; a row that is moved to the right
  LDA RSN
  AND #$20
  BEQ RSROWOK
  LDX #$06
RSROWOK:
  TXA
  CLC
  ADC #$06
  STA RSEND
  LDA RSLEVEL
RSTRY:
  LDY RSOFF,X
  CMP (RSOPEN),Y
  BCC RSREACH           ; it has no way yet, or one that costs more
RSNO:
  INX
  CPX RSEND
  BNE RSTRY
  LDA RSWAIT
  ORA RSWAIT+1
  BEQ RSNONE
  LDX RSN
  LDA RSLEVEL
  RTS
RSNONE:
  LDA #$FF              ; no way leads to the goal
  BNE RSDONE

; A way may lead on to the neighbor X, whose place behind the pointers is Y.
RSREACH:
  STX RSWAY
  LDY RSDIR,X
  CLC
  LDA RSN
  ADC RSTRKLO,Y
  STA RSTRACK
  LDA RSN+1
  ADC RSTRKHI,Y
  STA RSTRACK+1
  LDY #$00
  LDA (RSTRACK),Y       ; who has the track there
  LDY RSOFF,X
  TAX
  AND GV_bit
  BNE RSOWNER
  LDA RSHOW
  CMP #RSRUN
  BEQ RSSKIP
  LDA (RSTOLL),Y
  BEQ RSSKIP            ; water
  CPX #$00
  BEQ RSPAY
  CMP #RSCITY           ; another has it, which only a city allows
  BEQ RSPAY
  LDX RSHERE
  CPX #RSCITY
  BNE RSSKIP
RSPAY:
  CLC
  ADC RSLEVEL
RSBETTER:
  CMP (RSOPEN),Y
  BCS RSSKIP
  STA RSVALUE
  LDA (RSOPEN),Y
  CMP #$FF
  BNE RSKNOWN
  JSR RSMORE
RSKNOWN:
  LDA RSVALUE
  STA (RSOPEN),Y
  LDX RSWAY
  LDA RSDIR,X
  STA (RSFROM),Y
  CPY #RSROW
  BCS RSSKIP
  LDA RSVALUE
  CMP RSLEVEL
  BNE RSSKIP
  STA RSBACK            ; it lies before the place of the search
RSSKIP:
  LDX RSWAY
  LDA RSLEVEL
  JMP RSNO
RSOWNER:
  LDA RSHOW             ; its own track costs nothing, or a step
  CMP #RSJOIN
  BEQ RSSKIP
  CLC
  ADC RSLEVEL
  JMP RSBETTER

; The neighbors in the order in which they are tried: their places behind the
; pointers, in the two kinds of rows, and their directions.
RSOFF:
  .byte 34, 32, 66, 65, 1, 2
  .byte 34, 32, 65, 64, 0, 1
RSDIR:
  .byte 0, 3, 1, 2, 4, 5
  .byte 0, 3, 1, 2, 4, 5
; The track of a direction, all mileposts together.
RSTRKLO:
  .byte <GV_track, <GV_track+608, <GV_track+1216, <GV_track+1824, <GV_track+2432, <GV_track+3040
RSTRKHI:
  .byte >GV_track, >GV_track+608, >GV_track+1216, >GV_track+1824, >GV_track+2432, >GV_track+3040
