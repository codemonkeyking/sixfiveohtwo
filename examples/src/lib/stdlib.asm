; stdlib.asm - exit, numbers and the heap for mini-C (ADR 0090, ADR 0166).
;
; exit closes every open stream, flushing what it holds, then returns to the
; shell from anywhere: it puts back the hardware stack pointer that MCSTART
; saved and RTSes, as main's own return would.

; void exit(int status): the low byte goes to EXITST ($AD); nonzero stops the
; lines the shell has queued (ADR 0095).
F_exit:
  LDY #$00
  LDA (MCSP),Y
  STA $AD
  JSR MCFCLOSEALL
  JSR MCOVCLOSE
  LDX MCSAVSP
  TXS
  RTS

; int atoi(char* s): spaces, a sign and the digits after them.
F_atoi:
  LDY #$00
  STY MCAC
  STY MCACH
  STY MCT2        ; 1 for a minus
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  DEY
MCAI1:
  LDA (MCZA),Y
  INY
  CMP #$20
  BEQ MCAI1
  CMP #$09
  BEQ MCAI1
  CMP #$2B
  BEQ MCAI2
  CMP #$2D
  BNE MCAI3
  INC MCT2
MCAI2:
  LDA (MCZA),Y
  INY
MCAI3:
  SEC
  SBC #$30
  CMP #$0A
  BCS MCAI5
  STA MCT3
  LDA MCAC        ; times 10: 4 times, plus 1, twice
  STA MCT0
  LDA MCACH
  STA MCT0+1
  ASL MCAC
  ROL MCACH
  ASL MCAC
  ROL MCACH
  CLC
  LDA MCAC
  ADC MCT0
  STA MCAC
  LDA MCACH
  ADC MCT0+1
  STA MCACH
  ASL MCAC
  ROL MCACH
  CLC
  LDA MCAC
  ADC MCT3
  STA MCAC
  BCC MCAI2
  INC MCACH
  JMP MCAI2
MCAI5:
  LDA MCT2
  BEQ MCAI6
  JMP MCNEG
MCAI6:
  RTS

; The heap (ADR 0166) goes from MCHEAP, behind the zeroed globals, up to MCHLIM.
; Its blocks lie one behind the other up to MCHTOP. Each starts with its length,
; which is even and counts these two bytes, and bit 0 is set while it is in use.

; void* malloc(unsigned n): n bytes, or 0 when they are not there.
F_malloc:
  LDY #$00
  LDA (MCSP),Y
  TAX
  INY
  LDA (MCSP),Y

; MCALLOC finds X (low) and A (high) bytes: MCAC = where, or 0. MCZB is the
; length of the block. The first free block that is long enough is taken, and
; free ones side by side are joined on the way.
MCALLOC:
  STA MCZB+1
  TXA
  CLC
  ADC #$03        ; the length, and round up
  AND #$FE
  STA MCZB
  BCC MCAL0
  INC MCZB+1
  BEQ MCALNO
MCAL0:
  LDA MCZB+1
  CMP #$C0
  BCC MCAL9
MCALNO:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCAL9:
  LDA #<MCHEAP
  STA MCZA
  LDA #>MCHEAP
  STA MCZA+1
MCAL1:
  LDA MCZA
  CMP MCHTOP
  LDA MCZA+1
  SBC MCHTOP+1
  BCC MCAL5
  JMP MCALTOP
MCAL5:
  LDY #$01
  LDA (MCZA),Y
  STA MCZD+1
  DEY
  LDA (MCZA),Y
  STA MCZD
  AND #$01
  BEQ MCAL3
  DEC MCZD        ; in use
MCAL2:            ; on to the next block
  CLC
  LDA MCZA
  ADC MCZD
  STA MCZA
  LDA MCZA+1
  ADC MCZD+1
  STA MCZA+1
  JMP MCAL1
MCAL3:            ; free: look at the block behind it
  CLC
  LDA MCZA
  ADC MCZD
  STA MCZC
  LDA MCZA+1
  ADC MCZD+1
  STA MCZC+1
  LDA MCZC
  CMP MCHTOP
  LDA MCZC+1
  SBC MCHTOP+1
  BCC MCAL6
  JMP MCALTOP     ; the last one: it can grow
MCAL6:
  LDY #$00
  LDA (MCZC),Y
  LSR A
  BCS MCAL4
  CLC
  LDA (MCZC),Y
  ADC MCZD
  STA MCZD
  INY
  LDA (MCZC),Y
  ADC MCZD+1
  STA MCZD+1
  JMP MCAL3
MCAL4:
  LDY #$00        ; the length of all that are joined
  LDA MCZD
  STA (MCZA),Y
  INY
  LDA MCZD+1
  STA (MCZA),Y
  SEC
  LDA MCZD
  SBC MCZB
  TAX
  LDA MCZD+1
  SBC MCZB+1
  BCC MCAL2
  STA MCZC+1      ; what is over stays a free block, unless it is nothing
  STX MCZC
  ORA MCZC
  BEQ MCALGOT
  CLC
  LDA MCZA
  ADC MCZB
  STA MCZD
  LDA MCZA+1
  ADC MCZB+1
  STA MCZD+1
  LDY #$00
  LDA MCZC
  STA (MCZD),Y
  INY
  LDA MCZC+1
  STA (MCZD),Y
MCALGOT:
  LDY #$00
  LDA MCZB
  ORA #$01
  STA (MCZA),Y
  INY
  LDA MCZB+1
  STA (MCZA),Y
  CLC
  LDA MCZA
  ADC #$02
  STA MCAC
  LDA MCZA+1
  ADC #$00
  STA MCACH
  RTS
MCALTOP:          ; a new block at the end
  CLC
  LDA MCZA
  ADC MCZB
  TAX
  LDA MCZA+1
  ADC MCZB+1
  BCS MCAL8
  CPX #<MCHLIM+1
  TAY
  SBC #>MCHLIM
  BCS MCAL8
  STX MCHTOP
  STY MCHTOP+1
  JMP MCALGOT
MCAL8:
  JMP MCALNO
MCHTOP:
  .byte <MCHEAP, >MCHEAP

; void* calloc(unsigned n, unsigned size): n * size bytes of 0, or 0.
F_calloc:
  LDY #$00
  STY MCAC
  STY MCACH
  LDA (MCSP),Y
  STA MCT0
  INY
  LDA (MCSP),Y
  STA MCT0+1
  INY
  LDA (MCSP),Y
  STA MCT1
  INY
  LDA (MCSP),Y
  STA MCT1+1
MCCA1:            ; the product, with a shift for each bit of size
  LDA MCT0
  ORA MCT0+1
  BEQ MCCA3
  LSR MCT0+1
  ROR MCT0
  BCC MCCA2
  CLC
  LDA MCAC
  ADC MCT1
  STA MCAC
  LDA MCACH
  ADC MCT1+1
  STA MCACH
  BCS MCCANO
MCCA2:
  ASL MCT1
  ROL MCT1+1
  BCC MCCA1
  LDA MCT0        ; too much, if there is more to add
  ORA MCT0+1
  BNE MCCANO
MCCA3:
  LDX MCAC
  LDA MCACH
  JSR MCALLOC
  LDA MCACH
  BEQ MCCA7
  LDY #$02
  LDX MCZB+1
  LDA #$00
MCCA4:
  CPX #$00
  BEQ MCCA5
  STA (MCZA),Y
  INY
  BNE MCCA4
  INC MCZA+1
  DEX
  JMP MCCA4
MCCA5:
  CPY MCZB
  BEQ MCCA7
  STA (MCZA),Y
  INY
  BNE MCCA5
MCCA7:
  RTS
MCCANO:
  JMP MCALNO

; void free(void* p): p from malloc or calloc, or 0.
F_free:
  LDY #$00
  LDA (MCSP),Y
  SEC
  SBC #$02
  STA MCZA
  INY
  LDA (MCSP),Y
  BEQ MCFREE1
  SBC #$00
  STA MCZA+1
  DEY
  LDA (MCZA),Y
  AND #$FE
  STA (MCZA),Y
MCFREE1:
  RTS

