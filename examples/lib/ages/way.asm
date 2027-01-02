; way.asm: the shortest way over land in ages, and where the soldiers of others are.
; fast.asm has the rest of what it needs.
;
;     unsigned find_way(unsigned spot, unsigned goal);
;     void keep_roads(void);
;
; These two spoil the map: way_by() in rules.h keeps it in bank 3 meanwhile.
;
; The neighbor of spot that is the first step to goal, or $FFFF. It looks from the
; goal on in rings, and stops at the first sector that has spot as its neighbor. What
; it has reached is marked with bit 7 of the sector, which is cleared first. The
; edges of the map are water, so it never leaves it.

FW_NODE = $D8           ; the sector above and left of the one it looks around
FW_SPOT = $DA           ; where it wants to come to
FW_HEAD = $DC           ; of the queue, which holds 256 places
FW_TAIL = $DD
FW_NEW  = $DE
FW_BACK = 65            ; from a sector to the one above and left
FW_PAGES = 10           ; of 256 sectors

F_find_way:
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
  RTS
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
  RTS

; The neighbors, from the one above and left on. Those at a corner come last.
fw_around:
  .byte 0, 2, 128, 130, 1, 64, 66, 129

; What is neither a road nor a city becomes land that nobody knows.
KR_GROUND = $D8
KR_ROADS = $DA
KR_BITS = $DC
KR_CITY = $20           ; of a sector
KR_HALF = 160           ; half of the bytes of roads, so X counts them twice

F_keep_roads:
  LDA #<GV_ground
  STA KR_GROUND
  LDA #>GV_ground
  STA KR_GROUND+1
  LDA #<GV_roads
  STA KR_ROADS
  LDA #>GV_roads
  STA KR_ROADS+1
  LDA #2
  PHA
kr_half:
  LDX #KR_HALF
kr_byte:
  LDY #0
  LDA (KR_ROADS),Y
  STA KR_BITS
  INC KR_ROADS
  BNE kr_sector
  INC KR_ROADS+1
kr_sector:
  LSR KR_BITS
  BCS kr_keep
  LDA (KR_GROUND),Y
  AND #KR_CITY
  BNE kr_keep
  STA (KR_GROUND),Y
kr_keep:
  INY
  CPY #8
  BNE kr_sector
  TYA
  CLC
  ADC KR_GROUND
  STA KR_GROUND
  BCC kr_same
  INC KR_GROUND+1
kr_same:
  DEX
  BNE kr_byte
  PLA
  SEC
  SBC #1
  PHA
  BNE kr_half
  PLA
  RTS

;     unsigned char foe_near(unsigned spot, unsigned char far);
;
; Whether one of the foe_count soldiers in foe_x and foe_y is at most so far away: its
; place in the list, or 255.
F_foe_near:
  LDY #2
  JSR fa_place
  LDY #0
  LDA (MCSP),Y
  STA FA_NEAR
  ASL A
  ADC #1
  STA FA_FAR            ; so many columns or rows are near
  LDA FA_X
  SEC
  SBC FA_NEAR
  STA FA_X              ; the first of them, or less than 0
  LDA FA_Y
  SEC
  SBC FA_NEAR
  STA FA_Y
  LDX GV_foe_count
  BEQ fn_none
  SEC
fn_one:
  LDA GV_foe_x,X      ; carry is set
  SBC FA_X
  CMP FA_FAR
  BCC fn_row
fn_next:
  DEX
  BNE fn_one
fn_none:
  LDX #255
fn_found:
  STX MCAC
  LDA #0
  STA MCACH
  RTS
fn_row:
  LDA GV_foe_y,X
  SEC
  SBC FA_Y
  CMP FA_FAR
  BCC fn_found
  BCS fn_next

;     void count_units(unsigned char who);
;
; Goes through all units: foe_x and foe_y = where soldiers of others are, foe_count of
; them from place 1 on, and my_settlers and my_soldiers of this people.
CU_WHO  = $E2
CU_WILD = 128           ; the first barbarian
CU_GUARD = 4            ; in the state of a unit
F_count_units:
  LDY #0
  LDA (MCSP),Y
  STA CU_WHO
  STY GV_foe_count
  STY GV_my_settlers
  STY GV_my_soldiers
  LDA #<GV_units
  STA FA_AT
  LDA #>GV_units
  STA FA_AT+1
  LDX #0
cu_one:
  LDY #2
  LDA (FA_AT),Y
  BEQ cu_next
  TAY
  TXA
  LSR A
  LSR A
  LSR A
  LSR A
  LSR A
  CMP CU_WHO
  BEQ cu_mine
  LDA GV_attacks,Y
  BEQ cu_next
  CPX #CU_WILD
  BCC cu_foe
  LDY #3                ; a barbarian on guard stays there, and is no danger
  LDA (FA_AT),Y
  AND #CU_GUARD
  BNE cu_next
cu_foe:
  LDY #0
  LDA (FA_AT),Y
  AND #FA_EAST
  PHA
  LDA (FA_AT),Y
  ASL A
  ROL A
  ROL A
  AND #3
  STA FA_Y
  INY
  LDA (FA_AT),Y
  ASL A
  ASL A
  ORA FA_Y
  INC GV_foe_count
  LDY GV_foe_count
  STA GV_foe_y,Y
  PLA
  STA GV_foe_x,Y
  JMP cu_next
cu_mine:
  CPY #1                ; settlers
  BNE cu_soldier
  INC GV_my_settlers
  BNE cu_next
cu_soldier:
  LDA GV_attacks,Y
  BEQ cu_next
  INC GV_my_soldiers
cu_next:
  LDA FA_AT
  CLC
  ADC #UNITB
  STA FA_AT
  BCC cu_same
  INC FA_AT+1
cu_same:
  INX
  CPX #UNITSN
  BNE cu_one
  RTS

;     unsigned char nearest_way(unsigned spot, unsigned goal, unsigned char who);
NW_X    = $E3
NW_Y    = $E4
NW_GOALX = $E5
NW_GOALY = $E6
NW_FAR  = $E7           ; from the sector to the goal
NW_HILL = $E8           ; the first way that is high
NW_WHO  = $E9
NW_SPOT = $EA           ; the sector beside it, two bytes
NW_NEXT = $EC           ; the way to try next
NW_FIRST = $ED
NW_HIGH = 6             ; hills and mountains
NW_UNIT = $40

F_nearest_way:
  JSR nw_open
  JSR nw_find
nw_return:
  STX MCAC
  LDA #0
  STA MCACH
  RTS

;     unsigned char straight_way(unsigned spot, unsigned goal, unsigned char who);
F_straight_way:
  JSR nw_open
  JSR nw_find
  STX NW_FIRST
nw_step:
  CPX #255
  BEQ nw_return
  LDA NW_X
  CLC
  ADC nw_columns,X
  STA NW_X
  LDA NW_Y
  CLC
  ADC nw_rows,X
  STA NW_Y
  CMP NW_GOALY
  BNE nw_on
  LDA NW_X
  CMP NW_GOALX
  BNE nw_on
  LDX NW_FIRST
  JMP nw_return
nw_on:
  JSR nw_find
  JMP nw_step

; What both are asked about.
nw_open:
  LDY #0
  LDA (MCSP),Y
  STA NW_WHO
  LDY #2
  JSR fa_place
  LDA FA_X
  STA NW_GOALX
  LDA FA_Y
  STA NW_GOALY
  LDY #4
  JSR fa_place
  LDA FA_X
  STA NW_X
  LDA FA_Y
  STA NW_Y
  RTS

; X = the way from NW_X and NW_Y, or 255.
nw_find:
  LDX #255
  STX NW_HILL
  STX NW_FAR            ; all is nearer than that
  LDX #8                ; where it is
  JSR nw_apart
  STA NW_FAR
  LDX #0                ; straight ahead first: 3 * (0 to 2 for the row) + 0 to 2
  STX NW_NEXT
  LDA NW_GOALY
  CMP NW_Y
  BCC nw_column         ; above
  BEQ nw_level
  LDX #3
nw_level:
  INX
  INX
  INX
nw_column:
  LDA NW_GOALX
  CMP NW_X
  BCC nw_ahead_of       ; to the left
  BEQ nw_upright
  INX
nw_upright:
  INX
nw_ahead_of:
  LDA nw_ahead,X
  TAX
nw_way:
  JSR nw_apart
  CMP NW_FAR
  BCS nw_next
  LDA NW_Y              ; the sector: 64 * row + column
  CLC
  ADC nw_rows,X
  LSR A
  ROR NW_SPOT
  LSR A
  ROR NW_SPOT
  STA NW_SPOT+1
  LDA NW_SPOT
  AND #$C0
  STA NW_SPOT
  LDA NW_X
  CLC
  ADC nw_columns,X
  ORA NW_SPOT
  STA NW_SPOT
  CLC
  ADC #<GV_ground
  STA FA_AT
  LDA NW_SPOT+1
  ADC #>GV_ground
  STA FA_AT+1
  LDY #0
  LDA (FA_AT),Y
  TAY
  AND #7
  CMP #2
  BCC nw_next           ; water
  TYA
  AND #NW_UNIT
  BEQ nw_free
  TYA
  PHA
  TXA
  PHA
  LDA NW_SPOT
  STA FA_X
  LDA NW_SPOT+1
  STA FA_Y
  JSR fa_any
  TXA                   ; 255 is nobody, which looks like a people that is not there
  LSR A
  LSR A
  LSR A
  LSR A
  LSR A
  CMP #7
  BEQ nw_ours
  CMP NW_WHO
  BEQ nw_ours
  PLA
  TAX
  PLA
  JMP nw_next
nw_ours:
  PLA
  TAX
  PLA
  TAY
nw_free:
  TYA
  AND #7
  CMP #NW_HIGH
  BCC nw_done
  LDA NW_HILL
  BPL nw_next
  STX NW_HILL
nw_next:
  LDX NW_NEXT
  INC NW_NEXT
  CPX #8
  BNE nw_way
  LDX NW_HILL
nw_done:
  RTS

; A = how far the neighbor X is from the goal. It keeps X.
nw_apart:
  LDA NW_X
  CLC
  ADC nw_columns,X
  SEC
  SBC NW_GOALX
  BPL nw_right
  EOR #$FF
  CLC
  ADC #1
nw_right:
  STA FA_NEAR
  LDA NW_Y
  CLC
  ADC nw_rows,X
  SEC
  SBC NW_GOALY
  BPL nw_below
  EOR #$FF
  CLC
  ADC #1
nw_below:
  CMP FA_NEAR
  BCS nw_larger
  LDA FA_NEAR
nw_larger:
  RTS
nw_ahead:
  .byte 7, 0, 1, 6, 8, 2, 5, 4, 3
nw_columns:
  .byte 0, 1, 1, 1, 0, 255, 255, 255, 0
nw_rows:
  .byte 255, 255, 0, 1, 1, 1, 0, 255, 0
