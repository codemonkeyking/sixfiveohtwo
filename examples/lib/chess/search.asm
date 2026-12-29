; search.asm - the search of ../../bin/chess.c (ADR 0177, ADR 0196). It needs moves.asm.
;
; int search(int low, int high, unsigned char depth)
;
; The value of the position for the side to move, a pawn being 100: of the best line of
; depth moves, and then of captures until none is worth it. Only values between low and
; high are exact. When stop is set it ends at once, and the value means nothing.
;
; Each ply has its variables in arrays, because the stack of the 6502 has 256 bytes. The
; moves of a ply lie in moves[] behind those of the one before, from first[] on.

CSVALUE = $EB           ; what a position is worth
CSNEXT  = $ED           ; a move
CSBEST  = $EF           ; the one to look at next, and
CSSOON  = $F1           ; how soon it wanted to be looked at
CSEND   = $F2
CSTICK  = $F4           ; the tick of the last pulse

CSDEEP  = 24            ; the last ply
CSQUIET = 8             ; plies of captures

; What a capture can bring at most: a piece, and two pawns more for its place.
CSGAINLO:
  .byte 0, <330, <540, <560, <740, <1130, 0
CSGAINHI:
  .byte 0, >330, >540, >560, >740, >1130, 0

F_search:
  LDX GV_ply
  LDY #$00
  LDA (MCSP),Y
  STA GV_left,X
  INY
  INY
  LDA (MCSP),Y
  STA GV_highlo,X
  INY
  LDA (MCSP),Y
  STA GV_highhi,X
  INY
  LDA (MCSP),Y
  STA GV_lowlo,X
  INY
  LDA (MCSP),Y
  STA GV_lowhi,X
  LDA #$00
  STA GV_calm,X
  JSR CSNODE
  LDA CSVALUE
  STA MCAC
  LDA CSVALUE+1
  STA MCACH
  RTS

CSNODE:
  LDA $0894             ; TMRCNT
  SEC
  SBC CSTICK
  CMP #$08
  BCC CSNODE1
  LDA $0894
  STA CSTICK
  LDA #$00              ; no arguments
  JSR F_pulse           ; keys, clocks and the time that is left
CSNODE1:
  LDA GV_stop
  BNE CSOUT
  INC GV_nodes
  BNE CSNODE2
  INC GV_nodes+1
  BNE CSNODE2
  INC GV_nodes+2
CSNODE2:
  LDA GV_quiet
  CMP #100
  BCS CSDRAW
  JSR CMCHECK
  CPX #CSDEEP
  BCS CSSTAND
  LDA #$00
  STA GV_legals,X
  LDA GV_left,X
  BNE CSFULL
  LDA GV_calm,X
  CMP #CSQUIET
  BCS CSSTAND
  LDA GV_check,X
  BNE CSFULL            ; out of check in any way
; Only captures from here on, and none has to be made.
  JSR CSWORTH
  LDA CSVALUE
  STA GV_bestlo,X
  CMP GV_highlo,X
  LDA CSVALUE+1
  STA GV_besthi,X
  SBC GV_highhi,X
  BVC CSNODE3
  EOR #$80
CSNODE3:
  BPL CSOUT             ; good enough without them
  LDA GV_lowlo,X
  CMP CSVALUE
  LDA GV_lowhi,X
  SBC CSVALUE+1
  BVC CSNODE4
  EOR #$80
CSNODE4:
  BPL CSNODE5
  LDA CSVALUE
  STA GV_lowlo,X
  LDA CSVALUE+1
  STA GV_lowhi,X
CSNODE5:
  LDA #$01
  BNE CSLIST
CSDRAW:
  LDA #$00
  STA CSVALUE
  STA CSVALUE+1
CSOUT:
  RTS
CSSTAND:
  JMP CSWORTH

CSFULL:
  LDA #<35536           ; -30000
  STA GV_bestlo,X
  LDA #>35536
  STA GV_besthi,X
  LDA #$00
CSLIST:
  STA GV_only,X
  STA CMONLY
  LDA GV_firstlo,X
  STA CMPTR
  STA GV_nextlo,X
  LDA GV_firsthi,X
  STA CMPTR+1
  STA GV_nexthi,X
  JSR CMGEN
  LDX GV_ply
  LDA CMPTR
  STA GV_firstlo+1,X
  LDA CMPTR+1
  STA GV_firsthi+1,X
  LDA CMSOON
  STA GV_soon,X

; The next move of this ply.
CSLOOP:
  LDX GV_ply
  LDA GV_nextlo,X
  STA CSNEXT
  STA CSBEST
  LDA GV_nexthi,X
  STA CSNEXT+1
  STA CSBEST+1
  LDA GV_firstlo+1,X
  STA CSEND
  LDA GV_firsthi+1,X
  STA CSEND+1
  LDA CSNEXT
  CMP CSEND
  BNE CSPICK
  LDA CSNEXT+1
  CMP CSEND+1
  BNE CSPICK
  JMP CSDONE
CSPICK:
  LDA GV_soon,X
  BEQ CSTAKE            ; the rest is as good as it lies
  DEC GV_soon,X
  BEQ CSTAKE            ; the last of those that come first
  LDY #$00              ; look at them alone
  STY CSEND+1
  ASL A
  ROL CSEND+1
  ASL A
  ROL CSEND+1
  CLC
  ADC CSNEXT
  STA CSEND
  LDA CSEND+1
  ADC CSNEXT+1
  STA CSEND+1
  LDY #$03              ; the one that wants to be first
  LDA #$00
  STA CSSOON
CSPICK1:
  LDA (CSNEXT),Y
  CMP CSSOON
  BCC CSPICK2
  BEQ CSPICK2
  STA CSSOON
  LDA CSNEXT
  STA CSBEST
  LDA CSNEXT+1
  STA CSBEST+1
CSPICK2:
  LDA CSNEXT
  CLC
  ADC #$04
  STA CSNEXT
  BCC CSPICK3
  INC CSNEXT+1
CSPICK3:
  CMP CSEND
  BNE CSPICK1
  LDA CSNEXT+1
  CMP CSEND+1
  BNE CSPICK1
  LDA GV_nextlo,X
  STA CSNEXT
  LDA GV_nexthi,X
  STA CSNEXT+1
  LDY #$03
CSSWAP1:
  LDA (CSNEXT),Y
  TAX
  LDA (CSBEST),Y
  STA (CSNEXT),Y
  TXA
  STA (CSBEST),Y
  DEY
  BPL CSSWAP1
  LDX GV_ply
CSTAKE:
  LDY #$00
  LDA (CSNEXT),Y
  STA CMFROM
  INY
  LDA (CSNEXT),Y
  STA CMTO
  INY
  LDA (CSNEXT),Y
  STA CMFLAG
  LDA CSNEXT
  CLC
  ADC #$04
  STA GV_nextlo,X
  LDA CSNEXT+1
  ADC #$00
  STA GV_nexthi,X
  LDA GV_only,X
  BEQ CSMAKE
; Among captures alone, one by a piece worth more is left out if the other side can take
; back.
  LDY CMTO
  LDA GV_board,Y
  AND #$07
  BEQ CSMAKE            ; en passant, or a promotion
  STA CSSOON
  TAY
  CLC                   ; and one that cannot bring as much as is there already
  LDA CSGAINLO,Y
  ADC GV_bestlo,X
  STA CSVALUE
  LDA CSGAINHI,Y
  ADC GV_besthi,X
  STA CSVALUE+1
  LDA GV_lowlo,X
  CMP CSVALUE
  LDA GV_lowhi,X
  SBC CSVALUE+1
  BVC CSGAIN
  EOR #$80
CSGAIN:
  BMI CSHOPE
  LDA CMFLAG
  AND #CMPROMO
  JEQ CSLOOP
CSHOPE:
  LDY CMFROM
  LDA GV_board,Y
  AND #$07
  CMP CSSOON
  BCC CSMAKE
  BEQ CSMAKE
  CMP #$03              ; a bishop is worth a knight
  BEQ CSMAKE1
CSRISK:
  LDA GV_side
  EOR #$08
  STA CMBY
  LDA CMTO
  JSR CMATT
  BCC CSMAKE
  JMP CSLOOP
CSMAKE1:
  LDA CSSOON
  CMP #$02
  BNE CSRISK
CSMAKE:
  JSR CMMAKE
  JSR CMSAFE
  BCC CSDOWN
  JSR CMUNDO
  JMP CSLOOP

; One ply down, where low and high change places.
CSDOWN:
  LDX GV_ply
  INC GV_legals+65535,X
  SEC
  LDA #$00
  SBC GV_highlo+65535,X
  STA GV_lowlo,X
  LDA #$00
  SBC GV_highhi+65535,X
  STA GV_lowhi,X
  SEC
  LDA #$00
  SBC GV_lowlo+65535,X
  STA GV_highlo,X
  LDA #$00
  SBC GV_lowhi+65535,X
  STA GV_highhi,X
  LDY GV_left+65535,X
  BEQ CSDOWN1
  DEY
  TYA
  STA GV_left,X
  LDA #$00
  STA GV_calm,X
  BEQ CSDOWN2
CSDOWN1:
  TYA
  STA GV_left,X
  LDY GV_calm+65535,X
  INY
  TYA
  STA GV_calm,X
CSDOWN2:
  JSR CSNODE
  JSR CMUNDO
  LDA GV_stop
  BEQ CSUP
  RTS
CSUP:
  LDX GV_ply
  SEC
  LDA #$00
  SBC CSVALUE
  STA CSVALUE
  LDA #$00
  SBC CSVALUE+1
  STA CSVALUE+1
  LDA GV_bestlo,X
  CMP CSVALUE
  LDA GV_besthi,X
  SBC CSVALUE+1
  BVC CSUP1
  EOR #$80
CSUP1:
  BMI CSBETTER
  JMP CSLOOP
CSBETTER:
  LDA CSVALUE
  STA GV_bestlo,X
  LDA CSVALUE+1
  STA GV_besthi,X
  LDA GV_lowlo,X
  CMP CSVALUE
  LDA GV_lowhi,X
  SBC CSVALUE+1
  BVC CSUP2
  EOR #$80
CSUP2:
  BMI CSUP3
  JMP CSLOOP
CSUP3:
  LDA CSVALUE
  STA GV_lowlo,X
  CMP GV_highlo,X
  LDA CSVALUE+1
  STA GV_lowhi,X
  SBC GV_highhi,X
  BVC CSUP4
  EOR #$80
CSUP4:
  BPL CSCUT
  JMP CSLOOP
; The other side would not let it come to this. A move that takes nothing is looked at
; early beside this one.
CSCUT:
  LDA GV_taken,X
  BNE CSCUT1
  LDA GV_oldfrom,X
  STA GV_goodfrom,X
  LDA GV_oldto,X
  STA GV_goodto,X
CSCUT1:
  RTS

CSDONE:
  LDA GV_bestlo,X
  STA CSVALUE
  LDA GV_besthi,X
  STA CSVALUE+1
  LDA GV_only,X
  ORA GV_legals,X
  BNE CSDONE1
  STA CSVALUE           ; no move: stalemate,
  STA CSVALUE+1
  LDA GV_check,X
  BEQ CSDONE1
  TXA                   ; or mate, the sooner the worse
  CLC
  ADC #<35536
  STA CSVALUE
  LDA #>35536
  ADC #$00
  STA CSVALUE+1
CSDONE1:
  RTS

; The value for the side to move as the position is.
CSWORTH:
  LDA GV_side
  BNE CSWORTH1
  LDA GV_score
  STA CSVALUE
  LDA GV_score+1
  STA CSVALUE+1
  RTS
CSWORTH1:
  SEC
  LDA #$00
  SBC GV_score
  STA CSVALUE
  LDA #$00
  SBC GV_score+1
  STA CSVALUE+1
  RTS
