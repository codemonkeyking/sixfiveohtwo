; game.asm - a loop of game.h (ADR 0177, ADR 0200).
;
; void find_clashes(void)    mark in clash each digit that a house of its cell has twice

SGCOUNT = $D8           ; how often each digit is in a house, up to $E1
SGLEFT  = $E2
SGTWICE = $E3
SGHOUSE = $E4

F_find_clashes:
  LDX #80
  LDA #$00
SGWIPE:
  STA GV_clash,X
  DEX
  BPL SGWIPE
  LDY #$00
SGEACH:
  STY SGHOUSE
  LDX #$09
  LDA #$00
  STA SGTWICE
SGZERO:
  STA SGCOUNT,X
  DEX
  BPL SGZERO
  LDA #$09
  STA SGLEFT
SGTALLY:
  LDX GV_houses,Y
  LDA GV_entry,X
  BEQ SGTALLY1
  TAX
  INC SGCOUNT,X
  LDA SGCOUNT,X
  CMP #$02
  BCC SGTALLY1
  STA SGTWICE
SGTALLY1:
  INY
  DEC SGLEFT
  BNE SGTALLY
  LDA SGTWICE
  BEQ SGNEXT
  LDY SGHOUSE
  LDA #$09
  STA SGLEFT
SGMARK:
  LDX GV_houses,Y
  LDA GV_entry,X
  TAX
  LDA SGCOUNT,X         ; 0 for an empty cell
  CMP #$02
  BCC SGMARK1
  LDX GV_houses,Y
  LDA #$01
  STA GV_clash,X
SGMARK1:
  INY
  DEC SGLEFT
  BNE SGMARK
SGNEXT:
  CPY #243
  BNE SGEACH
  RTS
