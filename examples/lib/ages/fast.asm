; fast.asm: what the loops of ages call most. A sector is y * 64 + x.
;
;     unsigned roll(void);
;     unsigned char find_unit(unsigned spot, unsigned char from, unsigned char to);
;     unsigned char find_city(unsigned spot);
;     unsigned char holder(unsigned spot);
;     unsigned beside(unsigned spot, unsigned char way);
;     unsigned char on_road(unsigned spot);
;     unsigned char apart(unsigned a, unsigned b);
;     unsigned char in_sight(unsigned spot);
;     unsigned char near_city(unsigned spot, unsigned char far, unsigned char from);
;     unsigned char foe_in_sight(unsigned spot);
;     void square(unsigned spot, unsigned char far);
;     unsigned row_of(unsigned char y);
;     void stir(unsigned spot, unsigned char who);
;     void look_from(unsigned spot);
;     void sight_row(unsigned char y, unsigned char* line);

FA_AT   = $D8           ; a unit or a city, two bytes
FA_X    = $DA
FA_Y    = $DB
FA_NEAR = $DC
FA_FAR  = $DD
FA_SIZE = $DE           ; bytes of a unit or a city
FA_LEFT = $DF
FA_LINE = $E0           ; the sight of a row, two bytes
FA_EAST = 63            ; the last sector of a row
UNITB   = 8             ; bytes of a unit: its sector, its kind, and more
CITYB   = 32            ; and of a city: its sector, its owner, and more
CITIESN = 48
UNITSN  = 136            ; of all peoples
MINEN   = 32            ; units of the person, which are the first
UNITBIT = $40           ; of a sector
CITYBIT = $20
MAPPAGES = 10           ; of 256 sectors
OWNME   = 1             ; the owner of a city of the person
LASTROW = 39            ; of the map
OWNERAT = 2             ; in a city, its owner
STOREB  = 3             ; the bank of what is known
CITYPAGE = $10          ; and the page of its cities
LF_MAIN = $0880         ; the memory manager
LF_OFF  = $0882
LF_BANK = $0884
LF_LEN  = $0885
LF_CMD  = $0887
STALEOFF = 5            ; from the owner to it
STALEAT = 7             ; and whether it has to look at its land again

; A step of a generator with 16 bits of state, which takes every number but 0:
; seed ^= seed << 7, seed ^= seed >> 9, and seed ^= seed << 8.
F_roll:
  LDA GV_seed+1
  LSR A
  LDA GV_seed
  ROR A
  EOR GV_seed+1
  STA GV_seed+1         ; the high byte of seed << 7 is in
  ROR A
  EOR GV_seed
  STA GV_seed           ; its low bit, and seed >> 9
  STA MCAC
  EOR GV_seed+1
  STA GV_seed+1
  STA MCACH
  RTS

; The neighbor of a sector, clockwise from the one above, or $FFFF off the map.
F_beside:
  LDY #0
  LDA (MCSP),Y
  TAX
  LDY #3
  LDA (MCSP),Y
  STA MCACH
  DEY
  LDA (MCSP),Y
  STA MCAC
  AND #FA_EAST
  TAY
  LDA be_x,X
  BEQ be_rows
  BMI be_west
  CPY #FA_EAST
  BEQ be_none
  INC MCAC              ; a row does not cross a page
  BNE be_rows
be_west:
  CPY #0
  BEQ be_none
  DEC MCAC
be_rows:
  LDA be_y,X
  BEQ be_done
  BMI be_up
  LDA MCAC
  CLC
  ADC #FA_EAST+1
  STA MCAC
  BCC be_done
  INC MCACH
  LDA MCACH
  CMP #MAPPAGES
  BCS be_none
be_done:
  RTS
be_up:
  LDA MCAC
  SEC
  SBC #FA_EAST+1
  STA MCAC
  BCS be_done
  DEC MCACH
  BPL be_done
be_none:
  LDA #$FF
  STA MCAC
  STA MCACH
  RTS
be_x:
  .byte 0, 1, 1, 1, 0, 255, 255, 255
be_y:
  .byte 255, 255, 0, 1, 1, 1, 0, 255

; Not 0 when a road or a city is in a sector.
F_on_road:
  LDY #1
  LDA (MCSP),Y
  STA MCACH
  CLC
  ADC #>GV_ground
  STA FA_AT+1
  DEY
  LDA (MCSP),Y
  STA MCAC
  AND #7
  TAX
  LDA MCAC
  CLC
  ADC #<GV_ground
  STA FA_AT
  BCC or_city
  INC FA_AT+1
or_city:
  LDA (FA_AT),Y
  AND #CITYBIT
  BNE or_is
  LDA MCAC              ; the byte of roads is the eighth part
  LSR MCACH
  ROR A
  LSR MCACH
  ROR A
  LSR MCACH
  ROR A
  CLC
  ADC #<GV_roads
  STA FA_AT
  LDA MCACH
  ADC #>GV_roads
  STA FA_AT+1
  LDA (FA_AT),Y
  AND GV_road_bit,X
or_is:
  STA MCAC
  STY MCACH
  RTS

; The first unit in a sector, of those from one number up to another, or 255.
F_find_unit:
  LDY #2
  LDA (MCSP),Y          ; from
  TAX
  STA FA_AT
  LDA #0
  STA FA_AT+1
  ASL FA_AT
  ROL FA_AT+1
  ASL FA_AT
  ROL FA_AT+1
  ASL FA_AT
  ROL FA_AT+1
  LDA FA_AT
  CLC
  ADC #<GV_units
  STA FA_AT
  LDA FA_AT+1
  ADC #>GV_units
  STA FA_AT+1
  LDY #0
  LDA (MCSP),Y          ; to
  STA FA_NEAR
  LDA #UNITB
  STA FA_SIZE
  LDY #4
  BNE fa_search

; The city in a sector, or 255.
F_find_city:
  LDX #0
  LDA #<GV_cities
  STA FA_AT
  LDA #>GV_cities
  STA FA_AT+1
  LDA #CITIESN
  STA FA_NEAR
  LDA #CITYB
  STA FA_SIZE
  LDY #0

; Both begin with the sector, and then have a byte that is 0 in a free place.
fa_search:
  LDA (MCSP),Y          ; the sector
  STA FA_X
  INY
  LDA (MCSP),Y
  STA FA_Y
fa_one:
  CPX FA_NEAR
  BCS fa_none
  LDY #0
  LDA (FA_AT),Y
  CMP FA_X
  BNE fa_next
  INY
  LDA (FA_AT),Y
  CMP FA_Y
  BNE fa_next
  INY
  LDA (FA_AT),Y
  BNE fa_found
fa_next:
  INX
  LDA FA_AT
  CLC
  ADC FA_SIZE
  STA FA_AT
  BCC fa_one
  INC FA_AT+1
  BNE fa_one
fa_none:
  LDX #255
fa_found:
  STX MCAC
  LDA #0
  STA MCACH
  RTS

; The people that has units in a sector, or 255.
F_holder:
  LDY #0
  LDA (MCSP),Y
  STA FA_X
  CLC
  ADC #<GV_ground
  STA FA_AT
  INY
  LDA (MCSP),Y
  STA FA_Y
  ADC #>GV_ground
  STA FA_AT+1
  LDX #255
  LDY #0
  LDA (FA_AT),Y
  AND #UNITBIT
  BEQ ho_none
  JSR fa_any
  CPX #255
  BEQ ho_none
  TXA
  LSR A
  LSR A
  LSR A
  LSR A
  LSR A
  TAX
ho_none:
  STX MCAC
  LDA #0
  STA MCACH
  RTS

; The first unit of anyone in the sector FA_X and FA_Y, in X, or 255. The units of a
; people fill a page, and a sector never has units of two. So it looks at one unit of
; each people in turn.
fa_any:
  LDX #0
aa_one:
  LDA FA_X
  CMP GV_units,X
  BEQ aa_first
aa_two:
  CMP GV_units+256,X
  BEQ aa_second
aa_three:
  CMP GV_units+512,X
  BEQ aa_third
aa_four:
  CMP GV_units+768,X
  BEQ aa_fourth
aa_next:
  TXA
  CLC
  ADC #UNITB
  TAX
  BNE aa_one
aa_raider:              ; the barbarians are few
  LDA GV_units+1024,X
  CMP FA_X
  BNE aa_other
  LDA GV_units+1025,X
  CMP FA_Y
  BNE aa_other
  LDA GV_units+1026,X
  BEQ aa_other
  LDY #128
  BNE aa_found
aa_other:
  TXA
  CLC
  ADC #UNITB
  TAX
  CPX #64
  BNE aa_raider
  LDX #255
  RTS
aa_first:
  LDA GV_units+1,X
  CMP FA_Y
  BNE aa_no0
  LDA GV_units+2,X
  BEQ aa_no0
  LDY #0
  JMP aa_found
aa_no0:
  LDA FA_X
  JMP aa_two
aa_second:
  LDA GV_units+257,X
  CMP FA_Y
  BNE aa_no1
  LDA GV_units+258,X
  BEQ aa_no1
  LDY #32
  JMP aa_found
aa_no1:
  LDA FA_X
  JMP aa_three
aa_third:
  LDA GV_units+513,X
  CMP FA_Y
  BNE aa_no2
  LDA GV_units+514,X
  BEQ aa_no2
  LDY #64
  JMP aa_found
aa_no2:
  LDA FA_X
  JMP aa_four
aa_fourth:
  LDA GV_units+769,X
  CMP FA_Y
  BNE aa_no3
  LDA GV_units+770,X
  BEQ aa_no3
  LDY #96
  JMP aa_found
aa_no3:
  LDA FA_X
  JMP aa_next
aa_found:               ; Y = the first unit of the people
  STY FA_AT
  TXA
  LSR A
  LSR A
  LSR A
  ORA FA_AT
  TAX
  RTS

; The column and row of the sector whose low byte is at (MCSP),Y, in FA_X and FA_Y.
fa_place:
  LDA (MCSP),Y
  AND #FA_EAST
  STA FA_X
  LDA (MCSP),Y
  ASL A
  ROL A
  ROL A
  AND #3
  STA FA_Y
  INY
  LDA (MCSP),Y
  ASL A
  ASL A
  ORA FA_Y
  STA FA_Y
  RTS

; How far two sectors are apart: the larger one of columns and rows.
F_apart:
  LDY #0
  JSR fa_place
  LDA FA_X
  STA FA_AT
  LDA FA_Y
  STA FA_AT+1
  LDY #2
  JSR fa_place
  LDA FA_X
  SEC
  SBC FA_AT
  BCS fa_x
  EOR #$FF
  ADC #1
fa_x:
  STA FA_X
  LDA FA_Y
  SEC
  SBC FA_AT+1
  BCS fa_y
  EOR #$FF
  ADC #1
fa_y:
  CMP FA_X
  BCS fa_larger
  LDA FA_X
fa_larger:
  STA MCAC
  LDA #0
  STA MCACH
  RTS

; Whether a unit or a city of the person is at most two sectors away, or three when
; far_sight is 1.
F_in_sight:
  LDY #0
  JSR fa_place
fa_sees:                ; draw.asm comes here, with FA_X and FA_Y
  LDA #0
  STA MCAC
  STA MCACH
  LDA GV_far_sight
  CLC
  ADC #2
  STA FA_NEAR
  ASL A
  ADC #1
  STA FA_FAR            ; so many columns or rows are near
  LDA #<GV_units
  STA FA_AT
  LDA #>GV_units
  STA FA_AT+1
  LDX #MINEN
fa_unit:
  LDY #2
  LDA (FA_AT),Y
  BEQ fa_unit_far
  JSR fa_is_near
  BCC fa_seen
fa_unit_far:
  LDA FA_AT
  CLC
  ADC #UNITB
  STA FA_AT
  BCC fa_unit_next
  INC FA_AT+1
fa_unit_next:
  DEX
  BNE fa_unit
  LDA #<GV_cities
  STA FA_AT
  LDA #>GV_cities
  STA FA_AT+1
  LDX #CITIESN
fa_city:
  LDY #2
  LDA (FA_AT),Y
  CMP #OWNME
  BNE fa_city_far
  JSR fa_is_near
  BCC fa_seen
fa_city_far:
  LDA FA_AT
  CLC
  ADC #CITYB
  STA FA_AT
  BCC fa_city_next
  INC FA_AT+1
fa_city_next:
  DEX
  BNE fa_city
  RTS
fa_seen:
  INC MCAC
  RTS

; Carry clear when the sector at (FA_AT) is near FA_X and FA_Y.
fa_is_near:
  LDY #0
  LDA (FA_AT),Y
  AND #FA_EAST
  SEC
  SBC FA_X
  CLC
  ADC FA_NEAR           ; from 0 on it is near
  CMP FA_FAR
  BCS fa_not_near
  LDA (FA_AT),Y         ; its row
  ASL A
  ROL A
  ROL A
  AND #3
  STA FA_LEFT
  INY
  LDA (FA_AT),Y
  ASL A
  ASL A
  ORA FA_LEFT
  SEC
  SBC FA_Y
  CLC
  ADC FA_NEAR
  CMP FA_FAR
fa_not_near:
  RTS

; Whether a unit that is not of the person is as near as a unit sees.
F_foe_in_sight:
  LDY #0
  STY MCAC
  STY MCACH
  JSR fa_place
  LDA GV_far_sight
  CLC
  ADC #2
  STA FA_NEAR
  ASL A
  ADC #1
  STA FA_FAR
  LDA #<GV_units        ; behind 32 units of 8 bytes, a page
  STA FA_AT
  LDA #>GV_units
  STA FA_AT+1
  INC FA_AT+1
  LDX #UNITSN
fs_unit:
  LDY #2
  LDA (FA_AT),Y
  BEQ fs_far
  JSR fa_is_near
  BCS fs_far
  INC MCAC
  RTS
fs_far:
  LDA FA_AT
  CLC
  ADC #UNITB
  STA FA_AT
  BCC fs_next
  INC FA_AT+1
fs_next:
  DEX
  CPX #MINEN
  BNE fs_unit
  RTS

; What is at most so far from a sector, up to the edges of the map: left and wide are
; columns, top and bottom are rows.
F_square:
  LDY #2
  JSR fa_place
  LDY #0
  LDA (MCSP),Y
  STA FA_NEAR
sq_around:              ; FA_NEAR columns and rows around FA_X and FA_Y
  LDA FA_X
  SEC
  SBC FA_NEAR
  BCS sq_left
  LDA #0
sq_left:
  STA GV_left
  LDA FA_X
  CLC
  ADC FA_NEAR
  CMP #FA_EAST+1
  BCC sq_right
  LDA #FA_EAST
sq_right:
  SEC
  SBC GV_left
  CLC
  ADC #1
  STA GV_wide
  LDA FA_Y
  SEC
  SBC FA_NEAR
  BCS sq_top
  LDA #0
sq_top:
  STA GV_top
  LDA FA_Y
  CLC
  ADC FA_NEAR
  CMP #LASTROW+1
  BCC sq_bottom
  LDA #LASTROW
sq_bottom:
  STA GV_bottom
  RTS

; All within two sectors, or three, is seen as it is now: what is known becomes the
; same, and so do the cities.
F_look_from:
  LDY #0
  JSR fa_place
  LDA GV_far_sight
  CLC
  ADC #2
  STA FA_NEAR
  ASL A
  ADC #1
  STA FA_FAR
  JSR sq_around
  LDA GV_top            ; the first sector: 64 * top + left
  LSR A
  LSR A
  STA LF_OFF+1
  LDA GV_top
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A
  ORA GV_left
  STA LF_OFF
  CLC
  ADC #<GV_ground
  STA LF_MAIN
  LDA LF_OFF+1
  ADC #>GV_ground
  STA LF_MAIN+1
  LDA #STOREB
  STA LF_BANK
  LDA GV_wide
  STA LF_LEN
  LDA #0
  STA LF_LEN+1
  LDX GV_top
lf_row:
  LDA #0
  STA LF_CMD
  LDA LF_OFF
  CLC
  ADC #FA_EAST+1
  STA LF_OFF
  BCC lf_same
  INC LF_OFF+1
lf_same:
  LDA LF_MAIN
  CLC
  ADC #FA_EAST+1
  STA LF_MAIN
  BCC lf_next
  INC LF_MAIN+1
lf_next:
  INX
  CPX GV_bottom
  BCC lf_row
  BEQ lf_row
  LDA #<FA_SIZE         ; the cities, a byte each
  STA LF_MAIN
  LDA #0
  STA LF_MAIN+1
  LDA #1
  STA LF_LEN
  LDA #<GV_cities
  STA FA_AT
  LDA #>GV_cities
  STA FA_AT+1
  LDX #CITIESN
lf_city:
  LDY #OWNERAT
  LDA (FA_AT),Y
  BEQ lf_far
  JSR fa_is_near
  BCS lf_far
  LDY #OWNERAT
  LDA (FA_AT),Y
  SEC
  SBC #1
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A
  INY
  ORA (FA_AT),Y         ; its size
  STA FA_SIZE
  LDY #0
  LDA (FA_AT),Y
  STA LF_OFF
  INY
  LDA (FA_AT),Y
  CLC
  ADC #CITYPAGE
  STA LF_OFF+1
  LDA #0
  STA LF_CMD
lf_far:
  LDA FA_AT
  CLC
  ADC #CITYB
  STA FA_AT
  BCC lf_near
  INC FA_AT+1
lf_near:
  DEX
  BNE lf_city
  RTS

; The first sector of a row: 64 times its number.
F_row_of:
  LDY #0
  LDA (MCSP),Y
  LSR A
  LSR A
  STA MCACH
  LDA (MCSP),Y
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A
  STA MCAC
  RTS

; The first city from a number on that is at most so far from a sector, or 255.
F_near_city:
  LDY #4
  JSR fa_place
  LDY #2
  LDA (MCSP),Y
  STA FA_NEAR
  ASL A
  ADC #1
  STA FA_FAR
  LDY #0
  LDA (MCSP),Y          ; from
  TAX
  STY FA_AT+1
  ASL A                 ; 32 times
  ASL A
  ROL FA_AT+1
  ASL A
  ROL FA_AT+1
  ASL A
  ROL FA_AT+1
  ASL A
  ROL FA_AT+1
  CLC
  ADC #<GV_cities
  STA FA_AT
  LDA FA_AT+1
  ADC #>GV_cities
  STA FA_AT+1
nc_one:
  CPX #CITIESN
  BCS nc_none
  LDY #OWNERAT
  LDA (FA_AT),Y
  BEQ nc_next
  JSR fa_is_near
  BCC nc_found
nc_next:
  INX
  LDA FA_AT
  CLC
  ADC #CITYB
  STA FA_AT
  BCC nc_one
  INC FA_AT+1
  BNE nc_one
nc_none:
  LDX #255
nc_found:
  STX MCAC
  LDA #0
  STA MCACH
  RTS

; The cities of other peoples at most two sectors away have to look at their land
; again.
F_stir:
  LDY #2
  JSR fa_place
  LDA FA_X              ; two less is where a city is near
  SEC
  SBC #2
  STA FA_NEAR
  LDA FA_Y
  SEC
  SBC #2
  STA FA_FAR
  LDY #0
  STY FA_AT
  LDA (MCSP),Y          ; the owner is 1 more than the people
  CLC
  ADC #1
  STA FA_SIZE
  LDA #>GV_cities
  STA FA_AT+1
  LDX #CITIESN
  LDY #<GV_cities
st_one:
  LDA (FA_AT),Y
  AND #FA_EAST
  SEC
  SBC FA_NEAR
  CMP #5
  BCC st_column
st_next:
  TYA
  CLC
  ADC #CITYB
  TAY
  BCC st_same
  INC FA_AT+1
st_same:
  DEX
  BNE st_one
  RTS
st_column:
  STY FA_LEFT           ; its place in the page
  LDA (FA_AT),Y
  ASL A
  ROL A
  ROL A
  AND #3
  STA FA_Y
  INY
  BNE st_high
  INC FA_AT+1
st_high:
  LDA (FA_AT),Y
  ASL A
  ASL A
  ORA FA_Y
  SEC
  SBC FA_FAR
  CMP #5
  BCS st_back
  INY
  BNE st_owner
  INC FA_AT+1
st_owner:
  LDA (FA_AT),Y
  BEQ st_back
  CMP FA_SIZE
  BEQ st_back
  TYA
  CLC
  ADC #STALEOFF
  TAY
  BCC st_stale
  INC FA_AT+1
st_stale:
  LDA #1
  STA (FA_AT),Y
st_back:
  CPY FA_LEFT           ; behind the end of a page it is less
  BCS st_page
  DEC FA_AT+1
st_page:
  LDY FA_LEFT
  JMP st_next

; What in_sight() says of the 64 sectors of a row, at once.
F_sight_row:
  LDY #0
  LDA (MCSP),Y
  STA FA_LINE
  INY
  LDA (MCSP),Y
  STA FA_LINE+1
  INY
  LDA (MCSP),Y
  STA FA_Y
sr_row:                 ; draw.asm comes here, with FA_LINE and FA_Y
  LDY #FA_EAST
  LDA #0
sr_clear:
  STA (FA_LINE),Y
  DEY
  BPL sr_clear
  LDA GV_far_sight
  CLC
  ADC #2
  STA FA_NEAR
  ASL A
  ADC #1
  STA FA_FAR            ; so many columns or rows are near
  LDA #<GV_units
  STA FA_AT
  LDA #>GV_units
  STA FA_AT+1
  LDX #MINEN
sr_unit:
  LDY #2
  LDA (FA_AT),Y
  BEQ sr_unit_no
  JSR sr_mark
sr_unit_no:
  LDA FA_AT
  CLC
  ADC #UNITB
  STA FA_AT
  BCC sr_unit_next
  INC FA_AT+1
sr_unit_next:
  DEX
  BNE sr_unit
  LDA #<GV_cities
  STA FA_AT
  LDA #>GV_cities
  STA FA_AT+1
  LDX #CITIESN
sr_city:
  LDY #OWNERAT
  LDA (FA_AT),Y
  CMP #OWNME
  BNE sr_city_no
  JSR sr_mark
sr_city_no:
  LDA FA_AT
  CLC
  ADC #CITYB
  STA FA_AT
  BCC sr_city_next
  INC FA_AT+1
sr_city_next:
  DEX
  BNE sr_city
  RTS

; Mark what the unit or city at FA_AT sees of the row.
sr_mark:
  LDY #0
  LDA (FA_AT),Y
  ASL A
  ROL A
  ROL A
  AND #3
  STA FA_LEFT
  INY
  LDA (FA_AT),Y
  ASL A
  ASL A
  ORA FA_LEFT
  SEC
  SBC FA_Y
  CLC
  ADC FA_NEAR
  CMP FA_FAR
  BCS sr_done
  STX FA_LEFT
  LDY #0
  LDA (FA_AT),Y
  AND #FA_EAST
  SEC
  SBC FA_NEAR           ; before the first column it is 254 or more
  TAY
  LDX FA_FAR
sr_sector:
  CPY #FA_EAST+1
  BCS sr_outside
  LDA #1
  STA (FA_LINE),Y
sr_outside:
  INY
  DEX
  BNE sr_sector
  LDX FA_LEFT
sr_done:
  RTS
