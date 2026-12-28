; start.asm - mini-C startup (ADR 0086).
;
; The first include in every program mcc writes. It loads at $0A00, sets the
; soft stack, calls F_main, and returns to the shell with RTS. The names in it
; are for the whole library; what they help with is in crt.asm, the last include.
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
MCSTDHO = $08A0 ; 1 holds back a redirect (ADR 0077)
MCMMMAIN = $0880
MCMMOFF = $0882
MCMMBANK = $0884
MCMMLEN = $0885
MCMMCMD = $0887
MCFSTK  = $0300 ; free while a program runs: see MCFAR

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

; MCENTER starts a frame of A bytes of locals: it pushes MCFP, reserves the
; locals, and points MCFP at them. It is here because mcc gives it a second name for each
; function, and that must come after it.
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
