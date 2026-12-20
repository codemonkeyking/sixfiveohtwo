; go65.asm - the memory manager from mini-C (ADR 0090).
;
; unsigned char mm_stash(main, bank, off, len): main memory to aux bank 1-3.
; unsigned char mm_fetch(main, bank, off, len): aux bank back to main memory.
; Both return 0 when the bank was accepted and non-zero when it was refused
; (ADR 0067). The arguments are on the soft stack: len at MCSP, off at
; MCSP+2, bank at MCSP+4 and main at MCSP+6.

MCMMMAIN = $D080
MCMMOFF  = $D082
MCMMBANK = $D084
MCMMLEN  = $D085
MCMMCMD  = $D087

MCMM:
  LDY #$00
  LDA (MCSP),Y
  STA MCMMLEN
  INY
  LDA (MCSP),Y
  STA MCMMLEN+1
  INY
  LDA (MCSP),Y
  STA MCMMOFF
  INY
  LDA (MCSP),Y
  STA MCMMOFF+1
  INY
  LDA (MCSP),Y
  STA MCMMBANK
  INY
  INY
  LDA (MCSP),Y
  STA MCMMMAIN
  INY
  LDA (MCSP),Y
  STA MCMMMAIN+1
  TXA
  STA MCMMCMD
  LDA MCMMCMD
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

F_mm_stash:
  LDX #$00
  BEQ MCMM
F_mm_fetch:
  LDX #$01
  BNE MCMM
