; fast.asm: what the loops of realms call most. A sector is y * 64 + x.
;
;     unsigned roll(void);
;     unsigned char find(unsigned spot, unsigned char from, unsigned char to);
;     unsigned char apart(unsigned a, unsigned b);
;     unsigned yield(unsigned people, unsigned char by);
;     unsigned char in_sight(unsigned spot);

FA_AT   = $D8           ; an army, two bytes
FA_X    = $DA
FA_Y    = $DB
FA_NEAR = $DC
FA_FROM = $DD           ; the columns
FA_TO   = $DE
FA_ROW  = $DF           ; and rows that are near
FA_LAST = $E0
FA_WIDE = 64            ; sectors of a row,
FA_EAST = 63            ; its last one,
FA_SOUTH = 39           ; and the last row
FA_OWNER = $38          ; the bits of a sector's owner
FA_MINE = $08           ; and what they are for the person
ARMY    = 8             ; bytes of an army: its sector, its men, and more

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

; The first army with men in a sector, of those from one number up to another, or
; 255.
F_find:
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
  ADC #<GV_armies
  STA FA_AT
  LDA FA_AT+1
  ADC #>GV_armies
  STA FA_AT+1
  LDY #4
  LDA (MCSP),Y          ; the sector
  STA FA_X
  INY
  LDA (MCSP),Y
  STA FA_Y
  LDY #0
  LDA (MCSP),Y          ; to
  STA FA_NEAR
fa_army:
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
  INY
  ORA (FA_AT),Y
  BNE fa_found
fa_next:
  INX
  LDA FA_AT
  CLC
  ADC #ARMY
  STA FA_AT
  BCC fa_army
  INC FA_AT+1
  BNE fa_army
fa_none:
  LDX #255
fa_found:
  STX MCAC
  LDA #0
  STA MCACH
  RTS

; The column and row of the sector whose low byte is at (MCSP),Y, in FA_X and FA_Y.
fa_place:
  LDA (MCSP),Y
  AND #63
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

; people * by / 16, for a by of 4 bits: from its lowest bit on, halve what has come
; together and add the people. What is shifted out does not count.
F_yield:
  LDY #0
  LDA (MCSP),Y          ; by
  STA FA_NEAR
  LDY #2
  LDA (MCSP),Y
  STA FA_X
  INY
  LDA (MCSP),Y
  STA FA_Y
  LDA #0
  STA MCAC
  STA MCACH
  LDX #4
fa_bit:
  LSR FA_NEAR
  BCC fa_halve
  CLC
  LDA MCAC
  ADC FA_X
  STA MCAC
  LDA MCACH
  ADC FA_Y
  STA MCACH             ; the carry is the 17th bit
  ROR MCACH
  ROR MCAC
  DEX
  BNE fa_bit
  RTS
fa_halve:
  LSR MCACH
  ROR MCAC
  DEX
  BNE fa_bit
  RTS

; Whether the person has land, or an army with men, at most two sectors away.
F_in_sight:
  LDY #0
  STY MCAC
  STY MCACH
  JSR fa_place
  LDA FA_X
  CLC
  ADC #2
  CMP #FA_EAST
  BCC fa_to
  LDA #FA_EAST
fa_to:
  STA FA_TO
  LDA FA_X
  SEC
  SBC #2
  BCS fa_from
  LDA #0
fa_from:
  STA FA_FROM
  LDA FA_Y
  CLC
  ADC #2
  CMP #FA_SOUTH
  BCC fa_last
  LDA #FA_SOUTH
fa_last:
  STA FA_LAST
  LDA FA_Y
  SEC
  SBC #2
  BCS fa_first
  LDA #0
fa_first:
  STA FA_ROW
  STA FA_AT+1           ; row * 64, from 256 times that
  LDA #0
  LSR FA_AT+1
  ROR A
  LSR FA_AT+1
  ROR A
  CLC
  ADC #<GV_ground
  STA FA_AT
  LDA FA_AT+1
  ADC #>GV_ground
  STA FA_AT+1
fa_row:
  LDY FA_FROM
fa_cell:
  LDA (FA_AT),Y
  AND #FA_OWNER
  CMP #FA_MINE
  BEQ fa_seen
  CPY FA_TO
  INY
  BCC fa_cell
  LDA FA_ROW
  CMP FA_LAST
  BEQ fa_armies
  INC FA_ROW
  LDA FA_AT
  CLC
  ADC #FA_WIDE
  STA FA_AT
  BCC fa_row
  INC FA_AT+1
  BCS fa_row
fa_armies:
  LDA #<GV_armies
  STA FA_AT
  LDA #>GV_armies
  STA FA_AT+1
  LDX #16
fa_mine:
  LDY #2                ; its men
  LDA (FA_AT),Y
  INY
  ORA (FA_AT),Y
  BEQ fa_far
  LDY #0
  LDA (FA_AT),Y
  AND #FA_EAST
  SEC
  SBC FA_X
  CLC
  ADC #2                ; from 0 to 4 is near
  CMP #5
  BCS fa_far
  LDA (FA_AT),Y         ; its row
  ASL A
  ROL A
  ROL A
  AND #3
  STA FA_NEAR
  INY
  LDA (FA_AT),Y
  ASL A
  ASL A
  ORA FA_NEAR
  SEC
  SBC FA_Y
  CLC
  ADC #2
  CMP #5
  BCC fa_seen
fa_far:
  LDA FA_AT
  CLC
  ADC #ARMY
  STA FA_AT
  BCC fa_more
  INC FA_AT+1
fa_more:
  DEX
  BNE fa_mine
  RTS
fa_seen:
  INC MCAC
  RTS
