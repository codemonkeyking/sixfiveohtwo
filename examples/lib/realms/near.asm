; near.asm: what the realms of the machine ask most. fast.asm has the rest of what it
; needs.
;
;     unsigned char foe_near(unsigned spot, unsigned char far);
;     unsigned char taken(unsigned char i, unsigned spot);
;
; The nearest enemy. It looks at the first foe_count of foe_x and foe_y, and gives the number of the
; nearest one within far sectors, the last of those that are equally near, or 255.

F_foe_near:
  LDY #2
  JSR fa_place
  LDY #0
  LDA (MCSP),Y          ; far
  STA FA_NEAR
  INC FA_NEAR           ; it has to be below this
  LDA #255
  STA MCAC
  LDX #0
fn_foe:
  CPX GV_foe_count
  BCS fn_end
  LDA GV_foe_x,X
  SEC
  SBC FA_X
  BCS fn_x
  EOR #$FF
  ADC #1
fn_x:
  CMP FA_NEAR
  BCS fn_next
  STA FA_AT
  LDA GV_foe_y,X
  SEC
  SBC FA_Y
  BCS fn_y
  EOR #$FF
  ADC #1
fn_y:
  CMP FA_NEAR
  BCS fn_next
  CMP FA_AT
  BCS fn_larger
  LDA FA_AT
fn_larger:
  STA FA_NEAR           ; the next one may be as near as this
  INC FA_NEAR
  STX MCAC
fn_next:
  INX
  BNE fn_foe
fn_end:
  LDA #0
  STA MCACH
  RTS

; Whether another army of the realm of army i, one with men, has this sector as its
; goal.
F_taken:
  LDY #0
  LDA (MCSP),Y          ; the sector
  STA FA_X
  STY MCAC
  STY MCACH
  INY
  LDA (MCSP),Y
  STA FA_Y
  INY
  LDA (MCSP),Y          ; i
  STA FA_NEAR
  AND #$30
  TAX                   ; the first army of the realm
  ASL A                 ; times 8
  ASL A
  ROL MCACH
  ASL A
  ROL MCACH
  CLC
  ADC #<GV_armies
  STA FA_AT
  LDA MCACH
  ADC #>GV_armies
  STA FA_AT+1
  LDA #0
  STA MCACH
fn_army:
  CPX FA_NEAR
  BEQ fn_other
  LDY #4                ; its goal
  LDA (FA_AT),Y
  CMP FA_X
  BNE fn_other
  INY
  LDA (FA_AT),Y
  CMP FA_Y
  BNE fn_other
  LDY #2                ; its men
  LDA (FA_AT),Y
  INY
  ORA (FA_AT),Y
  BNE fn_taken
fn_other:
  LDA FA_AT
  CLC
  ADC #ARMY
  STA FA_AT
  BCC fn_same
  INC FA_AT+1
fn_same:
  INX
  TXA
  AND #$0F
  BNE fn_army
  RTS
fn_taken:
  INC MCAC
  RTS
