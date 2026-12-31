; sixsys.asm - the bank copies, file times and shell queue from mini-C (ADR 0090, 0123).
;
; unsigned char mm_stash(main, bank, off, len): main memory to aux bank 1-3.
; unsigned char mm_fetch(main, bank, off, len): aux bank back to main memory.
; Both return 0 when the bank was accepted and non-zero when it was refused
; (ADR 0067). The arguments are on the soft stack: len at MCSP, off at
; MCSP+2, bank at MCSP+4 and main at MCSP+6.

MCMMMAIN = $0880
MCMMOFF  = $0882
MCMMBANK = $0884
MCMMLEN  = $0885
MCMMCMD  = $0887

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

; ---- file times and the shell's command queue (ADR 0095)
MCSYSST = $D930
MCSYSQU = $D933

; int six_stat(char* path, char* buf): the last argument (buf) is at MCSP, path at
; MCSP+2. The OS leaves the time at MCIOBUF; this copies its four bytes.
F_six_stat:
  LDY #$00
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  LDY #$02
  LDA (MCSP),Y
  STA MCPATH
  INY
  LDA (MCSP),Y
  STA MCPATH+1
  JSR MCSYSST
  BCS MCGSBAD
  LDY #$03
MCGSST1:
  LDA MCIOBUF,Y
  STA (MCZA),Y
  DEY
  BPL MCGSST1
  JMP MCGSOK

; int six_queue(char* line)
F_six_queue:
  LDY #$00
  LDA (MCSP),Y
  STA MCPATH
  INY
  LDA (MCSP),Y
  STA MCPATH+1
  JSR MCSYSQU
  BCS MCGSBAD
MCGSOK:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCGSBAD:
  LDA #$FF
  STA MCAC
  STA MCACH
  RTS

; ---- another program in place of this one (ADR 0206)
MCSYSLD = $D927 ; SYSLOAD
MCENTRY = $AB
MCCHAIN = $D8   ; the program's own zero page: the image does not reach it

; int six_chain(char* path, char* line): line is at MCSP, path at MCSP+2. The loader
; checks the image before it writes, so what fails comes back here.
F_six_chain:
  JSR MCFCLOSEALL
  JSR MCOVCLOSE
  LDY #$00
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  INY
  LDA (MCSP),Y
  STA MCPATH
  INY
  LDA (MCSP),Y
  STA MCPATH+1
  LDX #$FF        ; X: where the first word ends
  LDY #$00
MCCHN1:
  LDA (MCZA),Y
  STA MCLINE,Y
  BEQ MCCHN2
  CMP #$20
  BNE MCCHN3
  CPX #$FF
  BNE MCCHN3
  TYA
  TAX
MCCHN3:
  INY
  BNE MCCHN1
MCCHN2:
  CPX #$FF
  BNE MCCHN4
  TYA
  TAX
MCCHN4:
  STX MCARGP
  LDA #>MCLINE
  STA MCARGP+1
  LDX #$0D
MCCHN5:
  LDA MCCHNGO,X
  STA MCCHAIN,X
  DEX
  BPL MCCHN5
  LDA MCSAVSP
  STA MCCHAIN+6
  JSR MCCHAIN
  JMP MCGSBAD

; What runs at MCCHAIN: the stack pointer is that of the program's start.
MCCHNGO:
  .byte $20, <MCSYSLD, >MCSYSLD ; JSR SYSLOAD
  .byte $B0, $06                ; BCS to the RTS
  .byte $A2, $00                ; LDX #MCSAVSP
  .byte $9A                     ; TXS
  .byte $6C, <MCENTRY, $00      ; JMP (MCENTRY)
  .byte $60, $00, $00           ; RTS
