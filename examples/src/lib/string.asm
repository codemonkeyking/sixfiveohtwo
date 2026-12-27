; string.asm - the string and memory functions for mini-C (ADR 0090).
;
; Included by the program mcc writes when the source includes <string.h>. The
; arguments are on the soft stack as crt.asm says: the last one at MCSP, the
; one before it at MCSP+2, and so on. Results go in MCAC. Pointers live in
; the library's zero page ($D0-$D7).

; MCSG0 takes the last argument into MCZA, MCSG1 the one before it into MCZB,
; and MCSG2 the one before that into MCZC.
MCSG0:
  LDY #$00
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  RTS
MCSG1:
  LDY #$02
  LDA (MCSP),Y
  STA MCZB
  INY
  LDA (MCSP),Y
  STA MCZB+1
  RTS
MCSG2:
  LDY #$04
  LDA (MCSP),Y
  STA MCZC
  INY
  LDA (MCSP),Y
  STA MCZC+1
  RTS

; MCRETB returns MCZB in MCAC, MCRETC returns MCZC.
MCRETB:
  LDA MCZB
  STA MCAC
  LDA MCZB+1
  STA MCACH
  RTS
MCRETC:
  LDA MCZC
  STA MCAC
  LDA MCZC+1
  STA MCACH
  RTS

; Pointers stay in place for up to 256 bytes, with Y in front of them.

; int strlen(char* s)
F_strlen:
  JSR MCSG0
  LDY #$00
  LDX #$00
MCSL1:
  LDA (MCZA),Y
  BEQ MCSL2
  INY
  BNE MCSL1
  INC MCZA+1
  INX
  BNE MCSL1
MCSL2:
  STY MCAC
  STX MCACH
  RTS

; char* strcpy(char* dst, char* src): returns dst.
F_strcpy:
  JSR MCSG0
  JSR MCSG1
MCSC1:
  LDY #$00
MCSC2:
  LDA (MCZA),Y
  STA (MCZB),Y
  BEQ MCSC3
  INY
  BNE MCSC2
  INC MCZA+1
  INC MCZB+1
  BNE MCSC2
MCSC3:
  JMP MCRET2

; MCRET2 returns the argument before the last one, MCRET4 the one before that.
MCRET4:
  LDY #$04
  BNE MCRET
MCRET2:
  LDY #$02
MCRET:
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  RTS

; char* strcat(char* dst, char* src): returns dst.
F_strcat:
  JSR MCSG0
  JSR MCSG1
  LDY #$00
MCSA1:
  LDA (MCZB),Y
  BEQ MCSA2
  INY
  BNE MCSA1
  INC MCZB+1
  BNE MCSA1
MCSA2:
  TYA
  CLC
  ADC MCZB
  STA MCZB
  BCC MCSA3
  INC MCZB+1
MCSA3:
  JMP MCSC1

; int strcmp(char* a, char* b): the difference of the first bytes that differ.
F_strcmp:
  JSR MCSG0
  JSR MCSG1
  LDY #$00
MCSM1:
  LDA (MCZB),Y
  CMP (MCZA),Y
  BNE MCSM2
  TAX
  BEQ MCSM2
  INY
  BNE MCSM1
  INC MCZA+1
  INC MCZB+1
  BNE MCSM1
MCSM2:            ; A has the byte of a
  SEC
  SBC (MCZA),Y
  JMP MCDIFF

; MCDIFF returns the difference in A, with a borrow when carry is clear.
MCDIFF:
  STA MCAC
  LDA #$00
  SBC #$00
  STA MCACH
  RTS

; char* strchr(char* s, int c): the first c (the NUL counts), or 0.
F_strchr:
  JSR MCSG0
  JSR MCSG1
MCSH1:
  LDY #$00
  LDA (MCZB),Y
  CMP MCZA
  BEQ MCSH2
  CMP #$00
  BEQ MCSH4
  INC MCZB
  BNE MCSH1
  INC MCZB+1
  JMP MCSH1
MCSH2:
  JMP MCRETB
MCSH4:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS

; char* strstr(char* hay, char* needle): the first match, or 0.
F_strstr:
  JSR MCSG0
  JSR MCSG1
MCST1:
  LDY #$00
MCST2:
  LDA (MCZA),Y
  BEQ MCST5
  CMP (MCZB),Y
  BNE MCST3
  INY
  JMP MCST2
MCST3:
  LDY #$00
  LDA (MCZB),Y
  BEQ MCST4
  INC MCZB
  BNE MCST1
  INC MCZB+1
  JMP MCST1
MCST4:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCST5:
  JMP MCRETB

; void* memcpy(void* dst, void* src, unsigned n): returns dst.
F_memcpy:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
  LDY #$00
  LDX MCZA+1      ; whole pages first
  BEQ MCMC2
MCMC1:
  LDA (MCZB),Y
  STA (MCZC),Y
  INY
  BNE MCMC1
  INC MCZB+1
  INC MCZC+1
  DEX
  BNE MCMC1
MCMC2:
  CPY MCZA
  BEQ MCMC3
  LDA (MCZB),Y
  STA (MCZC),Y
  INY
  BNE MCMC2
MCMC3:
  JMP MCRET4

; int memcmp(void* a, void* b, unsigned n): the difference of the first pair of
; bytes that differ, compared as unsigned (-255 to 255), or 0 if all n match.
F_memcmp:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
  LDY #$00
MCCM1:
  CPY MCZA
  BEQ MCCM3
MCCM2:
  LDA (MCZC),Y
  CMP (MCZB),Y
  BNE MCCM4
  INY
  BNE MCCM1
  INC MCZB+1
  INC MCZC+1
  BNE MCCM1
MCCM3:            ; the end is there when no whole pages are left
  LDA MCZA+1
  BEQ MCCM5
  DEC MCZA+1
  JMP MCCM2
MCCM5:
  SEC
  JMP MCDIFF
MCCM4:
  SEC
  SBC (MCZB),Y
  JMP MCDIFF

; void* memset(void* p, int c, unsigned n): returns p.
F_memset:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
  LDY #$00
  LDX MCZA+1
  LDA MCZB
  CPX #$00
  BEQ MCMS3
MCMS2:
  STA (MCZC),Y
  INY
  BNE MCMS2
  INC MCZC+1
  DEX
  BNE MCMS2
MCMS3:
  CPY MCZA
  BEQ MCMS4
  STA (MCZC),Y
  INY
  BNE MCMS3
MCMS4:
  JMP MCRET4

; void* memchr(void* p, int c, unsigned n): the first c in n bytes, or 0.
F_memchr:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
  LDY #$00
MCMH1:
  CPY MCZA        ; the end is there when no whole pages are left
  BEQ MCMH3
MCMH2:
  LDA (MCZC),Y
  CMP MCZB
  BEQ MCMH4
  INY
  BNE MCMH1
  INC MCZC+1
  BNE MCMH1
MCMH3:
  LDA MCZA+1
  BEQ MCMH5
  DEC MCZA+1
  JMP MCMH2
MCMH4:
  TYA
  CLC
  ADC MCZC
  STA MCAC
  LDA MCZC+1
  ADC #$00
  STA MCACH
  RTS
MCMH5:
  STA MCAC
  STA MCACH
  RTS

; unsigned strcspn(char* s, char* set): how many characters come before the first
; that is in set. set has up to 8, and s up to 255.
F_strcspn:
  JSR MCSG0
  JSR MCSG1
  LDY #$FF
MCCS1:
  INY
  LDA (MCZA),Y
  STA MCCSET,Y    ; with its NUL, which ends s as well
  BNE MCCS1
  STY MCZC
  LDY #$FF
MCCS2:
  INY
  LDA (MCZB),Y
  LDX MCZC
MCCS3:
  CMP MCCSET,X
  BEQ MCCS4
  DEX
  BPL MCCS3
  BMI MCCS2
MCCS4:
  STY MCAC
  LDA #$00
  STA MCACH
  RTS
MCCSET:
  .byte $00, $00, $00, $00, $00, $00, $00, $00, $00

; char* strrchr(char* s, int c): the last c (the NUL counts), or 0.
F_strrchr:
  JSR MCSG0
  JSR MCSG1
  LDY #$00
  STY MCAC
  STY MCACH
MCSR1:
  LDA (MCZB),Y
  CMP MCZA
  BNE MCSR2
  TYA
  CLC
  ADC MCZB
  STA MCAC
  LDA MCZB+1
  ADC #$00
  STA MCACH
MCSR2:
  LDA (MCZB),Y
  BEQ MCSR3
  INY
  BNE MCSR1
  INC MCZB+1
  BNE MCSR1
MCSR3:
  RTS

; char* strncpy(char* dst, char* src, unsigned n): exactly n bytes, with NULs
; after the end of src, which are missing when it is n or longer.
F_strncpy:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
  LDY #$00
MCNC1:
  JSR MCCOUNT1
  BCS MCNC3
  LDA (MCZB),Y
  STA (MCZC),Y
  BEQ MCNC2       ; stay on the NUL of src
  INC MCZB
  BNE MCNC2
  INC MCZB+1
MCNC2:
  INC MCZC
  BNE MCNC1
  INC MCZC+1
  BNE MCNC1
MCNC3:
  JMP MCRET4

; int strncmp(char* a, char* b, unsigned n): as strcmp, for n bytes at most.
F_strncmp:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
  LDY #$00
MCNP1:
  JSR MCCOUNT1
  BCS MCNP2       ; n are the same: A is 0
  LDA (MCZC),Y
  CMP (MCZB),Y
  BNE MCNP3
  TAX
  BEQ MCNP3
  INY
  BNE MCNP1
  INC MCZB+1
  INC MCZC+1
  BNE MCNP1
MCNP2:
  JMP MCDIFF
MCNP3:
  SEC
  SBC (MCZB),Y
  JMP MCDIFF

; MCCOUNT1 takes 1 from MCZA. Carry set and A = 0 when it was 0.
MCCOUNT1:
  LDA MCZA
  BNE MCCN1
  LDA MCZA+1
  BEQ MCCN2
  DEC MCZA+1
MCCN1:
  DEC MCZA
  CLC
  RTS
MCCN2:
  SEC
  RTS
