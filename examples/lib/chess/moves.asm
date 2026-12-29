; moves.asm - the moves of chess, for ../../bin/chess.c (ADR 0177, ADR 0196).
;
; unsigned char attacked(unsigned char at, unsigned char by)
; unsigned char* generate(unsigned char* to, unsigned char only)
; void make(const unsigned char* move)
; unsigned char legal(void)
; void undo(void)
; void count_up(void)
;
; attacked() says whether a piece of the side by attacks a square. generate() lists
; the moves of the side to move, without regard to what then happens to its king, and
; returns the end of the list; with only it lists captures and promotions. make() makes
; a move, legal() says whether it left its own king safe, and undo() takes it back.
; count_up() works out score anew.
;
; A move has four bytes: from, to, a flag, and how soon to look at it. A piece is its
; kind, 1 to 6, and 8 more for a black one. ply says where make() keeps what undo()
; needs.

CMPROMO = $07           ; in the flag: the kind that a pawn becomes
CMEP    = $08           ; a pawn takes en passant
CMCAST  = $10           ; the king castles
CMTWO   = $20           ; a pawn moves two squares
CMNONE  = $FF           ; no square
CMJUMP  = 9             ; in line[]: a jump of the knight away

CMPTR   = $D8           ; the end of the list
CMFROM  = $DA
CMTO    = $DB
CMFLAG  = $DC
CMCODE  = $DD           ; the piece that moves
CMSLOT  = $DE           ; its number
CMDIR   = $DF
CMLAST  = $E0           ; the last direction, and
CMSLIDE = $E1           ; whether to go on in one
CMVAL   = $E2
CMONLY  = $E4
CMSQ    = $E5
CMT     = $E6
CMBY    = $E7
CMEND   = $E8           ; one more than the last number of the side
CMSIGN  = $E9
CMKING  = $EA
CMSOON  = $F5           ; how many moves should be looked at first, and
CMHEAD  = $F6           ; where the others begin

CMSTEP:                 ; along rows and columns, diagonals, and of the knight
  .byte $01, $FF, $10, $F0
  .byte $0F, $11, $F1, $EF
  .byte $0E, $12, $1F, $21, $F2, $EE, $E1, $DF
; By kind: the first and the last direction, and whether it slides.
CMFIRST:
  .byte 0, 0, 8, 4, 0, 0, 0
CMFINAL:
  .byte 0, 0, 15, 7, 3, 7, 7
CMSLIDES:
  .byte 0, 0, 0, 1, 1, 1, 0
; By kind: where its values are.
CMVALLO:
  .byte <GV_value, <GV_value, <GV_value+128, <GV_value+256
  .byte <GV_value+384, <GV_value+512, <GV_value+640
CMVALHI:
  .byte >GV_value, >GV_value, >GV_value+128, >GV_value+256
  .byte >GV_value+384, >GV_value+512, >GV_value+640

F_attacked:
  LDY #$00
  LDA (MCSP),Y
  STA CMBY
  LDY #$02
  LDA (MCSP),Y
  JSR CMATT
CMYES:                  ; the carry is the result
  LDA #$00
  STA MCACH
  ROL A
  STA MCAC
  RTS

; Does a piece of the side CMBY attack square A? The carry says so.
CMATT:
  STA CMSQ
  LDY #$0F
CMATT1:
  LDA CMSQ
  CLC
  ADC CMSTEP,Y
  TAX
  AND #$88
  BNE CMATT2
  LDA GV_board,X
  EOR CMBY
  CMP #$02
  BEQ CMHIT
CMATT2:
  DEY
  CPY #$08
  BCS CMATT1
CMRAY:
  LDA CMSQ
  CLC
  ADC CMSTEP,Y
  TAX
  AND #$88
  BNE CMRAY9
  LDA GV_board,X
  BEQ CMRAY1
  EOR CMBY
  CMP #$06              ; a king beside it
  BEQ CMHIT
  CMP #$01
  BNE CMRAY2
  CPY #$04              ; a pawn: a white one attacks from below
  BCC CMRAY9
  LDA CMBY
  BNE CMBLACK
  CPY #$06
  BCS CMHIT
  BCC CMRAY9
CMBLACK:
  CPY #$06
  BCS CMRAY9
CMHIT:
  SEC
  RTS
CMRAY1:
  JSR CMWALK
  BCS CMRAY3
CMRAY9:
  DEY
  BPL CMRAY
  CLC
  RTS
CMRAY2:
  JSR CMALONG
  BCC CMRAY9
CMRAY3:
  RTS

; Go on from X in direction Y to the first piece. The carry says whether it is one of
; CMBY that slides this way.
CMWALK:
  TXA
  CLC
  ADC CMSTEP,Y
  TAX
  AND #$88
  BNE CMFREE
  LDA GV_board,X
  BEQ CMWALK
  EOR CMBY
CMALONG:
  CMP #$05
  BEQ CMHIT
  CPY #$04
  BCS CMDIAG
  CMP #$04
  BEQ CMHIT
CMFREE:
  CLC
  RTS
CMDIAG:
  CMP #$03
  BEQ CMHIT
  CLC
  RTS

; ---- the list ----

F_generate:
  LDY #$00
  LDA (MCSP),Y
  STA CMONLY
  LDY #$02
  LDA (MCSP),Y
  STA CMPTR
  INY
  LDA (MCSP),Y
  STA CMPTR+1
  JSR CMCHECK
  JSR CMGEN
  LDA CMPTR
  STA MCAC
  LDA CMPTR+1
  STA MCACH
  RTS

; Is the side to move in check? The answer is in check[ply], and X is ply. Behind a move
; only the piece that moved, and one that slides over the square it left, can attack.
CMCHECK:
  LDA GV_side
  TAY
  EOR #$08
  STA CMBY
  TYA
  ASL A
  TAX
  LDA GV_where,X
  STA CMKING
  LDX GV_ply
  BEQ CMCHECK1
  LDA GV_oldflag+65535,X
  BEQ CMCHECK2
  CMP #CMTWO
  BEQ CMCHECK2
CMCHECK1:
  LDA CMKING
  JSR CMATT
CMCHECK9:
  LDX GV_ply
  LDA #$00
  ROL A
  STA GV_check,X
  RTS
CMCHECK2:
  LDA GV_oldfrom+65535,X
  JSR CMLINE
  BCS CMCHECK9
  LDX GV_ply
  LDA GV_oldto+65535,X
  STA CMSQ
  TAX
  LDA GV_board,X
  AND #$07
  CMP #$02
  BEQ CMCHECK4
  CMP #$01
  BEQ CMCHECK3
  LDA CMSQ
  JSR CMLINE
  JMP CMCHECK9
CMCHECK3:               ; a pawn is one step up or down, and one to the side
  LDA CMBY
  BEQ CMCHECK5
  LDA CMSQ              ; black
  SEC
  SBC CMKING
  JMP CMCHECK6
CMCHECK5:
  LDA CMKING
  SEC
  SBC CMSQ
CMCHECK6:
  CMP #$0F
  BEQ CMCHECK9          ; with the carry
  CMP #$11
  BEQ CMCHECK9
  CLC
  BCC CMCHECK9
CMCHECK4:
  LDA CMSQ
  CLC
  ADC #$77
  SEC
  SBC CMKING
  TAX
  LDA GV_line,X
  CMP #CMJUMP
  JMP CMCHECK9

; Does a piece of CMBY attack CMKING along the line on which square A is?
CMLINE:
  CLC
  ADC #$77
  SEC
  SBC CMKING
  TAX
  LDY GV_line,X
  BEQ CMLINE1
  CPY #CMJUMP
  BCS CMLINE1
  DEY
  LDX CMKING
  JMP CMWALK
CMLINE1:
  CLC
  RTS

CMGEN:
  LDA #$00
  STA CMSOON
  LDA CMPTR
  STA CMHEAD
  LDA CMPTR+1
  STA CMHEAD+1
  LDA GV_side
  ASL A
  TAX
  CLC
  ADC #$10
  STA CMEND
CMPIECE:
  LDY GV_where,X
  JMI CMGONE
  STX CMSLOT
  STY CMFROM
  LDA GV_board,Y
  AND #$07
  STA CMCODE
  CMP #$01
  JEQ CMPAWN
  TAX
  LDA CMSLIDES,X
  STA CMSLIDE
  LDA CMFINAL,X
  STA CMLAST
  LDY CMFIRST,X
  LDA #$00
  STA CMFLAG
  LDA CMONLY
  BEQ CMWAY
  LDA CMSLIDE
  BEQ CMWAY
CMFAR:                  ; only what it can take
  LDX CMFROM
CMFAR1:
  TXA
  CLC
  ADC CMSTEP,Y
  TAX
  AND #$88
  BNE CMFAR2
  LDA GV_board,X
  BEQ CMFAR1
  STA CMT
  EOR GV_side
  AND #$08
  BEQ CMFAR2
  STX CMTO
  STY CMDIR
  LDY CMT
  JSR CMCAPT
  LDY CMDIR
CMFAR2:
  INY
  CPY CMLAST
  BCC CMFAR
  BEQ CMFAR
  JMP CMBACK
CMWAY:
  STY CMDIR
  LDA CMFROM
CMON:
  CLC
  ADC CMSTEP,Y
  TAX
  AND #$88
  BNE CMNEXT
  STX CMTO
  LDA GV_board,X
  BNE CMTAKES
  LDA CMONLY
  BNE CMON1
  JSR CMQUIET
CMON1:
  LDA CMSLIDE
  BEQ CMNEXT
  LDY CMDIR
  LDA CMTO
  JMP CMON
CMTAKES:
  TAY
  EOR GV_side
  AND #$08
  BEQ CMNEXT            ; one of its own
  JSR CMCAPT
CMNEXT:
  LDY CMDIR
  INY
  CPY CMLAST
  BCC CMWAY
  BEQ CMWAY
CMBACK:
  LDX CMSLOT
CMGONE:
  INX
  CPX CMEND
  JNE CMPIECE
  JMP CMCASTLE

CMPAWN:
  LDY #$10              ; forward
  LDA GV_side
  BEQ CMPAWN1
  LDY #$F0
CMPAWN1:
  STY CMDIR
  TYA
  CLC
  ADC CMFROM
  TAX
  LDA GV_board,X
  BNE CMPAWN3
  STX CMTO
  JSR CMLASTROW
  BEQ CMPAWN2
  LDA CMONLY
  BNE CMPAWN3
  STA CMFLAG
  JSR CMQUIET
  LDA CMFROM            ; two squares from its first row
  LDX GV_side
  BEQ CMPAWNW
  EOR #$70
CMPAWNW:
  AND #$70
  CMP #$10
  BNE CMPAWN3
  LDA CMTO
  CLC
  ADC CMDIR
  TAX
  LDA GV_board,X
  BNE CMPAWN3
  STX CMTO
  LDA #CMTWO
  STA CMFLAG
  JSR CMQUIET
  JMP CMPAWN3
CMPAWN2:
  LDY #$00
  JSR CMPROMOTE
CMPAWN3:
  LDX CMDIR             ; and to both sides
  INX
  TXA
  JSR CMSIDEWAYS
  LDX CMDIR
  DEX
  TXA
  JSR CMSIDEWAYS
  JMP CMBACK

CMSIDEWAYS:
  CLC
  ADC CMFROM
  TAX
  AND #$88
  BNE CMSIDE9
  STX CMTO
  LDA GV_board,X
  BEQ CMSIDE1
  TAY
  EOR GV_side
  AND #$08
  BEQ CMSIDE9
  JSR CMLASTROW
  BEQ CMPROMOTE
  LDA #$00
  STA CMFLAG
  JMP CMCAPT
CMSIDE1:
  CPX GV_ep
  BNE CMSIDE9
  LDA #CMEP
  STA CMFLAG
  LDY #$01
  JMP CMCAPT
CMSIDE9:
  RTS

; Z says whether CMTO is in the last row of either side.
CMLASTROW:
  LDA CMTO
  AND #$70
  BEQ CMLAST1
  CMP #$70
CMLAST1:
  RTS

; A pawn that becomes each of four pieces. Y is the piece it takes, or 0.
CMPROMOTE:
  STY CMT
  LDA #$05
  STA CMFLAG
CMPROM1:
  LDA CMT               ; a queen is looked at first
  AND #$07
  ASL A
  ASL A
  ASL A
  ADC CMFLAG
  LDY CMFLAG
  CPY #$05
  BNE CMPROM2
  ADC #$47              ; with the carry 72
CMPROM2:
  JSR CMPUSH
  DEC CMFLAG
  LDA CMFLAG
  CMP #$02
  BCS CMPROM1
  RTS

; The king castles, if it was not in check, and does not pass an attacked square.
; make() and legal() see to the square where it lands.
CMCASTLE:
  LDA CMONLY
  BNE CMCAST9
  LDX GV_ply
  LDA GV_check,X
  BNE CMCAST9
  LDA GV_side
  TAY
  EOR #$08
  STA CMBY
  LDA #$03              ; the rights of white
  LDX #$04
  CPY #$00
  BEQ CMCAST1
  LDA #$0C
  LDX #$74
CMCAST1:
  AND GV_rights
  BEQ CMCAST9
  STX CMFROM
  STA CMT
  LDA #CMCAST
  STA CMFLAG
  LDA CMT
  AND #$05
  BEQ CMCAST2
  LDA GV_board+1,X
  ORA GV_board+2,X
  BNE CMCAST2
  INX
  TXA
  JSR CMATT
  BCS CMCAST2
  LDX CMFROM
  INX
  INX
  STX CMTO
  JSR CMQUIET
CMCAST2:
  LDA CMT
  AND #$0A
  BEQ CMCAST9
  LDX CMFROM
  DEX
  DEX
  DEX
  LDA GV_board,X
  ORA GV_board+1,X
  ORA GV_board+2,X
  BNE CMCAST9
  INX
  INX
  TXA
  JSR CMATT
  BCS CMCAST9
  LDX CMFROM
  DEX
  DEX
  STX CMTO
  JMP CMQUIET
CMCAST9:
  RTS

; A capture: the most valuable first, by the piece worth least. Y is what it takes.
CMCAPT:
  TYA
  AND #$07
  ASL A
  ASL A
  ASL A
  CLC
  ADC #$08
  SEC
  SBC CMCODE
  BNE CMPUSH
; A move that takes nothing. One that was good beside this one comes first.
CMQUIET:
  LDX GV_ply
  LDA CMTO
  CMP GV_goodto,X
  BNE CMQUIET0
  LDA CMFROM
  CMP GV_goodfrom,X
  BNE CMQUIET0
  LDA #$01
  BNE CMPUSH
CMQUIET0:
  LDA #$00
  LDY #$03
  STA (CMPTR),Y
  DEY
  LDA CMFLAG
  STA (CMPTR),Y
  DEY
  LDA CMTO
  STA (CMPTR),Y
  DEY
  LDA CMFROM
  STA (CMPTR),Y
CMPUSH0:
  LDA CMPTR
  CLC
  ADC #$04
  STA CMPTR
  BCC CMPUSH1
  INC CMPTR+1
CMPUSH1:
  LDA CMPTR+1           ; what is behind the end of the list is lost
  CMP #>GV_moves+4095
  BCC CMPUSH2
  LDA CMPTR
  BEQ CMPUSH2
  SEC
  SBC #$04
  STA CMPTR
CMPUSH2:
  RTS

; A move to look at early goes to the others of its kind, at the start of the list, and
; the one that lay there to the end.
CMPUSH:
  PHA
  INC CMSOON
  LDY #$03
CMPUSH3:
  LDA (CMHEAD),Y
  STA (CMPTR),Y
  DEY
  BPL CMPUSH3
  LDY #$03
  PLA
  STA (CMHEAD),Y
  DEY
  LDA CMFLAG
  STA (CMHEAD),Y
  DEY
  LDA CMTO
  STA (CMHEAD),Y
  DEY
  LDA CMFROM
  STA (CMHEAD),Y
  LDA CMHEAD
  CLC
  ADC #$04
  STA CMHEAD
  BCC CMPUSH0
  INC CMHEAD+1
  BNE CMPUSH0

; ---- making a move ----

; The value of piece A on square X goes away, or comes.
CMLESS:
  STA CMT
  EOR #$08
  JMP CMMORE1
CMMORE:
  STA CMT
CMMORE1:
  AND #$08
  STA CMSIGN
  LDA CMT
  AND #$07
  TAY
  LDA CMVALLO,Y
  STA CMVAL
  LDA CMVALHI,Y
  STA CMVAL+1
  LDA CMT
  AND #$08
  BEQ CMMORE2
  TXA                   ; black sees the board from the other end
  EOR #$70
  TAY
  JMP CMMORE3
CMMORE2:
  TXA
  TAY
CMMORE3:
  LDA CMSIGN
  BNE CMMORE4
  CLC
  LDA GV_score
  ADC (CMVAL),Y
  STA GV_score
  TYA
  ORA #$08
  TAY
  LDA GV_score+1
  ADC (CMVAL),Y
  STA GV_score+1
  RTS
CMMORE4:
  SEC
  LDA GV_score
  SBC (CMVAL),Y
  STA GV_score
  TYA
  ORA #$08
  TAY
  LDA GV_score+1
  SBC (CMVAL),Y
  STA GV_score+1
  RTS

F_count_up:
  LDA #$00
  STA GV_score
  STA GV_score+1
  LDX #$77
CMCOUNT:
  TXA
  AND #$08
  BNE CMCOUNT1
  LDA GV_board,X
  BEQ CMCOUNT1
  JSR CMMORE
CMCOUNT1:
  DEX
  BPL CMCOUNT
  RTS

F_make:
  LDY #$00
  LDA (MCSP),Y
  STA CMPTR
  INY
  LDA (MCSP),Y
  STA CMPTR+1
  DEY
  LDA (CMPTR),Y
  STA CMFROM
  INY
  LDA (CMPTR),Y
  STA CMTO
  INY
  LDA (CMPTR),Y
  STA CMFLAG

CMMAKE:
  LDX GV_ply
  LDA GV_score
  STA GV_oldlow,X
  LDA GV_score+1
  STA GV_oldhigh,X
  LDA GV_rights
  STA GV_oldrights,X
  LDA GV_ep
  STA GV_oldep,X
  LDA GV_quiet
  STA GV_oldquiet,X
  LDA CMFROM
  STA GV_oldfrom,X
  LDA CMFLAG
  STA GV_oldflag,X
  LDA CMTO
  STA GV_oldto,X
  INC GV_quiet
  LDY CMFLAG
  CPY #CMEP
  BNE CMMAKE1
  EOR #$10              ; the pawn beside it: row 5 for 6, and 4 for 3
CMMAKE1:
  TAY
  LDA GV_board,Y
  STA GV_taken,X
  BEQ CMMAKE2
  LDA GV_board+8,Y
  STA GV_takenslot,X
  TAX
  LDA #CMNONE
  STA GV_where,X
  LDA GV_board,Y
  PHA
  TYA
  TAX
  LDA #$00
  STA GV_board,X
  STA GV_quiet
  PLA
  JSR CMLESS
CMMAKE2:
  LDX CMFROM
  LDA GV_board,X
  STA CMCODE
  JSR CMLESS
  JSR CMCARRY
  LDA CMCODE
  AND #$07
  CMP #$01
  BNE CMMAKE4
  LDA #$00
  STA GV_quiet
  LDA CMFLAG
  AND #CMPROMO
  BEQ CMMAKE4
  ORA GV_side
  STA CMCODE
  LDX CMTO
  STA GV_board,X
CMMAKE4:
  LDX CMTO
  LDA CMCODE
  JSR CMMORE
  LDA CMFLAG
  CMP #CMCAST
  BNE CMMAKE5
  JSR CMROOK
  LDX CMFROM
  LDA GV_board,X
  STA CMCODE
  JSR CMLESS
  JSR CMCARRY
  LDX CMTO
  LDA CMCODE
  JSR CMMORE
  LDX GV_ply            ; back to the move of the king
  LDA GV_oldto,X
  STA CMTO
  LDA GV_oldfrom,X
  STA CMFROM
CMMAKE5:
  LDA GV_rights
  BEQ CMMAKE6
  LDX CMFROM
  AND GV_keeps,X
  LDX CMTO
  AND GV_keeps,X
  STA GV_rights
CMMAKE6:
  LDY #CMNONE
  LDA CMFLAG
  CMP #CMTWO
  BNE CMMAKE8
  LDA GV_side           ; en passant only if a pawn stands there for it
  EOR #$09
  STA CMT
  LDX CMTO
  INX
  TXA
  AND #$88
  BNE CMMAKE7
  LDA GV_board,X
  CMP CMT
  BEQ CMMAKE9
CMMAKE7:
  DEX
  DEX
  TXA
  AND #$88
  BNE CMMAKE8
  LDA GV_board,X
  CMP CMT
  BNE CMMAKE8
CMMAKE9:
  LDA CMFROM
  CLC
  ADC CMTO
  LSR A
  TAY
CMMAKE8:
  STY GV_ep
  LDA GV_side
  EOR #$08
  STA GV_side
  INC GV_ply
  RTS

; Carry what is on CMFROM to CMTO, with its number.
CMCARRY:
  LDX CMFROM
  LDY GV_board+8,X
  LDA GV_board,X
  PHA
  LDA #$00
  STA GV_board,X
  LDX CMTO
  PLA
  STA GV_board,X
  TYA
  STA GV_board+8,X
  TXA
  STA GV_where,Y
  RTS

; CMFROM and CMTO of the rook, when the king castles to CMTO.
CMROOK:
  LDX CMTO
  TXA
  AND #$04
  BEQ CMROOK1
  INX                   ; from h to f
  STX CMFROM
  DEX
  DEX
  STX CMTO
  RTS
CMROOK1:
  INX                   ; from a to d
  STX CMTO
  DEX
  DEX
  DEX
  STX CMFROM
  RTS

F_undo:
CMUNDO:
  DEC GV_ply
  LDA GV_side
  EOR #$08
  STA GV_side
  LDX GV_ply
  LDA GV_oldlow,X
  STA GV_score
  LDA GV_oldhigh,X
  STA GV_score+1
  LDA GV_oldrights,X
  STA GV_rights
  LDA GV_oldep,X
  STA GV_ep
  LDA GV_oldquiet,X
  STA GV_quiet
  LDA GV_oldflag,X
  STA CMFLAG
  LDA GV_oldto,X
  STA CMTO
  LDA CMFLAG
  CMP #CMCAST
  BNE CMUNDO1
  JSR CMROOK
  LDA CMFROM            ; the rook goes the other way
  LDY CMTO
  STA CMTO
  STY CMFROM
  JSR CMCARRY
  LDX GV_ply
CMUNDO1:
  LDA GV_oldto,X
  STA CMFROM
  LDA GV_oldfrom,X
  STA CMTO
  JSR CMCARRY
  LDA CMFLAG
  AND #CMPROMO
  BEQ CMUNDO2
  LDA GV_side
  ORA #$01
  STA GV_board,X
CMUNDO2:
  LDX GV_ply
  LDA GV_taken,X
  BEQ CMUNDO4
  LDA GV_oldto,X
  LDY CMFLAG
  CPY #CMEP
  BNE CMUNDO3
  EOR #$10
CMUNDO3:
  TAY
  LDA GV_taken,X
  STA GV_board,Y
  LDA GV_takenslot,X
  STA GV_board+8,Y
  TAX
  TYA
  STA GV_where,X
CMUNDO4:
  RTS

F_legal:
  JSR CMSAFE
  LDA #$00
  STA MCACH
  ROL A
  EOR #$01
  STA MCAC
  RTS

; Did the last move leave its own king attacked? The carry says so. If the king was not
; attacked before, only a slide over the square that was left can have come.
CMSAFE:
  LDA GV_side
  STA CMBY
  EOR #$08
  ASL A
  TAX
  LDA GV_where,X
  STA CMKING
  LDX GV_ply
  LDY GV_check+65535,X
  BNE CMSAFE1
  CMP GV_oldto+65535,X
  BEQ CMSAFE1
  LDA GV_oldflag+65535,X
  CMP #CMEP
  BEQ CMSAFE1
  LDA GV_oldfrom+65535,X
  JMP CMLINE
CMSAFE1:
  LDA CMKING
  JMP CMATT
