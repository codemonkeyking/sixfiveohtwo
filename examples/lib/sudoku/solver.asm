; solver.asm - the inner loops of solver.h (ADR 0177, ADR 0200).
;
; unsigned char start(const unsigned char* from)  begin with 81 digits
; void place(unsigned char at, unsigned char d)   set a digit
; void sweep(void)                                set all that singles and only places give
; void find_places(void)                          where each digit can go in each house
; unsigned char fewest(void)                      the open cell with the fewest candidates
; unsigned char point(void)                       look for a pointing pair,
; unsigned char group(unsigned char size)         a pair or triple,
; unsigned char wing(void)                        and an X-wing; 1 if there is one
;
; A cell is an index into digit, low and high; a house begins at a multiple of 9 in
; houses. The candidates 1 to 8 are bits of low, and 9 is bit 0 of high.

SLAT    = $D8           ; the cell that got a digit
SLMASK  = $D9           ; the candidates that stay
SLCOUNT = $DA
SLHOUSE = $DB           ; where a house begins
SLDONE  = $DC           ; a digit was set in this pass
SLONCE  = $DD           ; candidates that a house has, 1 to 8 and 9
SLONCE9 = $DE
SLTWICE = $DF           ; and those that it has more than once
SLTWICE9 = $E0
SLNEXT  = $E1           ; the next cell of a house
SLTEMP  = $E2
SLBIT   = $E3           ; the bit of a cell in its house,
SLLEAST = $E5
SLD     = $E6           ; a digit from 0
SLN     = $E7           ; which house of the order
SLSIZE  = $E8           ; of a group
SLI     = $E9           ; its members, as indices of the sets
SLJ     = $EA
SLL     = $EB
SLTWO   = $EC           ; the union of two sets, low and high
SLTWO9  = $ED
SLALL   = $EE           ; and of all
SLALL9  = $EF
SLSETS  = $F0           ; sets that are not empty
SLLAST  = $F1
SLFROM  = $F2           ; and $F3

SLHOLE:                 ; all bits but that of a digit
  .byte 0, $FE, $FD, $FB, $F7, $EF, $DF, $BF, $7F

F_start:
  LDY #$00
  STY GV_broken
  LDA (MCSP),Y
  STA SLFROM
  INY
  LDA (MCSP),Y
  STA SLFROM+1
  LDX #80
SLBEGIN:
  LDA #$00
  STA GV_digit,X
  LDA #$FF
  STA GV_low,X
  LDA #$01
  STA GV_high,X
  DEX
  BPL SLBEGIN
  LDA #81
  STA GV_open
  LDY #80
SLBEGIN1:
  LDA (SLFROM),Y
  BEQ SLBEGIN3
  STY SLAT
  TAX
  LDA SLHOLE,X
  EOR #$FF
  AND GV_low,Y
  CPX #$09
  BNE SLBEGIN2
  LDA GV_high,Y
SLBEGIN2:
  CMP #$00
  BEQ SLTWICE1          ; a house has it already
  TXA
  LDX SLAT
  JSR SLPLACE
  LDY SLAT
SLBEGIN3:
  DEY
  BPL SLBEGIN1
  LDA #$01
  BNE SLBEGIN4
SLTWICE1:
  LDA #$00
SLBEGIN4:
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

F_place:
  LDY #$02
  LDA (MCSP),Y
  TAX
  LDY #$00
  LDA (MCSP),Y

; Set digit A in cell X. X and Y are lost, and SLAT is the cell.
SLPLACE:
  STX SLAT
  STA GV_digit,X
  TAY
  LDA #$00
  STA GV_low,X
  STA GV_high,X
  DEC GV_open
  CPY #$09
  BEQ SLNINE
  LDA SLHOLE,Y
  STA SLMASK
  LDY GV_inrow,X
  JSR SLCLEAR
  LDX SLAT
  LDY GV_incolumn,X
  JSR SLCLEAR
  LDX SLAT
  LDY GV_inbox,X
SLCLEAR:
  LDA #$09
  STA SLCOUNT
SLCLEAR1:
  LDX GV_houses,Y
  LDA GV_low,X
  AND SLMASK
  STA GV_low,X
  INY
  DEC SLCOUNT
  BNE SLCLEAR1
  RTS
SLNINE:
  LDY GV_inrow,X
  JSR SLCLEAR9
  LDX SLAT
  LDY GV_incolumn,X
  JSR SLCLEAR9
  LDX SLAT
  LDY GV_inbox,X
SLCLEAR9:
  LDA #$09
  STA SLCOUNT
SLNINE1:
  LDX GV_houses,Y
  LDA #$00
  STA GV_high,X
  INY
  DEC SLCOUNT
  BNE SLNINE1
  RTS

; The digit of the lowest bit of A, which is not 0.
SLNAME:
  LDY #$00
SLNAME1:
  INY
  LSR A
  BCC SLNAME1
  TYA
  RTS

SLBROKEN:
  LDA #$01
  STA GV_broken
  RTS

F_sweep:
  LDA GV_open
  BNE SLPASS
  RTS
SLPASS:
  LDA #$00
  STA SLDONE
  LDX #80
SLONE:
  LDA GV_digit,X
  BNE SLONE3
  LDA GV_high,X
  BNE SLONE1
  LDA GV_low,X
  BEQ SLBROKEN
  STA SLTEMP
  SEC
  SBC #$01
  AND SLTEMP
  BNE SLONE3            ; it has two or more
  LDA SLTEMP
  JSR SLNAME
  JMP SLONE2
SLONE1:
  LDA GV_low,X
  BNE SLONE3
  LDA #$09
SLONE2:
  JSR SLPLACE
  LDX SLAT
  INC SLDONE
SLONE3:
  DEX
  BPL SLONE
  LDA SLDONE
  BNE F_sweep           ; as long as there are single candidates, that is quicker
  LDY #$00
SLEACH:
  STY SLHOUSE
  LDA #$00
  STA SLONCE
  STA SLONCE9
  STA SLTWICE
  STA SLTWICE9
  LDA #$09
  STA SLCOUNT
SLSUM:
  LDX GV_houses,Y
  LDA GV_digit,X
  BNE SLSUM1
  LDA GV_low,X
  AND SLONCE
  ORA SLTWICE
  STA SLTWICE
  LDA GV_low,X
  ORA SLONCE
  STA SLONCE
  LDA GV_high,X
  AND SLONCE9
  ORA SLTWICE9
  STA SLTWICE9
  LDA GV_high,X
  ORA SLONCE9
  STA SLONCE9
SLSUM1:
  INY
  DEC SLCOUNT
  BNE SLSUM
  LDA SLTWICE
  EOR #$FF
  AND SLONCE
  STA SLONCE            ; what has only one place
  LDA SLTWICE9
  EOR #$FF
  AND SLONCE9
  STA SLONCE9
  ORA SLONCE
  BEQ SLEACH1
  JSR SLSET
SLEACH1:
  LDA SLHOUSE
  CLC
  ADC #$09
  TAY
  CPY #243
  BNE SLEACH
  LDA SLDONE
  BEQ SLEND
  JMP F_sweep
SLEND:
  RTS

; Set the digits of SLONCE where they can go in the house.
SLSET:
  LDY SLHOUSE
  LDA #$09
  STA SLTEMP
SLSET1:
  STY SLNEXT
  LDX GV_houses,Y
  LDA GV_low,X
  AND SLONCE
  BEQ SLSET2
  JSR SLNAME
  JMP SLSET3
SLSET2:
  LDA GV_high,X
  AND SLONCE9
  BEQ SLSET4
  LDA #$09
SLSET3:
  JSR SLPLACE
  INC SLDONE
SLSET4:
  LDY SLNEXT
  INY
  DEC SLTEMP
  BNE SLSET1
  RTS

F_find_places:
  LDX #$00
  TXA
SLWIPE:
  STA GV_wherelow,X
  STA GV_wherehigh,X
  INX
  CPX #243
  BNE SLWIPE
  LDX #$00
  STA SLHOUSE
SLWORDS:
  LDA #$01
  STA SLBIT
SLCELL:                 ; X is the cell of the house, SLHOUSE the place of its digit 1
  STX SLNEXT
  LDY GV_houses,X
  LDX GV_high,Y
  LDA GV_low,Y
  STA SLTEMP
  LDY SLHOUSE
  CPX #$00
  BEQ SLCELL1
  LDA GV_wherelow+8,Y
  ORA SLBIT
  STA GV_wherelow+8,Y
SLCELL1:
  LSR SLTEMP
  BCC SLSKIP
  LDA GV_wherelow,Y
  ORA SLBIT
  STA GV_wherelow,Y
SLSKIP:
  INY
  LDA SLTEMP
  BNE SLCELL1
  LDX SLNEXT
  INX
  ASL SLBIT
  BNE SLCELL            ; eight cells are in the low bytes,
  STX SLNEXT
  LDY GV_houses,X       ; and the ninth in the high ones
  LDX GV_high,Y
  LDA GV_low,Y
  LDY SLHOUSE
  STA SLTEMP
  TXA
  STA GV_wherehigh+8,Y
SLLAST1:
  LSR SLTEMP
  LDA #$00
  ROL A
  STA GV_wherehigh,Y
  INY
  LDA SLTEMP
  BNE SLLAST1
  LDX SLNEXT
  INX
  STX SLHOUSE
  CPX #243
  BNE SLWORDS
  RTS

F_fewest:
  LDA #$0A
  STA SLLEAST
  LDA #$FF
  STA SLAT
  LDX #$00
SLFEW:
  LDA GV_digit,X
  BNE SLFEW1
  LDY GV_low,X
  LDA GV_bits,Y
  CLC
  ADC GV_high,X
  CMP SLLEAST
  BCS SLFEW1
  STA SLLEAST
  STX SLAT
SLFEW1:
  INX
  CPX #81
  BNE SLFEW
  LDA SLLEAST
  BNE SLFEW2
  INC GV_broken
SLFEW2:
  LDA SLAT
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

; ---- pointing pairs, groups and X-wings ----

SLNINES:                ; where each house begins
  .byte 0, 9, 18, 27, 36, 45, 54, 63, 72, 81, 90, 99, 108, 117
  .byte 126, 135, 144, 153, 162, 171, 180, 189, 198, 207, 216, 225, 234
SLBOXES:                ; the first box that a line goes through,
  .byte 18, 18, 18, 21, 21, 21, 24, 24, 24, 18, 18, 18, 19, 19, 19, 20, 20, 20
  .byte 0, 0, 0, 3, 3, 3, 6, 6, 6               ; the first row of a box,
  .byte 9, 12, 15, 9, 12, 15, 9, 12, 15         ; and its first column

F_point:
  LDX #$00
SLPOINT:
  STX SLN
  LDY GV_order,X
  STY GV_step_house
  LDX SLNINES,Y
  LDA #$00
  STA SLD
SLPT1:
  LDA GV_wherelow,X
  LDY GV_wherehigh,X
  BNE SLPT3
  CMP #$00
  BEQ SLPT9             ; the digit is set
  AND #$F8
  BEQ SLIN0
  LDA GV_wherelow,X
  AND #$C7
  BEQ SLIN1
SLPT3:
  LDA GV_wherelow,X
  AND #$3F
  BEQ SLIN2
  LDA GV_step_house     ; a box has columns too
  CMP #18
  BCC SLPT9
  CPY #$00
  BNE SLPT4
  LDA GV_wherelow,X
  AND #$B6
  BEQ SLDOWN0
  LDA GV_wherelow,X
  AND #$6D
  BEQ SLDOWN1
SLPT4:
  LDA GV_wherelow,X
  AND #$DB
  BEQ SLDOWN2
SLPT9:
  INX
  INC SLD
  LDA SLD
  CMP #$09
  BNE SLPT1
  LDX SLN
  INX
  CPX #27
  BNE SLPOINT
SLNO:
  LDA #$00
  BEQ SLSAY
SLYES:
  LDA #$01
SLSAY:
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

SLIN0:
  LDA #$00
  BEQ SLIN
SLIN1:
  LDA #$01
  BNE SLIN
SLIN2:
  LDA #$02
SLIN:                   ; third A of a line, or row A of a box
  STA SLTEMP
  LDY GV_step_house
  CPY #18
  BCS SLIN4
  CPY #$09
  BCC SLIN4
  ASL A                 ; a column's boxes are three apart
  ADC SLTEMP
SLIN4:
  CLC
  ADC SLBOXES,Y
  JMP SLOTHER
SLDOWN0:
  LDA #$00
  BEQ SLDOWN
SLDOWN1:
  LDA #$01
  BNE SLDOWN
SLDOWN2:
  LDA #$02
SLDOWN:
  LDY GV_step_house
  CLC
  ADC SLBOXES+9,Y
SLOTHER:                ; does house A have more places for the digit?
  STA GV_step_other
  STX SLNEXT
  LDY GV_wherelow,X
  LDA GV_bits,Y
  CLC
  ADC GV_wherehigh,X
  STA SLLEAST
  LDY GV_step_other
  LDA SLNINES,Y
  CLC
  ADC SLD
  TAX
  LDY GV_wherelow,X
  LDA GV_bits,Y
  CLC
  ADC GV_wherehigh,X
  LDX SLNEXT
  CMP SLLEAST
  BEQ SLPT9
  LDA SLD
  STA GV_found
  JMP SLYES

; The nine sets of a house: the candidates of its cells, or the places of its digits.
; SLMEMBER lists those with at most SLSIZE bits. A group is SLSIZE of them whose union
; has SLSIZE bits, and it helps when another set has one of these bits.
SLLOW:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0
SLHIGH:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0
SLMEMBER:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0

F_group:
  LDY #$00
  LDA (MCSP),Y
  STA SLSIZE
  LDX #$00
SLGROUP:
  STX SLN
  LDY GV_order,X
  STY GV_step_house
  LDX SLNINES,Y
  LDY #$00
  STY SLCOUNT
  STY SLSETS
SLGET:
  STX SLNEXT
  LDA GV_step_hidden
  BEQ SLGET1
  LDA GV_wherelow,X
  STA SLLOW,Y
  LDA GV_wherehigh,X
  JMP SLGET2
SLGET1:
  LDA GV_houses,X
  TAX
  LDA GV_low,X
  STA SLLOW,Y
  LDA GV_high,X
SLGET2:
  STA SLHIGH,Y
  LDX SLLOW,Y
  CLC
  ADC GV_bits,X
  BEQ SLGET3
  INC SLSETS
  CMP SLSIZE
  BEQ SLGET4
  BCS SLGET3
SLGET4:
  LDX SLCOUNT
  TYA
  STA SLMEMBER,X
  INC SLCOUNT
SLGET3:
  LDX SLNEXT
  INX
  INY
  CPY #$09
  BNE SLGET
  LDA SLSIZE
  CMP SLSETS
  BCS SLGROUP9          ; there are no others to lose anything
  LDA SLCOUNT
  CMP SLSIZE
  BCC SLGROUP9
  LDA #$00
  STA SLI
  JSR SLPAIRS
  BCS SLFOUND
SLGROUP9:
  LDX SLN
  INX
  CPX #27
  BNE SLGROUP
  JMP SLNO
SLFOUND:
  LDA SLALL
  STA GV_group_all
  LDA SLALL9
  STA GV_group_all+1
  JMP SLYES

; Try all groups of the members. The carry says whether one helps.
SLPAIRS:
  LDX SLI
  INX
  CPX SLCOUNT
  BCC SLPAIRS1
  CLC
  RTS
SLPAIRS1:
  STX SLJ
SLPAIR:
  LDX SLI
  LDY SLMEMBER,X
  LDX SLJ
  LDA SLMEMBER,X
  TAX
  LDA SLLOW,X
  ORA SLLOW,Y
  STA SLTWO
  STA SLALL
  LDA SLHIGH,X
  ORA SLHIGH,Y
  STA SLTWO9
  STA SLALL9
  LDY SLTWO
  CLC
  ADC GV_bits,Y
  CMP SLSIZE
  BEQ SLPAIR1
  BCS SLPAIR9
SLPAIR1:
  LDA SLSIZE
  CMP #$02
  BNE SLTHIRD
  LDA #$FF
  STA SLL
  JSR SLHELPS
  BCS SLPAIR8
SLPAIR9:
  LDX SLJ
  INX
  STX SLJ
  CPX SLCOUNT
  BCC SLPAIR
  INC SLI
  BNE SLPAIRS
SLPAIR8:
  RTS
SLTHIRD:
  LDX SLJ
SLTHIRD1:
  INX
  CPX SLCOUNT
  BCS SLPAIR9
  STX SLL
  LDA SLMEMBER,X
  TAX
  LDA SLLOW,X
  ORA SLTWO
  STA SLALL
  LDA SLHIGH,X
  ORA SLTWO9
  STA SLALL9
  LDY SLALL
  CLC
  ADC GV_bits,Y
  CMP #$03
  BNE SLTHIRD2
  JSR SLHELPS
  BCS SLPAIR8
SLTHIRD2:
  LDX SLL
  BNE SLTHIRD1

; Does a set outside of the group have one of its bits? Then the group is noted.
SLHELPS:
  LDA #$00
  STA GV_group_these
  STA GV_group_these+1
  LDX SLI
  JSR SLNOTE
  LDX SLJ
  JSR SLNOTE
  LDX SLL
  BMI SLHELPS1
  JSR SLNOTE
SLHELPS1:
  LDY #$08
SLHELPS2:
  LDA SLLOW,Y
  AND SLALL
  BNE SLHELPS3
  LDA SLHIGH,Y
  AND SLALL9
  BEQ SLHELPS4
SLHELPS3:
  TYA                   ; it has one: is it of the group?
  LDX SLI
  CMP SLMEMBER,X
  BEQ SLHELPS4
  LDX SLJ
  CMP SLMEMBER,X
  BEQ SLHELPS4
  LDX SLL
  BMI SLHELPS5
  CMP SLMEMBER,X
  BNE SLHELPS5
SLHELPS4:
  DEY
  BPL SLHELPS2
  CLC
  RTS
SLHELPS5:
  SEC
  RTS

; Add the bit of member X to those of the group.
SLNOTE:
  LDY SLMEMBER,X
  CPY #$08
  BNE SLNOTE1
  INC GV_group_these+1
  RTS
SLNOTE1:
  LDA SLBITS,Y
  ORA GV_group_these
  STA GV_group_these
  RTS
SLBITS:
  .byte 1, 2, 4, 8, 16, 32, 64, 128

F_wing:
  LDA #$00
  STA SLHOUSE           ; 0 for rows, 81 for columns
SLWING:
  LDA #$00
  STA SLD
SLWING1:
  LDA SLHOUSE
  CLC
  ADC SLD
  TAX
  CLC
  ADC #72
  STA SLLAST            ; the digit in the last line
SLWING2:
  LDY GV_wherelow,X
  LDA GV_bits,Y
  CLC
  ADC GV_wherehigh,X
  CMP #$02
  BNE SLWING4
  TXA
  TAY
SLWING3:                ; another line with the same places
  CPY SLLAST
  BEQ SLWING4
  TYA
  CLC
  ADC #$09
  TAY
  LDA GV_wherelow,X
  CMP GV_wherelow,Y
  BNE SLWING3
  LDA GV_wherehigh,X
  CMP GV_wherehigh,Y
  BNE SLWING3
  STX SLI
  STY SLJ
  JSR SLCROSS
  BCS SLWING5
  LDX SLI
  LDY SLJ
  JMP SLWING3
SLWING4:
  TXA
  CLC
  ADC #$09
  TAX
  CPX SLLAST
  BNE SLWING2
  INC SLD
  LDA SLD
  CMP #$09
  BNE SLWING1
  LDA SLHOUSE
  BNE SLWING6
  LDA #81
  STA SLHOUSE
  BNE SLWING
SLWING6:
  JMP SLNO
SLWING5:
  LDA SLI
  JSR SLLINE
  STX GV_step_house
  LDA SLJ
  JSR SLLINE
  STX GV_step_other
  LDA SLD
  STA GV_found
  JMP SLYES

; The house X that index A of where is in.
SLLINE:
  LDX #$FF
  SEC
SLLINE1:
  INX
  SBC #$09
  BCS SLLINE1
  RTS

; Has one of the two lines across more than two places for the digit? The carry says so.
SLCROSS:
  LDA GV_wherelow,X
  STA SLONCE
  LDA GV_wherehigh,X
  STA SLONCE9
  LDA #81
  SEC
  SBC SLHOUSE
  CLC
  ADC SLD
  TAX
SLCROSS1:
  LSR SLONCE9
  ROR SLONCE
  BCC SLCROSS2
  LDY GV_wherelow,X
  LDA GV_bits,Y
  CLC
  ADC GV_wherehigh,X
  CMP #$03
  BCS SLCROSS3
SLCROSS2:
  TXA
  CLC
  ADC #$09
  TAX
  LDA SLONCE
  ORA SLONCE9
  BNE SLCROSS1
  CLC
SLCROSS3:
  RTS
