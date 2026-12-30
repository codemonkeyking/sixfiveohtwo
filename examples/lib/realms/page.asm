; page.asm: rows of the map as they look on the page of realms.
;
;     void dress(unsigned char* cells, unsigned char* colors, unsigned char rows);
;     void muster(unsigned char* cells, unsigned first, unsigned size);

FP_CELL = $D8           ; two bytes each
FP_INK  = $DA
FP_ROWS = $DC
FP_FROM = $DA           ; the first sector, two bytes
FP_SIZE = $DC           ; how many, two bytes
FP_ARMY = $DE           ; two bytes
FP_AT   = $E0           ; two bytes
FP_X    = $E2
BYTES   = 8             ; of an army: its sector, its men, and more
FP_LAST = 504           ; where the last of 64 armies is
INKS    = 2             ; pages from the signs to the colors
WIDTH   = 64            ; of a row,
LAST    = 63            ; and its last sector

; Replace the bytes of so many rows by their signs, and write their colors, as
; glyphs[] and inks[] say.
F_dress:
  LDY #0
  LDA (MCSP),Y
  STA FP_ROWS
  LDY #2
  LDA (MCSP),Y
  STA FP_INK
  INY
  LDA (MCSP),Y
  STA FP_INK+1
  INY
  LDA (MCSP),Y
  STA FP_CELL
  INY
  LDA (MCSP),Y
  STA FP_CELL+1
fp_row:
  LDY #LAST
fp_cell:
  LDA (FP_CELL),Y
  TAX
  LDA GV_glyphs,X
  STA (FP_CELL),Y
  LDA GV_inks,X
  STA (FP_INK),Y
  DEY
  BPL fp_cell
  LDA FP_CELL
  CLC
  ADC #WIDTH
  STA FP_CELL
  BCC fp_ink
  INC FP_CELL+1
fp_ink:
  LDA FP_INK
  CLC
  ADC #WIDTH
  STA FP_INK
  BCC fp_next
  INC FP_INK+1
fp_next:
  DEC FP_ROWS
  BNE fp_row
  RTS

; Put the signs of the armies in sight into rows that dress() has made, whose colors
; follow after 512 bytes. It begins with the last army, as the first of a sector is
; the one to show.
F_muster:
  LDY #5
fp_take:
  LDA (MCSP),Y          ; size, first and cells, from below
  STA FP_AT,Y
  DEY
  BPL fp_take
  LDA FP_AT
  STA FP_SIZE
  LDA FP_AT+1
  STA FP_SIZE+1
  LDA FP_AT+2
  STA FP_FROM
  LDA FP_AT+3
  STA FP_FROM+1
  LDA FP_AT+4
  STA FP_CELL
  LDA FP_AT+5
  STA FP_CELL+1
  LDA #<GV_armies
  CLC
  ADC #<FP_LAST
  STA FP_ARMY
  LDA #>GV_armies
  ADC #>FP_LAST
  STA FP_ARMY+1
  LDX #63
fp_army:
  LDA GV_seen,X
  BEQ fp_other
  LDY #2                ; its men
  LDA (FP_ARMY),Y
  INY
  ORA (FP_ARMY),Y
  BEQ fp_other
  LDY #0                ; its sector, from the first
  LDA (FP_ARMY),Y
  SEC
  SBC FP_FROM
  STA FP_AT
  INY
  LDA (FP_ARMY),Y
  SBC FP_FROM+1
  STA FP_AT+1
  LDA FP_AT
  CMP FP_SIZE
  LDA FP_AT+1
  SBC FP_SIZE+1
  BCS fp_other
  LDA FP_AT
  ADC FP_CELL           ; the carry is clear
  STA FP_AT
  LDA FP_AT+1
  ADC FP_CELL+1
  STA FP_AT+1
  STX FP_X
  TXA                   ; its realm
  LSR A
  LSR A
  LSR A
  LSR A
  TAX
  LDY #0
  LDA GV_signs,X
  STA (FP_AT),Y
  LDA FP_AT+1
  CLC
  ADC #INKS
  STA FP_AT+1
  LDA GV_sign_inks,X
  STA (FP_AT),Y
  LDX FP_X
fp_other:
  LDA FP_ARMY
  SEC
  SBC #BYTES
  STA FP_ARMY
  BCS fp_same
  DEC FP_ARMY+1
fp_same:
  DEX
  BPL fp_army
  RTS
