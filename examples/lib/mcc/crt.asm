; crt.asm - mini-C startup, soft stack, and call helpers (ADR 0086).
;
; The first include in every program mcc writes. It loads at $0A00, sets the
; soft stack, calls F_main, and returns to the shell with RTS.
;
; Calling convention. The soft stack grows down from $D000 and holds words and longs. The caller pushes the arguments left to right, loads A with their
; bytes in all, and JSRs F_name; the first argument ends up highest and the
; last one at MCSP. A long is 4 bytes, everything else 2.
; The caller then drops them. The callee leaves its result in MCAC (and MCHI
; for a long). A user function runs MCENTER with its locals size and
; leaves with MCLEAVE, so its frame from MCFP upward is: locals, saved MCFP,
; arguments. Zero page $C0-$CF belongs to this runtime (ADR 0071).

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
MCPRINT = $E400 ; kernal PRINT: the string at MCTXT
MCTXT   = $0E
; The library routines (string.asm, stdio.asm, ...) keep their own pointers in
; $D0-$D7, which the OS never uses (ADR 0090).
MCZA    = $D0
MCZB    = $D2
MCZC    = $D4
MCZD    = $D6
MCPATH  = $A0 ; OS: path pointer, file handle, open mode, byte count, error
MCFDNO  = $A2
MCOMODE = $A3
MCCOUNT = $A4
MCCOUNH = $A5
MCEXITS = $AD ; OS: the exit status, main's result or that of exit
MCARGP  = $AE ; OS: the command line after the command word
MCLINE  = $0600 ; OS: the typed line
MCARGS1 = $01 ; a space inside an argument (ADR 0156)
MCARGV  = $0700 ; argv: a page of OS memory, 127 pointers and the null (ADR 0128)
MCIOBUF = $0400
MCSYSOP = $D900
MCSYSRD = $D903
MCSYSWR = $D906
MCSYSCL = $D909
MCSYSRM = $D92A
MCSYSRN = $D92D
MCOVBASE = $7800
MCOVSIZE = $4000
MCSHELL  = $BB00 ; the resident shell starts here (ADR 0110)
MCMMMAIN = $0880
MCMMOFF = $0882
MCMMBANK = $0884
MCMMLEN = $0885
MCMMCMD = $0887

* = $0A00
MCSTART:
  TSX
  STX MCSAVSP
  LDA #$00
  STA MCSP
  STA MCFP
  STA MCFP+1
  LDA #$D0
  STA MCSP+1
; Zero the globals that follow the program: MCBSS bytes from MCEND.
  LDA #<MCEND
  STA MCT0
  LDA #>MCEND
  STA MCT0+1
  LDA #<MCBSS
  STA MCT1
  LDA #>MCBSS
  STA MCT1+1
; An overlay program must end below the window MCOVBASE (ADR 0091).
  LDA #MCOVSEGS
  BEQ MCOVOK
  CLC
  LDA MCT0
  ADC MCT1
  LDA MCT0+1
  ADC MCT1+1
  CMP #>MCOVBASE
  BCC MCOVOK
  LDX #$00
MCOVMSG:
  LDA MCOVTXT,X
  BEQ MCOVEND
  JSR MCPUTC
  INX
  BNE MCOVMSG
MCOVEND:
  RTS
MCOVTXT:
  .byte $6D, $63, $63, $3A, $20, $64, $61, $74, $61, $20, $72, $65, $61, $63, $68, $65, $73, $20, $74, $68, $65
  .byte $20, $6F, $76, $65, $72, $6C, $61, $79, $20, $77, $69, $6E, $64, $6F, $77, $0A, $00
MCOVOK:
; The program and its globals must end below the resident shell (ADR 0110).
  CLC
  LDA MCT0
  ADC MCT1
  LDA MCT0+1
  ADC MCT1+1
  CMP #>MCSHELL
  BCC MCSHOK
  LDX #$00
MCSHMSG:
  LDA MCSHTXT,X
  BEQ MCSHEND
  JSR MCPUTC
  INX
  BNE MCSHMSG
MCSHEND:
  RTS
MCSHTXT:
  .byte $6D, $63, $63, $3A, $20, $64, $61, $74, $61, $20, $72, $65, $61, $63, $68, $65, $73, $20, $74, $68, $65, $20, $73, $68, $65, $6C, $6C, $0A, $00
MCSHOK:
MCZERO:
  LDA MCT1
  ORA MCT1+1
  BEQ MCZDONE
  LDY #$00
  TYA
  STA (MCT0),Y
  INC MCT0
  BNE MCZERO1
  INC MCT0+1
MCZERO1:
  LDA MCT1
  BNE MCZERO2
  DEC MCT1+1
MCZERO2:
  DEC MCT1
  JMP MCZERO
MCZDONE:
  JSR MCOVOPEN    ; before anything writes MCIOBUF, which has the image's path
  JSR MCARGS
  LDA #$04
  JSR MCCALLMAIN
  LDA MCAC
  STA MCEXITS
  LDA #$04
  JSR MCDROP
  JSR MCFCLOSEALL
  JMP MCOVCLOSE

; MCSAVSP is the hardware stack pointer at entry, so exit can return to the
; shell from anywhere.
MCSAVSP:
  .byte $00

; MCARGS builds argc and argv from the typed line,
; and pushes argc, then argv, on the soft stack. argv[0] is a copy of the
; command word, then the words of the rest of the line, at most 126, split in
; place on spaces; the array ends with a null pointer.
MCARGS:
  LDX #$00
MCARG1:
  LDA MCLINE,X
  BEQ MCARG2
  CMP #$20
  BEQ MCARG2
  CPX #$1F
  BCS MCARG2
  CMP #MCARGS1
  BNE MCARG8
  LDA #$20
MCARG8:
  STA MCARGN,X
  INX
  BNE MCARG1
MCARG2:
  LDA #$00
  STA MCARGN,X
  LDA #<MCARGN
  STA MCARGV
  LDA #>MCARGN
  STA MCARGV+1
  LDA MCARGP
  STA MCT0
  LDA MCARGP+1
  STA MCT0+1
  LDX #$01
MCARG3:
  LDY #$00
  LDA (MCT0),Y
  BEQ MCARG6
  CMP #$20
  BNE MCARG4
  INC MCT0
  BNE MCARG3
  INC MCT0+1
  JMP MCARG3
MCARG4:
  CPX #$7F
  BCS MCARG6
  TXA
  ASL A
  TAY
  LDA MCT0
  STA MCARGV,Y
  LDA MCT0+1
  STA MCARGV+1,Y
  INX
MCARG5:
  LDY #$00
  LDA (MCT0),Y
  BEQ MCARG3
  CMP #$20
  BEQ MCARG7
  CMP #MCARGS1
  BNE MCARG9
  LDA #$20
  STA (MCT0),Y
MCARG9:
  INC MCT0
  BNE MCARG5
  INC MCT0+1
  JMP MCARG5
MCARG7:
  LDA #$00
  STA (MCT0),Y
  INC MCT0
  BNE MCARG3
  INC MCT0+1
  JMP MCARG3
MCARG6:
  TXA
  ASL A
  TAY
  LDA #$00
  STA MCARGV,Y
  STA MCARGV+1,Y
  STX MCAC
  LDA #$00
  STA MCACH
  JSR MCPUSH
  LDA #<MCARGV
  STA MCAC
  LDA #>MCARGV
  STA MCACH
  JMP MCPUSH

MCARGN:
  .byte $00, $00, $00, $00, $00, $00, $00, $00
  .byte $00, $00, $00, $00, $00, $00, $00, $00
  .byte $00, $00, $00, $00, $00, $00, $00, $00
  .byte $00, $00, $00, $00, $00, $00, $00, $00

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
MCANDD:
  LDA MCT0
  AND MCAC
  STA MCAC
  LDA MCT0+1
  AND MCACH
  STA MCACH
  RTS

MCOR:
  JSR MCPOPL
MCORD:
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
MCLTD:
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
MCGTD:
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
MCEQD:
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

; ---- Fused helpers (ADR 0091). mcc writes one of these instead of the four
; instructions that load MCAC, the push, or the test and jump. An inline word
; follows the JSR, so the helper takes it from the return address, and returns
; past it. MCZA and MCZB, the library's pointers, are free here.

; MCIW leaves the word after the caller's caller's JSR in MCAC and moves that
; return address past it, in place on the stack. It is called with JSR from a
; helper, so its own return address is on top. X is not kept.
MCIW:
  TSX
  LDA $0103,X
  STA MCZA
  CLC
  ADC #$02
  STA $0103,X
  LDA $0104,X
  STA MCZA+1
  ADC #$00
  STA $0104,X
  LDY #$01
  LDA (MCZA),Y
  STA MCAC
  INY
  LDA (MCZA),Y
  STA MCACH
  RTS

; MCPZ, MCPO, MCPB push 0, 1, or the byte in A; MCPK pushes the inline word.
; Each leaves the pushed value in MCAC, as MCPUSH does.
MCPZ:
  LDA #$00
  BEQ MCPB
MCPO:
  LDA #$01
MCPB:
  STA MCAC
  LDA #$00
  STA MCACH
  JMP MCPUSH
MCPK:
  JSR MCIW
  JMP MCPUSH

; MCKB sets MCAC to the byte in A; the MCxxB forms apply an operator to it.
MCKB:
  STA MCAC
  LDA #$00
  STA MCACH
  RTS
MCEQB:
  JSR MCKB
  JMP MCEQ
MCNEB:
  JSR MCKB
  JMP MCNE
MCLTB:
  JSR MCKB
  JMP MCLT
MCGTB:
  JSR MCKB
  JMP MCGT
MCLEB:
  JSR MCKB
  JMP MCLE
MCGEB:
  JSR MCKB
  JMP MCGE
MCADDB:
  JSR MCKB
  JMP MCADD
MCSUBB:
  JSR MCKB
  JMP MCSUB
MCMULB:
  JSR MCKB
  JMP MCMUL
MCANDB:
  JSR MCKB
  JMP MCAND
MCORB:
  JSR MCKB
  JMP MCOR

MCSTBB:
  JSR MCKB
  JMP MCSTB

; MCMVW and MCMVB move the left side from MCAC to MCT0 and load the local word or
; byte at frame offset Y, for the MCxxD forms.
MCMVW:
  JSR MCMV
  JMP MCLVW
MCMVB:
  JSR MCMV
  JMP MCLVB
MCMV:
  LDA MCAC
  STA MCT0
  LDA MCACH
  STA MCT0+1
  RTS
MCADDD:
  LDA MCT0
  LDX MCT0+1
  JMP MCADAX
MCSUBD:
  SEC
  LDA MCT0
  SBC MCAC
  STA MCAC
  LDA MCT0+1
  SBC MCACH
  STA MCACH
  RTS
MCNED:
  JSR MCEQD
  JMP MCLNOT
MCLED:
  JSR MCGTD
  JMP MCLNOT
MCGED:
  JSR MCLTD
  JMP MCLNOT

; These go through the pointer in the local at frame offset Y, X bytes past
; where it points: MCPLW and MCPLB load a word or byte from there, MCPSW and
; MCPSB store MCAC there, MCPLA loads the address, and MCPIX adds it to MCAC.
MCPLW:
  JSR MCPTR
  LDA (MCT0),Y
  STA MCAC
  INY
  LDA (MCT0),Y
  STA MCACH
  RTS
MCPLB:
  JSR MCPTR
  LDA (MCT0),Y
  STA MCAC
  LDA #$00
  STA MCACH
  RTS
MCPSW:
  JSR MCPTR
  LDA MCAC
  STA (MCT0),Y
  INY
  LDA MCACH
  STA (MCT0),Y
  RTS
MCPSB:
  JSR MCPTR
  LDA MCAC
  STA (MCT0),Y
  RTS
MCPTR:
  LDA (MCFP),Y
  STA MCT0
  INY
  LDA (MCFP),Y
  STA MCT0+1
  TXA
  TAY
  RTS
MCPLA:
  LDA #$00
  STA MCAC
  STA MCACH
MCPIX:
  JSR MCPTR
  TXA
  LDX #$00
  JSR MCADAX
  LDA MCT0
  LDX MCT0+1
  JMP MCADAX

; The MCxxC forms take the left side from MCAC, where nothing was pushed, and
; the byte in A as the right side.
MCADDC:
  CLC
  ADC MCAC
  STA MCAC
  BCC MCADDC1
  INC MCACH
MCADDC1:
  RTS
MCSUBC:
  STA MCT0
  SEC
  LDA MCAC
  SBC MCT0
  STA MCAC
  BCS MCADDC1
  DEC MCACH
  RTS
MCANDC:
  AND MCAC
  JMP MCKB
MCORC:
  ORA MCAC
  STA MCAC
  RTS
MCEQC:
  CMP MCAC
  BNE MCNO
  LDA MCACH
  BNE MCNO
MCYES:
  JMP MCTRUE
MCNEC:
  CMP MCAC
  BNE MCYES
  LDA MCACH
  BNE MCYES
MCNO:
  JMP MCFALSE
MCGEC:
  JSR MCLTC
  JMP MCLNOT
MCLTC:
  STA MCT0
  LDA MCACH
  BMI MCYES
  BNE MCNO
  LDA MCAC
  CMP MCT0
  BCC MCYES
  BCS MCNO
MCLEC:
  JSR MCGTC
  JMP MCLNOT
MCGTC:
  LDX MCACH
  BMI MCNO
  BNE MCYES
  CMP MCAC
  BCC MCYES
  BCS MCNO
MCMULC:
  LDX MCAC
  STX MCT0
  LDX MCACH
  STX MCT0+1
  JSR MCKB
  JMP MCMULD
; MCSTBC stores the byte in A at the address in MCAC.
MCSTBC:
  PHA
  LDA MCAC
  STA MCT0
  LDA MCACH
  STA MCT0+1
  LDY #$00
  PLA
  STA (MCT0),Y
  STA MCAC
  STY MCACH
  RTS

; MCKW sets MCAC to the word in A and X, low byte in A, and MCADAX adds it.
MCADAX:
  CLC
  ADC MCAC
  STA MCAC
  TXA
  ADC MCACH
  STA MCACH
  RTS
MCKW:
  STA MCAC
  STX MCACH
  RTS

; MCLVW and MCLVB load a local word or byte at frame offset Y; MCSVW and MCSVB
; store MCAC there.
MCLVW:
  LDA (MCFP),Y
  STA MCAC
  INY
  LDA (MCFP),Y
  STA MCACH
  RTS
MCLVB:
  LDA (MCFP),Y
  STA MCAC
  LDA #$00
  STA MCACH
  RTS
MCSVW:
  LDA MCAC
  STA (MCFP),Y
  INY
  LDA MCACH
  STA (MCFP),Y
  RTS
MCSVB:
  LDA MCAC
  STA (MCFP),Y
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
MCSTBD:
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

; MCMUL is left * right, the low 16 bits (the same signed or unsigned). It is
; done when no bit of the right operand is left, so a small one is quick there.
MCMUL:
  JSR MCPOPL
MCMULD:
  LDA #$00
  STA MCT1
  STA MCT1+1
MCMUL1:
  LDA MCAC
  ORA MCACH
  BEQ MCMUL3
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
  JMP MCMUL1
MCMUL3:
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

; ---- Unsigned 16-bit, copy and exchange (ADR 0089) ----

MCUDIV:
  JSR MCPOPL
  LDA MCAC
  ORA MCACH
  BEQ MCUDV0
  JSR MCDM3
  LDA MCT0
  STA MCAC
  LDA MCT0+1
  STA MCACH
  RTS
MCUDV0:
  JMP MCFALSE

MCUMOD:
  JSR MCPOPL
  LDA MCAC
  ORA MCACH
  BEQ MCUDV0
  JSR MCDM3
  LDA MCT1
  STA MCAC
  LDA MCT1+1
  STA MCACH
  RTS

; MCUSHR is the logical right shift; 16 or more gives 0.
MCUSHR:
  JSR MCPOPL
  LDA MCACH
  BNE MCUSH0
  LDA MCAC
  CMP #$10
  BCS MCUSH0
  TAX
  BEQ MCUSH2
MCUSH1:
  LSR MCT0+1
  ROR MCT0
  DEX
  BNE MCUSH1
MCUSH2:
  LDA MCT0
  STA MCAC
  LDA MCT0+1
  STA MCACH
  RTS
MCUSH0:
  JMP MCFALSE

; MCXCH exchanges MCAC with the word on top of the soft stack.
MCXCH:
  LDY #$00
  LDA (MCSP),Y
  TAX
  LDA MCAC
  STA (MCSP),Y
  STX MCAC
  INY
  LDA (MCSP),Y
  TAX
  LDA MCACH
  STA (MCSP),Y
  STX MCACH
  RTS

; MCLXCH does so for a long: MCAC and MCHI with the four bytes there.
MCLXCH:
  JSR MCXCH
  INY
  LDA (MCSP),Y
  TAX
  LDA MCHI
  STA (MCSP),Y
  STX MCHI
  INY
  LDA (MCSP),Y
  TAX
  LDA MCHI+1
  STA (MCSP),Y
  STX MCHI+1
  RTS

; MCCOPY copies MCT1 bytes from the address in MCAC to the address pushed.
MCCOPY:
  JSR MCPOPL
  LDA MCAC
  STA MCT2
  LDA MCACH
  STA MCT2+1
MCCOP1:
  LDA MCT1
  ORA MCT1+1
  BEQ MCCOP4
  LDY #$00
  LDA (MCT2),Y
  STA (MCT0),Y
  INC MCT0
  BNE MCCOP2
  INC MCT0+1
MCCOP2:
  INC MCT2
  BNE MCCOP3
  INC MCT2+1
MCCOP3:
  LDA MCT1
  BNE MCCOP5
  DEC MCT1+1
MCCOP5:
  DEC MCT1
  JMP MCCOP1
MCCOP4:
  RTS

; MCSEXT sign-extends the low byte of MCAC to 16 bits.
MCSEXT:
  LDX #$00
  LDA MCAC
  BPL MCSEX1
  LDX #$FF
MCSEX1:
  STX MCACH
  RTS

; ---- long, 32-bit (ADR 0089). The high word of a long is MCHI, a value
; in MCAC:MCHI. A long on the soft stack is 4 bytes, low word first. The
; left operand of an operator is popped into MCLA; MCLB and MCLC are scratch.

MCHI:
  .byte $00, $00
MCLA:
  .byte $00, $00, $00, $00
MCLB:
  .byte $00, $00, $00, $00
MCLC:
  .byte $00, $00, $00, $00

MCPUSHL:
  SEC
  LDA MCSP
  SBC #$04
  STA MCSP
  BCS MCPUSL1
  DEC MCSP+1
MCPUSL1:
  LDY #$00
  LDA MCAC
  STA (MCSP),Y
  INY
  LDA MCACH
  STA (MCSP),Y
  INY
  LDA MCHI
  STA (MCSP),Y
  INY
  LDA MCHI+1
  STA (MCSP),Y
  RTS

MCLPOP:
  LDY #$00
  LDA (MCSP),Y
  STA MCLA
  INY
  LDA (MCSP),Y
  STA MCLA+1
  INY
  LDA (MCSP),Y
  STA MCLA+2
  INY
  LDA (MCSP),Y
  STA MCLA+3
  LDA #$04
  JMP MCDROP

; MCLWU and MCLWS widen the 16-bit word on top of the stack to a long, zero or
; sign extended.
MCLWU:
  LDX #$00
  BEQ MCLW
MCLWS:
  LDY #$01
  LDA (MCSP),Y
  LDX #$00
  ASL A
  BCC MCLW
  LDX #$FF
MCLW:
  SEC
  LDA MCSP
  SBC #$02
  STA MCSP
  BCS MCLW1
  DEC MCSP+1
MCLW1:
  LDY #$02
  LDA (MCSP),Y
  LDY #$00
  STA (MCSP),Y
  LDY #$03
  LDA (MCSP),Y
  LDY #$01
  STA (MCSP),Y
  TXA
  LDY #$02
  STA (MCSP),Y
  INY
  STA (MCSP),Y
  RTS

; MCWS and MCWU widen MCAC to a long in MCAC:MCHI.
MCWS:
  LDX #$00
  LDA MCACH
  BPL MCWS1
  LDX #$FF
MCWS1:
  STX MCHI
  STX MCHI+1
  RTS
MCWU:
  LDA #$00
  STA MCHI
  STA MCHI+1
  RTS

; MCLDL and MCSTL load and store a long through an address.
MCLDL:
  LDA MCAC
  STA MCT0
  LDA MCACH
  STA MCT0+1
  LDY #$03
  LDA (MCT0),Y
  STA MCHI+1
  DEY
  LDA (MCT0),Y
  STA MCHI
  DEY
  LDA (MCT0),Y
  STA MCACH
  DEY
  LDA (MCT0),Y
  STA MCAC
  RTS

MCSTL:
  JSR MCPOPL
  LDY #$00
  LDA MCAC
  STA (MCT0),Y
  INY
  LDA MCACH
  STA (MCT0),Y
  INY
  LDA MCHI
  STA (MCT0),Y
  INY
  LDA MCHI+1
  STA (MCT0),Y
  RTS

MCLRES:
  LDA MCLA
  STA MCAC
  LDA MCLA+1
  STA MCACH
  LDA MCLA+2
  STA MCHI
  LDA MCLA+3
  STA MCHI+1
  RTS

MCLZERO:
  LDA #$00
  STA MCAC
  STA MCACH
  STA MCHI
  STA MCHI+1
  RTS

MCLADD:
  JSR MCLPOP
  CLC
  LDA MCLA
  ADC MCAC
  STA MCAC
  LDA MCLA+1
  ADC MCACH
  STA MCACH
  LDA MCLA+2
  ADC MCHI
  STA MCHI
  LDA MCLA+3
  ADC MCHI+1
  STA MCHI+1
  RTS

MCLSUB:
  JSR MCLPOP
  SEC
  LDA MCLA
  SBC MCAC
  STA MCAC
  LDA MCLA+1
  SBC MCACH
  STA MCACH
  LDA MCLA+2
  SBC MCHI
  STA MCHI
  LDA MCLA+3
  SBC MCHI+1
  STA MCHI+1
  RTS

MCLAND:
  JSR MCLPOP
  LDA MCLA
  AND MCAC
  STA MCAC
  LDA MCLA+1
  AND MCACH
  STA MCACH
  LDA MCLA+2
  AND MCHI
  STA MCHI
  LDA MCLA+3
  AND MCHI+1
  STA MCHI+1
  RTS

MCLOR:
  JSR MCLPOP
  LDA MCLA
  ORA MCAC
  STA MCAC
  LDA MCLA+1
  ORA MCACH
  STA MCACH
  LDA MCLA+2
  ORA MCHI
  STA MCHI
  LDA MCLA+3
  ORA MCHI+1
  STA MCHI+1
  RTS

MCLXOR:
  JSR MCLPOP
  LDA MCLA
  EOR MCAC
  STA MCAC
  LDA MCLA+1
  EOR MCACH
  STA MCACH
  LDA MCLA+2
  EOR MCHI
  STA MCHI
  LDA MCLA+3
  EOR MCHI+1
  STA MCHI+1
  RTS

MCLNEG:
  SEC
  LDA #$00
  SBC MCAC
  STA MCAC
  LDA #$00
  SBC MCACH
  STA MCACH
  LDA #$00
  SBC MCHI
  STA MCHI
  LDA #$00
  SBC MCHI+1
  STA MCHI+1
  RTS

MCLCOM:
  LDA MCAC
  EOR #$FF
  STA MCAC
  LDA MCACH
  EOR #$FF
  STA MCACH
  LDA MCHI
  EOR #$FF
  STA MCHI
  LDA MCHI+1
  EOR #$FF
  STA MCHI+1
  RTS

; MCLBOOL makes a long 0 or 1.
MCLBOOL:
  LDA MCAC
  ORA MCACH
  ORA MCHI
  ORA MCHI+1
  BEQ MCLBO1
  JMP MCTRUE
MCLBO1:
  JMP MCFALSE

MCLEQ:
  JSR MCLPOP
  LDA MCLA
  CMP MCAC
  BNE MCLEQ0
  LDA MCLA+1
  CMP MCACH
  BNE MCLEQ0
  LDA MCLA+2
  CMP MCHI
  BNE MCLEQ0
  LDA MCLA+3
  CMP MCHI+1
  BNE MCLEQ0
  JMP MCTRUE
MCLEQ0:
  JMP MCFALSE

MCLNE:
  JSR MCLEQ
  JMP MCLNOT

; Signed compares: left - right, then the sign with the overflow undone.
MCLLT:
  JSR MCLPOP
  SEC
  LDA MCLA
  SBC MCAC
  LDA MCLA+1
  SBC MCACH
  LDA MCLA+2
  SBC MCHI
  LDA MCLA+3
  SBC MCHI+1
  BVC MCLLT1
  EOR #$80
MCLLT1:
  BMI MCLLT2
  JMP MCFALSE
MCLLT2:
  JMP MCTRUE

MCLGT:
  JSR MCLPOP
  SEC
  LDA MCAC
  SBC MCLA
  LDA MCACH
  SBC MCLA+1
  LDA MCHI
  SBC MCLA+2
  LDA MCHI+1
  SBC MCLA+3
  BVC MCLGT1
  EOR #$80
MCLGT1:
  BMI MCLGT2
  JMP MCFALSE
MCLGT2:
  JMP MCTRUE

MCLLE:
  JSR MCLGT
  JMP MCLNOT

MCLGE:
  JSR MCLLT
  JMP MCLNOT

; Unsigned compares: a borrow means less.
MCLULT:
  JSR MCLPOP
  SEC
  LDA MCLA
  SBC MCAC
  LDA MCLA+1
  SBC MCACH
  LDA MCLA+2
  SBC MCHI
  LDA MCLA+3
  SBC MCHI+1
  BCC MCLULT1
  JMP MCFALSE
MCLULT1:
  JMP MCTRUE

MCLUGT:
  JSR MCLPOP
  SEC
  LDA MCAC
  SBC MCLA
  LDA MCACH
  SBC MCLA+1
  LDA MCHI
  SBC MCLA+2
  LDA MCHI+1
  SBC MCLA+3
  BCC MCLUGT1
  JMP MCFALSE
MCLUGT1:
  JMP MCTRUE

MCLULE:
  JSR MCLUGT
  JMP MCLNOT

MCLUGE:
  JSR MCLULT
  JMP MCLNOT

; MCLMUL is left * right, the low 32 bits.
MCLMUL:
  JSR MCLPOP
  LDA #$00
  STA MCLC
  STA MCLC+1
  STA MCLC+2
  STA MCLC+3
  LDX #$20
MCLMU1:
  LSR MCHI+1
  ROR MCHI
  ROR MCACH
  ROR MCAC
  BCC MCLMU2
  CLC
  LDA MCLC
  ADC MCLA
  STA MCLC
  LDA MCLC+1
  ADC MCLA+1
  STA MCLC+1
  LDA MCLC+2
  ADC MCLA+2
  STA MCLC+2
  LDA MCLC+3
  ADC MCLA+3
  STA MCLC+3
MCLMU2:
  ASL MCLA
  ROL MCLA+1
  ROL MCLA+2
  ROL MCLA+3
  DEX
  BNE MCLMU1
  LDA MCLC
  STA MCAC
  LDA MCLC+1
  STA MCACH
  LDA MCLC+2
  STA MCHI
  LDA MCLC+3
  STA MCHI+1
  RTS

; MCLUDV divides MCLA by MCAC:MCHI, unsigned: the quotient is left in MCLA
; and the remainder in MCLC. Carry is set, and nothing done, for a zero divisor.
MCLUDV:
  LDA MCAC
  ORA MCACH
  ORA MCHI
  ORA MCHI+1
  BNE MCLUD1
  SEC
  RTS
MCLUD1:
  LDA #$00
  STA MCLC
  STA MCLC+1
  STA MCLC+2
  STA MCLC+3
  LDX #$20
MCLUD2:
  ASL MCLA
  ROL MCLA+1
  ROL MCLA+2
  ROL MCLA+3
  ROL MCLC
  ROL MCLC+1
  ROL MCLC+2
  ROL MCLC+3
  SEC
  LDA MCLC
  SBC MCAC
  STA MCLB
  LDA MCLC+1
  SBC MCACH
  STA MCLB+1
  LDA MCLC+2
  SBC MCHI
  STA MCLB+2
  LDA MCLC+3
  SBC MCHI+1
  BCC MCLUD3
  STA MCLC+3
  LDA MCLB
  STA MCLC
  LDA MCLB+1
  STA MCLC+1
  LDA MCLB+2
  STA MCLC+2
  INC MCLA
MCLUD3:
  DEX
  BNE MCLUD2
  CLC
  RTS

; MCLDV is MCLUDV on the magnitudes: MCT3 bit 7 is the quotient's sign and MCT4
; bit 7 the remainder's.
MCLDV:
  LDA MCLA+3
  AND #$80
  STA MCT4
  LDA MCHI+1
  AND #$80
  EOR MCT4
  STA MCT3
  LDA MCLA+3
  BPL MCLDV1
  SEC
  LDA #$00
  SBC MCLA
  STA MCLA
  LDA #$00
  SBC MCLA+1
  STA MCLA+1
  LDA #$00
  SBC MCLA+2
  STA MCLA+2
  LDA #$00
  SBC MCLA+3
  STA MCLA+3
MCLDV1:
  LDA MCHI+1
  BPL MCLDV2
  JSR MCLNEG
MCLDV2:
  JMP MCLUDV

MCLDIV:
  JSR MCLPOP
  JSR MCLDV
  BCS MCLDV0
  JSR MCLRES
  LDA MCT3
  BPL MCLDV3
  JMP MCLNEG
MCLDV3:
  RTS
MCLDV0:
  JMP MCLZERO

MCLMOD:
  JSR MCLPOP
  JSR MCLDV
  BCS MCLDV0
  JSR MCLRESC
  LDA MCT4
  BPL MCLDV3
  JMP MCLNEG

MCLUDIV:
  JSR MCLPOP
  JSR MCLUDV
  BCS MCLDV0
  JMP MCLRES

MCLUMOD:
  JSR MCLPOP
  JSR MCLUDV
  BCS MCLDV0

; MCLRESC moves the remainder in MCLC to MCAC:MCHI.
MCLRESC:
  LDA MCLC
  STA MCAC
  LDA MCLC+1
  STA MCACH
  LDA MCLC+2
  STA MCHI
  LDA MCLC+3
  STA MCHI+1
  RTS

; The shifts take the count from MCAC; 32 or more gives 0 (or -1 for >> of a
; negative number).
; The shift count is the 16 bits in MCAC and MCACH; MCHI is not looked at, since it
; holds whatever the last long left there when the count is an int (ADR 0091).
MCLSHL:
  JSR MCLPOP
  LDA MCACH
  BNE MCLSL0
  LDA MCAC
  CMP #$20
  BCS MCLSL0
  TAX
  BEQ MCLSL2
MCLSL1:
  ASL MCLA
  ROL MCLA+1
  ROL MCLA+2
  ROL MCLA+3
  DEX
  BNE MCLSL1
MCLSL2:
  JMP MCLRES
MCLSL0:
  JMP MCLZERO

MCLSHR:
  JSR MCLPOP
  LDA MCACH
  BNE MCLSR0
  LDA MCAC
  CMP #$20
  BCS MCLSR0
  TAX
  BEQ MCLSR2
MCLSR1:
  LDA MCLA+3
  CMP #$80
  ROR MCLA+3
  ROR MCLA+2
  ROR MCLA+1
  ROR MCLA
  DEX
  BNE MCLSR1
MCLSR2:
  JMP MCLRES
MCLSR0:
  LDA MCLA+3
  BPL MCLSL0
  LDA #$FF
  STA MCAC
  STA MCACH
  STA MCHI
  STA MCHI+1
  RTS

MCLUSHR:
  JSR MCLPOP
  LDA MCACH
  BNE MCLSL0
  LDA MCAC
  CMP #$20
  BCS MCLSL0
  TAX
  BEQ MCLUS2
MCLUS1:
  LSR MCLA+3
  ROR MCLA+2
  ROR MCLA+1
  ROR MCLA
  DEX
  BNE MCLUS1
MCLUS2:
  JMP MCLRES

; ---- Overlays (ADR 0091). With mcc -overlay, a function lives in a segment kept in
; aux memory and runs from the window at MCOVBASE. A call written
;   JSR MCFAR
;   .byte <F_name, >F_name, FSEG_name
; loads the segment of the callee when it is not the one in the window, calls
; it, and loads the caller's segment back before returning. FSEG_name is $FF
; for a function that is not in a segment (the library). A is passed through.
; Segments 0 to 5 are in aux memory, 6 to 31 in the image file (ADR 0130).
; The caller's address and segment wait in MCFSTK, 3 bytes a call, so that a far
; call takes no more of the hardware stack than a plain one: mcc compiling its
; own source would run over it (ADR 0159). There is room for 85 calls
; that change the segment.
MCFSTK  = $0300 ; free while a program runs
MCFSP:
  .byte $00
MCOVCUR:
  .byte $FF
MCFARA:
  .byte $00
MCFSEG:
  .byte $00
; The slot of segment n: its bank, and the high byte of its offset (ADR 0091).
MCOVBK:
  .byte $03, $03, $03, $03, $02, $02
MCOVOH:
  .byte $00, $40, $80, $C0, $80, $C0

MCFAR:
  STA MCFARA
  PLA
  STA MCZB
  PLA
  STA MCZB+1
  LDY #$01
  LDA (MCZB),Y
  STA MCZA
  INY
  LDA (MCZB),Y
  STA MCZA+1
  INY
  LDA (MCZB),Y
  STA MCFSEG
  CLC             ; go on after the name
  LDA MCZB
  ADC #$03
  STA MCZB
  BCC MCFAR0
  INC MCZB+1
MCFAR0:
  LDA MCFSEG
  CMP #$FF
  BEQ MCFAR3
  CMP MCOVCUR
  BEQ MCFAR3
  LDX MCFSP
  LDA MCZB
  STA MCFSTK,X
  LDA MCZB+1
  STA MCFSTK+1,X
  LDA MCOVCUR
  STA MCFSTK+2,X
  INX
  INX
  INX
  STX MCFSP
  LDA MCFSEG
  JSR MCOVLOAD
  LDA MCFARA
  JSR MCFGO
  LDX MCFSP
  DEX
  DEX
  DEX
  STX MCFSP
  LDA MCFSTK+2,X
  CMP #$FF
  BEQ MCFAR2
  CMP MCOVCUR
  BEQ MCFAR2
  JSR MCOVLOAD
  LDX MCFSP
MCFAR2:
  LDA MCFSTK+1,X
  PHA
  LDA MCFSTK,X
  PHA
  RTS
MCFAR3:           ; the segment does not change, so this is a plain call
  LDA MCZB+1
  PHA
  LDA MCZB
  PHA
  LDA MCFARA
MCFGO:
  JMP (MCZA)

; MCOVLOAD copies segment A into the window.
MCOVLOAD:
  STA MCOVCUR
  CMP #$06
  BCC MCOVLD1
  JMP MCOVREAD
MCOVLD1:
  TAX
  LDA #<MCOVBASE
  STA MCMMMAIN
  LDA #>MCOVBASE
  STA MCMMMAIN+1
  LDA #$00
  STA MCMMOFF
  LDA MCOVOH,X
  STA MCMMOFF+1
  LDA MCOVBK,X
  STA MCMMBANK
  LDA #<MCOVSIZE
  STA MCMMLEN
  LDA #>MCOVSIZE
  STA MCMMLEN+1
  LDA #$01
  STA MCMMCMD
  RTS
