; way.asm: the shortest way over land in ages. fast.asm has the rest of what it needs.
;
;     unsigned way_to(unsigned spot, unsigned goal);
;
; The neighbor of spot that is the first step to goal, or $FFFF. It looks from the
; goal on in rings, and stops at the first sector that has spot as its neighbor. What
; it has reached is marked with bit 7 of the sector, which is cleared at the end. The
; edges of the map are water, so it never leaves it.

FW_NODE = $D8           ; the sector above and left of the one it looks around
FW_SPOT = $DA           ; where it wants to come to
FW_HEAD = $DC           ; of the queue, which holds 256 places
FW_TAIL = $DD
FW_NEW  = $DE
FW_BACK = 65            ; from a sector to the one above and left
FW_PAGES = 10           ; of 256 sectors

F_way_to:
  LDY #2
  LDA (MCSP),Y
  CLC
  ADC #<GV_ground
  STA FW_SPOT
  INY
  LDA (MCSP),Y
  ADC #>GV_ground
  STA FW_SPOT+1
  LDY #0
  LDA (MCSP),Y
  CLC
  ADC #<GV_ground
  STA FW_NODE
  STA GV_tally
  INY
  LDA (MCSP),Y
  ADC #>GV_ground
  STA FW_NODE+1
  STA GV_tally+256
  LDY #0
  STY FW_HEAD
  LDA (FW_NODE),Y
  ORA #$80
  STA (FW_NODE),Y
  LDA #1
  STA FW_TAIL
fw_node:
  LDX FW_HEAD
  CPX FW_TAIL
  BEQ fw_nowhere
  INC FW_HEAD
  LDA GV_tally,X
  SEC
  SBC #FW_BACK
  STA FW_NODE
  LDA GV_tally+256,X
  SBC #0
  STA FW_NODE+1
  LDX #7
fw_neighbor:
  LDY fw_around,X
  LDA (FW_NODE),Y
  BMI fw_next           ; it was here
  AND #7
  CMP #2
  BCC fw_next           ; water
  LDA (FW_NODE),Y
  ORA #$80
  STA (FW_NODE),Y
  TYA
  CLC
  ADC FW_NODE
  STA FW_NEW
  LDA FW_NODE+1
  ADC #0
  STA FW_NEW+1
  LDY FW_TAIL
  STA GV_tally+256,Y
  LDA FW_NEW
  STA GV_tally,Y
  INC FW_TAIL
  CMP FW_SPOT
  BNE fw_next
  LDA FW_NEW+1
  CMP FW_SPOT+1
  BEQ fw_found
fw_next:
  DEX
  BPL fw_neighbor
  BMI fw_node
fw_nowhere:
  LDA #$FF
  STA MCAC
  STA MCACH
  BNE fw_clear
fw_found:
  LDA FW_NODE           ; the sector itself, without the place of ground
  CLC
  ADC #FW_BACK
  STA FW_NODE
  BCC fw_same
  INC FW_NODE+1
fw_same:
  LDA FW_NODE
  SEC
  SBC #<GV_ground
  STA MCAC
  LDA FW_NODE+1
  SBC #>GV_ground
  STA MCACH
fw_clear:
  LDA #<GV_ground
  STA FW_NODE
  LDA #>GV_ground
  STA FW_NODE+1
  LDX #FW_PAGES
  LDY #0
fw_byte:
  LDA (FW_NODE),Y
  BPL fw_clean
  AND #$7F
  STA (FW_NODE),Y
fw_clean:
  INY
  BNE fw_byte
  INC FW_NODE+1
  DEX
  BNE fw_byte
  RTS

; The neighbors, from the one above and left on. Those at a corner come last.
fw_around:
  .byte 0, 2, 128, 130, 1, 64, 66, 129

;     unsigned char foe_near(unsigned spot, unsigned char far);
;
; The nearest of the foe_count soldiers in foe_spots that is at most so far away, or 255.
FN_X    = $D8           ; of the sector
FN_Y    = $D9
F_foe_near:
  LDY #2
  JSR fa_place
  LDA FA_X
  STA FN_X
  LDA FA_Y
  STA FN_Y
  LDY #0
  LDA (MCSP),Y
  STA FA_FAR
  LDA #255
  STA FA_NEAR           ; the best one
  LDX #0
fn_one:
  CPX GV_foe_count
  BCS fn_done
  TXA
  ASL A
  TAY
  LDA GV_foe_spots,Y
  AND #FA_EAST
  SEC
  SBC FN_X
  BCS fn_x
  EOR #$FF
  ADC #1
fn_x:
  STA FA_X
  CMP FA_FAR
  BEQ fn_row
  BCS fn_next
fn_row:
  LDA GV_foe_spots,Y
  ASL A
  ROL A
  ROL A
  AND #3
  STA FA_Y
  LDA GV_foe_spots+1,Y
  ASL A
  ASL A
  ORA FA_Y
  SEC
  SBC FN_Y
  BCS fn_y
  EOR #$FF
  ADC #1
fn_y:
  CMP FA_X
  BCS fn_larger
  LDA FA_X
fn_larger:
  CMP FA_FAR
  BEQ fn_best
  BCS fn_next
fn_best:
  STA FA_FAR
  STX FA_NEAR
fn_next:
  INX
  BNE fn_one
fn_done:
  LDA FA_NEAR
  STA MCAC
  LDA #0
  STA MCACH
  RTS
