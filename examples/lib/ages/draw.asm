; draw.asm: a row of the map of ages on hires page 1. fast.asm has the rest of what it
; needs.
;
;     void draw_row(unsigned char y, unsigned char from, unsigned char n);
;
; Draws n sectors, at most 20, that are in the picture. All pictures are whole and on a
; grid of 16 pixels, so each one is one command for the memory manager, without the
; edges that pic_put() looks after.

DR_N     = $E2          ; how many sectors
DR_I     = $E3          ; and which of them it draws
DR_COL   = $E4          ; the column of the first one
DR_ROW   = $E5
DR_SPOT  = $E6          ; the first sector, two bytes
DR_GROUND = $E8         ; and where it is in the map
DR_TO    = $EA          ; where the picture goes on the page
DR_LOOKED = $EC         ; sight has this row
DR_KNOWN = $EE          ; what the person knows of the sector
DR_WHO   = $EF          ; the people of a city or a unit
DR_TEMP  = $F0
DR_AT    = $F1          ; for dr_net: where the row is in the map, and its roads
DR_BITS  = $F3
DR_LEFT  = $F5          ; bits that are left of the byte in DR_BYTE
DR_BYTE  = $F6

DR_ROWS  = $0860        ; the memory manager
DR_SSTR  = $0861
DR_DSTR  = $0863
DR_KEY   = $0865
DR_MAIN  = $0880
DR_OFF   = $0882
DR_BANK  = $0884
DR_LEN   = $0885
DR_CMD   = $0887
DR_DST   = $0889
DR_DBANK = $088B

DR_STORE = 3            ; the bank of what is known
DR_CITIES = $10         ; the page of the cities in it
DR_PAGE  = 2            ; the bank that is shown
DR_PICS  = $40          ; the page of picture 0 in bank 1
DR_SIDE  = 16
DR_UNIT  = $40          ; bits of a sector
DR_CITY  = $20
DR_RICH  = $08
DR_PRICH = 8            ; pictures: see ages.c
DR_PCURS = 9
DR_PROADS = 15          ; 16 by the straight neighbors: north 1, east 2, south 4, west 8
DR_PCORN = 30           ; and 15, from 1 on, by the corners: northeast 1, and so on
DR_ROAD  = 1            ; in dr_mid and the others
DR_TEXT  = 161

F_draw_row:
  LDY #0
  STY DR_LOOKED
  STY DR_I
  LDA (MCSP),Y
  STA DR_N
  LDY #2
  LDA (MCSP),Y
  STA DR_COL
  LDY #4
  LDA (MCSP),Y
  STA DR_ROW
  LSR A                 ; 64 * y + from
  LSR A
  STA DR_SPOT+1
  LDA DR_ROW
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A
  ASL A
  ORA DR_COL
  STA DR_SPOT
  CLC
  ADC #<GV_ground
  STA DR_GROUND
  LDA DR_SPOT+1
  ADC #>GV_ground
  STA DR_GROUND+1
  LDA DR_ROW            ; a row of sectors is 20 pages
  SEC
  SBC GV_camy
  ASL A
  ASL A
  STA DR_TEMP
  ASL A
  ASL A
  ADC DR_TEMP
  STA DR_TO+1
  LDA DR_COL
  SEC
  SBC GV_camx
  CMP #DR_SIDE          ; from the 16th on it is a page more
  BCC dr_left
  INC DR_TO+1
dr_left:
  ASL A
  ASL A
  ASL A
  ASL A
  STA DR_TO
  LDA DR_SPOT           ; what is known, and which cities
  STA DR_OFF
  LDA DR_SPOT+1
  STA DR_OFF+1
  LDA #DR_STORE
  STA DR_BANK
  LDA DR_N
  STA DR_LEN
  LDA #0
  STA DR_LEN+1
  LDA #<GV_row_known
  STA DR_MAIN
  LDA #>GV_row_known
  STA DR_MAIN+1
  LDA #1
  STA DR_CMD
  LDA DR_SPOT+1
  CLC
  ADC #DR_CITIES
  STA DR_OFF+1
  LDA #<GV_row_city
  STA DR_MAIN
  LDA #>GV_row_city
  STA DR_MAIN+1
  LDA #1
  STA DR_CMD
  LDA #0
  STA dr_netted
  LDA #255              ; the row itself, from the sector before the first one
  TAY
  LDX #0
  JSR dr_net

dr_sector:
  LDX DR_I
  LDA GV_row_known,X
  STA DR_KNOWN
  AND #7
  BIT DR_KNOWN
  BPL dr_land
  TAX                   ; worked on
  LDA dr_worked,X
dr_land:
  JSR dr_put
  LDA DR_KNOWN
  BEQ dr_cursor         ; black, and nothing on it
  AND #DR_CITY
  BNE dr_has_city
  LDX DR_I
  LDA dr_mid+1,X
  BEQ dr_rich
  JSR dr_road
dr_rich:
  LDA DR_KNOWN
  AND #DR_RICH
  BEQ dr_who
  LDA #DR_PRICH
  JSR dr_put
  JMP dr_who
dr_has_city:
  LDX DR_I
  LDA GV_row_city,X
  JSR dr_people
  LDY DR_WHO
  LDA GV_people_city,Y
  JSR dr_put
dr_who:
  LDY DR_I
  LDA (DR_GROUND),Y
  AND #DR_UNIT
  BEQ dr_cursor
  LDA DR_KNOWN
  AND #DR_CITY
  BNE dr_guard
  JSR dr_find
  BCS dr_cursor
  LDY DR_WHO            ; a unit: what the person has is always in sight
  BEQ dr_unit
  JSR dr_sees
  BEQ dr_cursor
dr_unit:
  LDX DR_TEMP
  JSR dr_place
  LDY DR_WHO
  LDA GV_people_units,Y
  LDY #2
  CLC
  ADC (FA_AT),Y
  JSR dr_put
  JMP dr_cursor
dr_guard:
  LDY DR_WHO
  BEQ dr_guarded
  JSR dr_sees
  BEQ dr_cursor
  LDY DR_WHO
dr_guarded:
  LDA GV_people_city,Y
  CLC
  ADC #1
  JSR dr_put

dr_cursor:
  LDA DR_SPOT
  CLC
  ADC DR_I
  TAX
  LDA DR_SPOT+1
  ADC #0
  CMP GV_here+1
  BNE dr_size
  CPX GV_here
  BNE dr_size
  LDA #DR_PCURS
  JSR dr_put
dr_size:
  LDA DR_KNOWN
  AND #DR_CITY
  BEQ dr_next
  JSR dr_number
dr_next:
  LDA DR_TO
  CLC
  ADC #DR_SIDE
  STA DR_TO
  BCC dr_same
  INC DR_TO+1
dr_same:
  INC DR_I
  LDA DR_I
  CMP DR_N
  BCS dr_done
  JMP dr_sector
dr_done:
  RTS

; The road in sector X, and how it goes on.
dr_road:
  LDA dr_netted
  BNE dr_straight
  INC dr_netted
  LDA #191              ; the rows above and below: 65 back and 63 on
  LDY #255
  LDX #DR_UP
  JSR dr_net
  LDA #63
  LDY #0
  LDX #DR_DOWN
  JSR dr_net
  LDX DR_I
dr_straight:
  LDA #0
  LDY dr_up+1,X
  BEQ dr_east
  ORA #1
dr_east:
  LDY dr_mid+2,X
  BEQ dr_south
  ORA #2
dr_south:
  LDY dr_down+1,X
  BEQ dr_west
  ORA #4
dr_west:
  LDY dr_mid,X
  BEQ dr_joined
  ORA #8
dr_joined:
  PHA
  CLC
  ADC #DR_PROADS
  JSR dr_put
  PLA
  TAY                   ; a corner only when neither of the two beside it has a road
  LDA #0
  STA DR_TEMP
  LDX DR_I
  LDA dr_up+2,X
  BEQ dr_southeast
  TYA
  AND #3
  BNE dr_southeast
  INC DR_TEMP
dr_southeast:
  LDA dr_down+2,X
  BEQ dr_southwest
  TYA
  AND #6
  BNE dr_southwest
  LDA DR_TEMP
  ORA #2
  STA DR_TEMP
dr_southwest:
  LDA dr_down,X
  BEQ dr_northwest
  TYA
  AND #12
  BNE dr_northwest
  LDA DR_TEMP
  ORA #4
  STA DR_TEMP
dr_northwest:
  LDA dr_up,X
  BEQ dr_corners
  TYA
  AND #9
  BNE dr_corners
  LDA DR_TEMP
  ORA #8
  STA DR_TEMP
dr_corners:
  LDA DR_TEMP
  BEQ dr_no_corner
  CLC
  ADC #DR_PCORN
  JMP dr_put
dr_no_corner:
  RTS

; Where roads and cities are in a row, from the sector at DR_SPOT + Y:A on, two more than
; are drawn: into dr_mid + X, not 0 when there is one.
dr_net:
  CLC
  ADC DR_SPOT
  STA DR_AT
  TYA
  ADC DR_SPOT+1
  STA DR_AT+1
  STA DR_BITS+1
  LDA DR_AT             ; the byte of roads is the eighth part
  LSR DR_BITS+1
  ROR A
  LSR DR_BITS+1
  ROR A
  LSR DR_BITS+1
  ROR A
  CLC
  ADC #<GV_roads
  STA DR_BITS
  LDA DR_BITS+1
  ADC #>GV_roads
  STA DR_BITS+1
  LDA DR_AT
  AND #7
  STA DR_TEMP
  LDA DR_AT
  CLC
  ADC #<GV_ground
  STA DR_AT
  LDA DR_AT+1
  ADC #>GV_ground
  STA DR_AT+1
  LDA #8
  SEC
  SBC DR_TEMP
  STA DR_LEFT
  LDY #0
  LDA (DR_BITS),Y
  LDY DR_TEMP
  BEQ dr_shifted
dr_shift:
  LSR A
  DEY
  BNE dr_shift
dr_shifted:
  STA DR_BYTE
  LDA DR_N
  CLC
  ADC #2
  STA DR_TEMP
  LDY #0
dr_one:
  LDA (DR_AT),Y
  AND #DR_CITY
  LSR DR_BYTE
  BCC dr_none
  ORA #DR_ROAD
dr_none:
  STA dr_mid,X
  INX
  DEC DR_LEFT
  BNE dr_more_bits
  STY DR_LEFT
  LDY #0
  INC DR_BITS
  BNE dr_same_page
  INC DR_BITS+1
dr_same_page:
  LDA (DR_BITS),Y
  STA DR_BYTE
  LDY DR_LEFT
  LDA #8
  STA DR_LEFT
dr_more_bits:
  INY
  CPY DR_TEMP
  BNE dr_one
  RTS

; The pictures of worked land, by terrain.
dr_worked:
  .byte 0, 1, 10, 11, 12, 5, 13, 14
dr_netted:              ; the rows above and below are there
  .byte 0
; Three rows of 22.
DR_UP    = 22
DR_DOWN  = 44
dr_mid:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
dr_up:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
dr_down:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0

; Picture A at DR_TO.
dr_put:
  CLC
  ADC #DR_PICS
  STA DR_OFF+1
  LDX #0
  STX DR_OFF
  STX DR_KEY
  STX DR_SSTR+1
  STX DR_LEN+1
  INX
  STX DR_BANK
  STX DR_DSTR+1
  INX
  STX DR_DBANK          ; DR_PAGE
  LDA #DR_SIDE
  STA DR_ROWS
  STA DR_SSTR
  STA DR_LEN
  LDA #$40
  STA DR_DSTR
  LDA DR_TO
  STA DR_DST
  LDA DR_TO+1
  STA DR_DST+1
  LDA #8
  STA DR_CMD
  RTS

; DR_WHO = the people of a known city.
dr_people:
  ASL A
  ROL A
  ROL A
  ROL A
  AND #7
  STA DR_WHO
  RTS

; Not zero when the person sees the sector now.
dr_sees:
  LDA DR_N              ; a look at one sector is quicker than at the whole row
  CMP #1
  BNE dr_sees_row
  LDA DR_COL
  STA FA_X
  LDA DR_ROW
  STA FA_Y
  JSR fa_sees
  LDA MCAC
  RTS
dr_sees_row:
  LDA DR_LOOKED
  BNE dr_seen
  INC DR_LOOKED
  LDA #<GV_sight
  STA FA_LINE
  LDA #>GV_sight
  STA FA_LINE+1
  LDA DR_ROW
  STA FA_Y
  JSR sr_row
dr_seen:
  LDA DR_COL
  CLC
  ADC DR_I
  TAX
  LDA GV_sight,X
  RTS

; The unit in the sector: DR_TEMP = its number, and DR_WHO = its people. Carry set when
; there is none. The one in the hand comes before others.
dr_find:
  LDA DR_SPOT
  CLC
  ADC DR_I
  STA FA_X
  LDA DR_SPOT+1
  ADC #0
  STA FA_Y
  LDX GV_hand
  CPX #255
  BEQ dr_any
  JSR dr_place
  LDY #0
  LDA (FA_AT),Y
  CMP FA_X
  BNE dr_any
  INY
  LDA (FA_AT),Y
  CMP FA_Y
  BNE dr_any
  LDX GV_hand
  JMP dr_is
dr_any:
  JSR fa_any
dr_is:
  STX DR_TEMP
  CPX #255
  BEQ dr_nobody
  TXA
  LSR A
  LSR A
  LSR A
  LSR A
  LSR A
  STA DR_WHO
  CLC
  RTS
dr_nobody:
  SEC
  RTS

; FA_AT = the place of unit X, eight bytes each.
dr_place:
  TXA
  LDY #0
  STY FA_AT+1
  ASL A
  ROL FA_AT+1
  ASL A
  ROL FA_AT+1
  ASL A
  ROL FA_AT+1
  CLC
  ADC #<GV_units
  STA FA_AT
  LDA FA_AT+1
  ADC #>GV_units
  STA FA_AT+1
  RTS

; The size of the city in the lower right corner, at most 31.
dr_number:
  LDX DR_I
  LDA GV_row_city,X
  AND #31
  LDX #32               ; a blank
dr_tens:
  CMP #10
  BCC dr_ones
  SBC #10
  CPX #32
  BNE dr_more
  LDX #$30
dr_more:
  INX
  BNE dr_tens
dr_ones:
  ORA #$30
  STX dr_digits
  STA dr_digits+1
  LDA DR_COL            ; x, 8 pixels into the sector
  CLC
  ADC DR_I
  SEC
  SBC GV_camx
  LDX #0
  STX MCACH
  ASL A
  ASL A
  ASL A
  ASL A
  ROL MCACH
  ORA #8
  STA MCAC
  JSR MCPUSH
  LDA DR_ROW
  SEC
  SBC GV_camy
  ASL A
  ASL A
  ASL A
  ASL A
  ORA #10
  STA MCAC
  LDA #0
  STA MCACH
  JSR MCPUSH
  LDA #<dr_digits
  STA MCAC
  LDA #>dr_digits
  STA MCACH
  JSR MCPUSH
  LDA #DR_TEXT
  STA MCAC
  LDA #0
  STA MCACH
  JSR MCPUSH
  LDA #8
  JSR F_text_small
  LDA #8
  JMP MCDROP
dr_digits:
  .byte 32, 32, 0
