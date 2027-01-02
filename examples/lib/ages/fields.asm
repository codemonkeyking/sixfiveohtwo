; fields.asm: which sectors a city of ages works. fast.asm has the rest of what it needs.
;
;     void release(unsigned char k);
;     void pick_fields(unsigned char k, unsigned char aim);

CH_CITY  = $E2          ; the record of the city
CH_LOW   = $E4          ; the sector two rows and a column above and left of it
CH_HIGH  = $E6          ; and the one 256 behind that
CH_SCORE = $E8          ; what a kind of sector is worth for the aim
CH_LEFT  = $EA          ; citizens without a sector
CH_BEST  = $EB
CH_COL   = $EC          ; of the city
CH_LINE  = $ED
CH_EDGE  = $EE          ; not 0 when a part of its land is off the map
CH_FIELD = $EF
CH_WHO   = $F0          ; its people
CH_TEMP  = $F1

CH_FROM  = 129          ; from CH_LOW to the city
CH_FAR   = 18           ; from this field on CH_HIGH reaches it
CH_LAST  = 20
CH_WORKED = $10         ; bits of a sector
CH_KEEP  = $EF          ; all but worked
CH_TAKEN = $30          ; worked, or a city
CH_UNIT  = $40
CH_MASK  = 14           ; in a city
CH_SIZE  = 3
CH_KINDS = 32
CH_LINES = 40           ; rows of the map
CH_RIGHT = 62           ; from this column and row on an edge is near
CH_UNDER = 38

; CH_CITY, CH_LOW and CH_HIGH for the city A.
ch_open:
  STA CH_CITY
  LDA #0
  STA CH_CITY+1
  LDX #5
ch_times:
  ASL CH_CITY
  ROL CH_CITY+1
  DEX
  BNE ch_times
  LDA CH_CITY
  CLC
  ADC #<GV_cities
  STA CH_CITY
  LDA CH_CITY+1
  ADC #>GV_cities
  STA CH_CITY+1
  LDY #0
  LDA (CH_CITY),Y
  CLC
  ADC #<GV_ground
  STA CH_LOW
  INY
  LDA (CH_CITY),Y
  ADC #>GV_ground
  STA CH_LOW+1
  SEC
  LDA CH_LOW
  SBC #CH_FROM
  STA CH_LOW
  STA CH_HIGH
  LDA CH_LOW+1
  SBC #0
  STA CH_LOW+1
  CLC
  ADC #1
  STA CH_HIGH+1
  RTS

; A = the sector of field X. Y = its place, and it keeps X.
ch_look:
  LDY ch_place,X
  CPX #CH_FAR
  BCS ch_look_far
  LDA (CH_LOW),Y
  RTS
ch_look_far:
  LDA (CH_HIGH),Y
  RTS

; The same place gets A.
ch_write:
  CPX #CH_FAR
  BCS ch_write_far
  STA (CH_LOW),Y
  RTS
ch_write_far:
  STA (CH_HIGH),Y
  RTS

F_release:
  LDY #0
  LDA (MCSP),Y
  JSR ch_open
ch_release:
  LDX #CH_LAST
ch_free:
  LDY ch_byte,X
  LDA (CH_CITY),Y
  AND ch_bit,X
  BEQ ch_free_next
  JSR ch_look
  AND #CH_KEEP
  JSR ch_write
ch_free_next:
  DEX
  BNE ch_free           ; field 0 is the city
  LDY #CH_MASK
  TXA
  STA (CH_CITY),Y
  INY
  STA (CH_CITY),Y
  INY
  STA (CH_CITY),Y
  RTS

F_pick_fields:
  LDY #2
  LDA (MCSP),Y
  JSR ch_open
  JSR ch_release
  LDY #0                ; the table for the aim is the fourth and on
  STY GV_sum_food
  STY GV_sum_work
  STY GV_sum_know
  LDA (MCSP),Y
  CLC
  ADC #3
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A                 ; carry is clear
  ADC #<GV_gives
  STA CH_SCORE
  LDA #>GV_gives
  ADC #0
  STA CH_SCORE+1
  LDA (CH_CITY),Y       ; its place, and whether the edge is near
  PHA
  AND #FA_EAST
  STA CH_COL
  PLA
  ASL A
  ROL A
  ROL A
  AND #3
  STA CH_LINE
  INY
  LDA (CH_CITY),Y
  ASL A
  ASL A
  ORA CH_LINE
  STA CH_LINE
  LDY #OWNERAT
  LDA (CH_CITY),Y
  SEC
  SBC #1
  STA CH_WHO
  LDA #1
  STA CH_EDGE
  LDA CH_COL
  CMP #2
  BCC ch_score
  CMP #CH_RIGHT
  BCS ch_score
  LDA CH_LINE
  CMP #2
  BCC ch_score
  CMP #CH_UNDER
  BCS ch_score
  DEC CH_EDGE

; What each field is worth, and 0 for one that cannot be worked.
ch_score:
  LDX #CH_LAST
ch_field:
  LDA CH_EDGE
  BEQ ch_inside
  LDA CH_COL            ; off the map it is large, also left of it or above
  CLC
  ADC ch_x,X
  CMP #FA_EAST+1
  BCS ch_none
  LDA CH_LINE
  CLC
  ADC ch_y,X
  CMP #CH_LINES
  BCS ch_none
ch_inside:
  JSR ch_look
  STA CH_TEMP
  AND #CH_TAKEN
  BNE ch_none
  LDA CH_TEMP
  AND #CH_UNIT
  BEQ ch_kind
  JSR ch_whose
  BCS ch_none
ch_kind:
  JSR ch_kind_of
  TAY
  LDA (CH_SCORE),Y
  BNE ch_worth          ; always
ch_none:
  LDA #0
ch_worth:
  STA GV_field_score,X
  DEX
  BNE ch_field

; The best one for each citizen. Of equals it is the one with the lowest number.
  LDY #CH_SIZE
  LDA (CH_CITY),Y
  STA CH_LEFT
  BEQ ch_done
  LDA #1
  STA CH_FIELD
ch_citizen:
  LDA #1
  STA CH_BEST
  LDX #CH_LAST
ch_compare:
  LDA GV_field_score,X
  CMP CH_BEST
  BCC ch_less
  STA CH_BEST
  STX CH_FIELD
ch_less:
  DEX
  BNE ch_compare
  LDX CH_FIELD
  LDA GV_field_score,X
  BEQ ch_done           ; nothing is left: this one was taken already
  LDA #0
  STA GV_field_score,X
  LDY ch_byte,X
  LDA (CH_CITY),Y
  ORA ch_bit,X
  STA (CH_CITY),Y
  JSR ch_look
  STA CH_TEMP
  ORA #CH_WORKED
  JSR ch_write
  JSR ch_kind_of
  TAX
  LDA GV_gives,X
  CLC
  ADC GV_sum_food
  STA GV_sum_food
  LDA GV_gives+32,X
  CLC
  ADC GV_sum_work
  STA GV_sum_work
  LDA GV_gives+64,X
  CLC
  ADC GV_sum_know
  STA GV_sum_know
  DEC CH_LEFT
  BNE ch_citizen
ch_done:
  RTS

; The kind of the sector in CH_TEMP: bits 0 to 3, and bit 7 as bit 4.
ch_kind_of:
  LDA CH_TEMP
  AND #$0F
  BIT CH_TEMP
  BPL ch_plain
  ORA #$10
ch_plain:
  RTS

; Carry set when the unit in field X is another people's. It keeps X.
ch_whose:
  STX CH_FIELD
  CPX #CH_FAR
  LDA CH_LOW+1
  ADC #0                ; the page of CH_HIGH
  TAY
  LDA ch_place,X
  CLC
  ADC CH_LOW
  BCC ch_same_page
  INY
ch_same_page:
  SEC
  SBC #<GV_ground
  STA FA_X
  TYA
  SBC #>GV_ground
  STA FA_Y
  JSR fa_any
  TXA
  LSR A
  LSR A
  LSR A
  LSR A
  LSR A
  LDX CH_FIELD
  CMP CH_WHO
  BEQ ch_own
  SEC
  RTS
ch_own:
  CLC
  RTS

; For each field: where it is from CH_LOW or CH_HIGH on, its column and row from the
; city, and its byte and bit in the record.
ch_place:
  .byte 129, 65, 66, 130, 194, 193, 192, 128, 64, 0, 1, 2, 63, 127, 191, 67, 131, 195, 0, 1, 2
ch_x:
  .byte 0, 0, 1, 1, 1, 0, 255, 255, 255, 255, 0, 1, 254, 254, 254, 2, 2, 2, 255, 0, 1
ch_y:
  .byte 0, 255, 255, 0, 1, 1, 1, 0, 255, 254, 254, 254, 255, 0, 1, 255, 0, 1, 2, 2, 2
ch_byte:
  .byte 14, 14, 14, 14, 14, 14, 14, 14, 15, 15, 15, 15, 15, 15, 15, 15, 16, 16, 16, 16, 16
ch_bit:
  .byte 1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16, 32, 64, 128, 1, 2, 4, 8, 16
