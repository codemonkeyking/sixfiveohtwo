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

; The operator helpers combine the word the caller pushed (the left operand)
; with MCAC (the right operand), drop the word, and leave the result in MCAC
; (ADR 0087).

; MCPOPL moves the pushed word to MCT0 and drops it.
MCPOPL:
  LDY #$00
  LDA (MCSP),Y
  STA MCT0
  INY
  LDA (MCSP),Y
  STA MCT0+1
  LDA #$02
  JMP MCDROP

MCAND:
  JSR MCPOPL
  LDA MCT0
  AND MCAC
  STA MCAC
  LDA MCT0+1
  AND MCACH
  STA MCACH
  RTS

MCOR:
  JSR MCPOPL
  LDA MCT0
  ORA MCAC
  STA MCAC
  LDA MCT0+1
  ORA MCACH
  STA MCACH
  RTS

MCXOR:
  JSR MCPOPL
  LDA MCT0
  EOR MCAC
  STA MCAC
  LDA MCT0+1
  EOR MCACH
  STA MCACH
  RTS

; MCCOM is bitwise ~ on MCAC.
MCCOM:
  LDA MCAC
  EOR #$FF
  STA MCAC
  LDA MCACH
  EOR #$FF
  STA MCACH
  RTS

; MCBOOL makes MCAC 1 when it is not zero, else 0.
MCBOOL:
  LDA MCAC
  ORA MCACH
  BEQ MCBOO1
  LDA #$01
MCBOO1:
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

; MCLNOT is logical ! on MCAC.
MCLNOT:
  LDA MCAC
  ORA MCACH
  BEQ MCLNO1
  LDA #$00
  BEQ MCLNO2
MCLNO1:
  LDA #$01
MCLNO2:
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

; MCFALSE and MCTRUE set MCAC to 0 and 1.
MCFALSE:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCTRUE:
  LDA #$01
  STA MCAC
  LDA #$00
  STA MCACH
  RTS

; Signed compares. MCLT is left < right, MCGT is left > right.
MCLT:
  JSR MCPOPL
  LDA MCT0
  CMP MCAC
  LDA MCT0+1
  SBC MCACH
  BVC MCLT1
  EOR #$80
MCLT1:
  BMI MCTRUE
  BPL MCFALSE

MCGT:
  JSR MCPOPL
  LDA MCAC
  CMP MCT0
  LDA MCACH
  SBC MCT0+1
  BVC MCGT1
  EOR #$80
MCGT1:
  BMI MCTRUE
  BPL MCFALSE

MCLE:
  JSR MCGT
  JMP MCLNOT

MCGE:
  JSR MCLT
  JMP MCLNOT

MCEQ:
  JSR MCPOPL
  LDA MCT0
  CMP MCAC
  BNE MCFALSE
  LDA MCT0+1
  CMP MCACH
  BNE MCFALSE
  BEQ MCTRUE

MCNE:
  JSR MCEQ
  JMP MCLNOT

; Pointers and memory (ADR 0088).

; MCFPADD sets MCAC to the frame pointer plus A: the address of a slot.
MCFPADD:
  CLC
  ADC MCFP
  STA MCAC
  LDA MCFP+1
  ADC #$00
  STA MCACH
  RTS

; MCDBL doubles MCAC, to scale an index by the size of an int.
MCDBL:
  ASL MCAC
  ROL MCACH
  RTS

; MCHALF halves MCAC, keeping the sign: the distance of two int pointers.
MCHALF:
  LDA MCACH
  CMP #$80
  ROR MCACH
  ROR MCAC
  RTS

; MCLOW keeps only the low byte of MCAC.
MCLOW:
  LDA #$00
  STA MCACH
  RTS

; MCADDS sets MCAC to the pushed int, doubled, plus MCAC: n + p for int *p.
MCADDS:
  JSR MCPOPL
  ASL MCT0
  ROL MCT0+1
  CLC
  LDA MCT0
  ADC MCAC
  STA MCAC
  LDA MCT0+1
  ADC MCACH
  STA MCACH
  RTS

; MCLDB and MCLDW replace the address in MCAC with the byte or word there.
MCLDB:
  LDA MCAC
  STA MCT0
  LDA MCACH
  STA MCT0+1
  LDY #$00
  LDA (MCT0),Y
  STA MCAC
  STY MCACH
  RTS

MCLDW:
  LDA MCAC
  STA MCT0
  LDA MCACH
  STA MCT0+1
  LDY #$00
  LDA (MCT0),Y
  STA MCT1
  INY
  LDA (MCT0),Y
  STA MCACH
  LDA MCT1
  STA MCAC
  RTS

; MCSTB and MCSTW store MCAC at the address pushed under it and drop it. A
; byte store leaves MCAC as that byte.
MCSTB:
  JSR MCPOPL
  LDY #$00
  LDA MCAC
  STA (MCT0),Y
  STY MCACH
  RTS

MCSTW:
  JSR MCPOPL
  LDY #$00
  LDA MCAC
  STA (MCT0),Y
  INY
  LDA MCACH
  STA (MCT0),Y
  RTS

; Unsigned compares, for pointers: left < right, left > right, and so on.
MCULT:
  JSR MCPOPL
  LDA MCT0
  CMP MCAC
  LDA MCT0+1
  SBC MCACH
  BCC MCULT1
  JMP MCFALSE
MCULT1:
  JMP MCTRUE

MCUGT:
  JSR MCPOPL
  LDA MCAC
  CMP MCT0
  LDA MCACH
  SBC MCT0+1
  BCC MCUGT1
  JMP MCFALSE
MCUGT1:
  JMP MCTRUE

MCULE:
  JSR MCUGT
  JMP MCLNOT

MCUGE:
  JSR MCULT
  JMP MCLNOT

; MCMUL is left * right, the low 16 bits (the same signed or unsigned).
MCMUL:
  JSR MCPOPL
  LDA #$00
  STA MCT1
  STA MCT1+1
  LDA #$10
  STA MCT2
MCMUL1:
  LSR MCACH
  ROR MCAC
  BCC MCMUL2
  CLC
  LDA MCT1
  ADC MCT0
  STA MCT1
  LDA MCT1+1
  ADC MCT0+1
  STA MCT1+1
MCMUL2:
  ASL MCT0
  ROL MCT0+1
  DEC MCT2
  BNE MCMUL1
  LDA MCT1
  STA MCAC
  LDA MCT1+1
  STA MCACH
  RTS

; MCDIVM divides the magnitudes: quotient in MCT0, remainder in MCT1, MCT3
; and MCT4 hold the quotient's and the remainder's sign (bit 7). Carry is
; set, and nothing done, when the divisor is zero.
MCDIVM:
  LDA MCAC
  ORA MCACH
  BNE MCDM1
  SEC
  RTS
MCDM1:
  LDA MCT0+1
  AND #$80
  STA MCT4
  LDA MCACH
  AND #$80
  EOR MCT4
  STA MCT3
  LDA MCT0+1
  BPL MCDM2
  SEC
  LDA #$00
  SBC MCT0
  STA MCT0
  LDA #$00
  SBC MCT0+1
  STA MCT0+1
MCDM2:
  LDA MCACH
  BPL MCDM3
  JSR MCNEG
MCDM3:
  LDA #$00
  STA MCT1
  STA MCT1+1
  LDA #$10
  STA MCT2
MCDM4:
  ASL MCT0
  ROL MCT0+1
  ROL MCT1
  ROL MCT1+1
  SEC
  LDA MCT1
  SBC MCAC
  TAX
  LDA MCT1+1
  SBC MCACH
  BCC MCDM5
  STA MCT1+1
  STX MCT1
  INC MCT0
MCDM5:
  DEC MCT2
  BNE MCDM4
  CLC
  RTS

; MCDIV is left / right, truncated toward zero; a zero divisor gives 0.
MCDIV:
  JSR MCPOPL
  JSR MCDIVM
  BCS MCDIV0
  LDA MCT0
  STA MCAC
  LDA MCT0+1
  STA MCACH
  LDA MCT3
  BPL MCDIV1
  JSR MCNEG
MCDIV1:
  RTS
MCDIV0:
  JMP MCFALSE

; MCMOD is left % right; it has the sign of the left operand, and 0 for a
; zero divisor.
MCMOD:
  JSR MCPOPL
  JSR MCDIVM
  BCS MCDIV0
  LDA MCT1
  STA MCAC
  LDA MCT1+1
  STA MCACH
  LDA MCT4
  BPL MCMOD1
  JSR MCNEG
MCMOD1:
  RTS

; MCSHL is left << right. A count of 16 or more, or a negative one, gives 0.
MCSHL:
  JSR MCPOPL
  LDA MCACH
  BNE MCSHL0
  LDA MCAC
  CMP #$10
  BCS MCSHL0
  TAX
  BEQ MCSHL2
MCSHL1:
  ASL MCT0
  ROL MCT0+1
  DEX
  BNE MCSHL1
MCSHL2:
  LDA MCT0
  STA MCAC
  LDA MCT0+1
  STA MCACH
  RTS
MCSHL0:
  JMP MCFALSE

; MCSHR is left >> right, arithmetic. A count of 16 or more, or a negative
; one, gives 0, or -1 when the left operand is negative.
MCSHR:
  JSR MCPOPL
  LDA MCACH
  BNE MCSHR0
  LDA MCAC
  CMP #$10
  BCS MCSHR0
  TAX
  BEQ MCSHR2
MCSHR1:
  LDA MCT0+1
  CMP #$80
  ROR MCT0+1
  ROR MCT0
  DEX
  BNE MCSHR1
MCSHR2:
  LDA MCT0
  STA MCAC
  LDA MCT0+1
  STA MCACH
  RTS
MCSHR0:
  LDA MCT0+1
  BPL MCSHL0
  LDA #$FF
  STA MCAC
  STA MCACH
  RTS
