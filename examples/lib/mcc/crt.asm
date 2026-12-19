; crt.asm - mini-C startup, soft stack, and call helpers (ADR 0086).
;
; The first include in every program mcc writes. It loads at $0800, sets the
; soft stack, calls F_main, and returns to the shell with RTS.
;
; Calling convention. The soft stack grows down from $D000 and holds 16-bit
; words. The caller pushes the arguments left to right, loads A with their
; count, and JSRs F_name; the first argument ends up highest and the last
; one at MCSP. The caller then drops 2 * count bytes. The callee leaves its
; result in MCAC. A user function runs MCENTER with its locals size and
; leaves with MCLEAVE, so its frame from MCFP upward is: locals, saved MCFP,
; arguments. Zero page $C0-$CF belongs to this runtime, as for cc65 programs
; (ADR 0071).

MCSP    = $C0 ; soft stack pointer (hi at $C1)
MCFP    = $C2 ; frame pointer (hi at $C3)
MCAC    = $C4 ; accumulator: expression value and return value (hi at $C5)
MCACH   = $C5
MCT0    = $C6 ; temporaries, 16 bits each: MCT0 $C6, MCT1 $C8, then single bytes
MCT1    = $C8
MCT2    = $CA
MCT3    = $CB
MCT4    = $CC
MCT5    = $CD
MCT6    = $CE
MCOUT   = $FDED ; kernal COUT

* = $0800
MCSTART:
  LDA #$00
  STA MCSP
  STA MCFP
  STA MCFP+1
  LDA #$D0
  STA MCSP+1
  JSR F_main
  RTS

; MCPUSH pushes MCAC on the soft stack.
MCPUSH:
  SEC
  LDA MCSP
  SBC #$02
  STA MCSP
  BCS MCPUS1
  DEC MCSP+1
MCPUS1:
  LDY #$00
  LDA MCAC
  STA (MCSP),Y
  INY
  LDA MCACH
  STA (MCSP),Y
  RTS

; MCDROP drops A bytes from the soft stack.
MCDROP:
  CLC
  ADC MCSP
  STA MCSP
  BCC MCDRO1
  INC MCSP+1
MCDRO1:
  RTS

; MCADD sets MCAC to the pushed word plus MCAC and drops the word.
MCADD:
  LDY #$00
  CLC
  LDA (MCSP),Y
  ADC MCAC
  STA MCAC
  INY
  LDA (MCSP),Y
  ADC MCACH
  STA MCACH
  LDA #$02
  JMP MCDROP

; MCSUB sets MCAC to the pushed word minus MCAC and drops the word.
MCSUB:
  LDY #$00
  SEC
  LDA (MCSP),Y
  SBC MCAC
  STA MCAC
  INY
  LDA (MCSP),Y
  SBC MCACH
  STA MCACH
  LDA #$02
  JMP MCDROP

; MCNEG negates MCAC.
MCNEG:
  SEC
  LDA #$00
  SBC MCAC
  STA MCAC
  LDA #$00
  SBC MCACH
  STA MCACH
  RTS

; MCENTER starts a frame of A bytes of locals: it pushes MCFP, reserves the
; locals, and points MCFP at them.
MCENTER:
  PHA
  SEC
  LDA MCSP
  SBC #$02
  STA MCSP
  BCS MCENT1
  DEC MCSP+1
MCENT1:
  LDY #$00
  LDA MCFP
  STA (MCSP),Y
  INY
  LDA MCFP+1
  STA (MCSP),Y
  PLA
  STA MCT0
  SEC
  LDA MCSP
  SBC MCT0
  STA MCSP
  BCS MCENT2
  DEC MCSP+1
MCENT2:
  LDA MCSP
  STA MCFP
  LDA MCSP+1
  STA MCFP+1
  RTS

; MCLEAVE ends a frame of A bytes of locals: it restores MCFP and drops the
; frame, leaving the arguments for the caller to drop.
MCLEAVE:
  CLC
  ADC MCFP
  STA MCSP
  LDA MCFP+1
  ADC #$00
  STA MCSP+1
  LDY #$00
  LDA (MCSP),Y
  STA MCFP
  INY
  LDA (MCSP),Y
  STA MCFP+1
  LDA #$02
  JMP MCDROP

; MCPUTC prints A with COUT; a line feed ($0A) prints as a new line.
MCPUTC:
  CMP #$0A
  BNE MCPUT1
  LDA #$0D
MCPUT1:
  JMP MCOUT
