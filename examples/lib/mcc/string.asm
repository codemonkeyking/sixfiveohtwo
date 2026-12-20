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

; int strlen(char* s)
F_strlen:
  JSR MCSG0
  LDA #$00
  STA MCAC
  STA MCACH
MCSL1:
  LDY #$00
  LDA (MCZA),Y
  BEQ MCSL2
  INC MCAC
  BNE MCSL3
  INC MCACH
MCSL3:
  INC MCZA
  BNE MCSL1
  INC MCZA+1
  JMP MCSL1
MCSL2:
  RTS

; char* strcpy(char* dst, char* src): copies the NUL too, returns dst.
F_strcpy:
  JSR MCSG0
  JSR MCSG1
MCSC1:
  LDY #$00
  LDA (MCZA),Y
  STA (MCZB),Y
  BEQ MCSC2
  INC MCZA
  BNE MCSC3
  INC MCZA+1
MCSC3:
  INC MCZB
  BNE MCSC1
  INC MCZB+1
  JMP MCSC1
MCSC2:
  LDY #$02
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
MCSA1:
  LDY #$00
  LDA (MCZB),Y
  BEQ MCSA2
  INC MCZB
  BNE MCSA1
  INC MCZB+1
  JMP MCSA1
MCSA2:
  JMP MCSC1

; int strcmp(char* a, char* b): the difference of the first bytes that differ.
F_strcmp:
  JSR MCSG0
  JSR MCSG1
MCSM1:
  LDY #$00
  LDA (MCZB),Y
  CMP (MCZA),Y
  BNE MCSM2
  CMP #$00
  BEQ MCSM4
  INC MCZA
  BNE MCSM3
  INC MCZA+1
MCSM3:
  INC MCZB
  BNE MCSM1
  INC MCZB+1
  JMP MCSM1
MCSM4:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCSM2:
  LDA (MCZA),Y
  STA MCT0
  LDA (MCZB),Y
  SEC
  SBC MCT0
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

; void* memcpy(void* dst, void* src, unsigned n): returns dst. The areas must
; not overlap.
F_memcpy:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
MCMC1:
  LDA MCZA
  ORA MCZA+1
  BEQ MCMC2
  LDY #$00
  LDA (MCZB),Y
  STA (MCZC),Y
  INC MCZB
  BNE MCMC3
  INC MCZB+1
MCMC3:
  INC MCZC
  BNE MCMC4
  INC MCZC+1
MCMC4:
  LDA MCZA
  BNE MCMC5
  DEC MCZA+1
MCMC5:
  DEC MCZA
  JMP MCMC1
MCMC2:
  LDY #$04
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  RTS

; int memcmp(void* a, void* b, unsigned n): the difference of the first pair of
; bytes that differ, compared as unsigned (-255 to 255), or 0 if all n match.
F_memcmp:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
MCCM1:
  LDA MCZA
  ORA MCZA+1
  BEQ MCCM5
  LDY #$00
  LDA (MCZC),Y
  CMP (MCZB),Y
  BNE MCCM6
  INC MCZB
  BNE MCCM2
  INC MCZB+1
MCCM2:
  INC MCZC
  BNE MCCM3
  INC MCZC+1
MCCM3:
  LDA MCZA
  BNE MCCM4
  DEC MCZA+1
MCCM4:
  DEC MCZA
  JMP MCCM1
MCCM5:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCCM6:
  LDA (MCZC),Y
  SEC
  SBC (MCZB),Y
  STA MCAC
  LDA #$00
  SBC #$00
  STA MCACH
  RTS

; void* memset(void* p, int c, unsigned n): returns p.
F_memset:
  JSR MCSG0
  JSR MCSG1
  JSR MCSG2
  LDA MCZB
  STA MCT0
MCMS1:
  LDA MCZA
  ORA MCZA+1
  BEQ MCMS2
  LDY #$00
  LDA MCT0
  STA (MCZC),Y
  INC MCZC
  BNE MCMS3
  INC MCZC+1
MCMS3:
  LDA MCZA
  BNE MCMS4
  DEC MCZA+1
MCMS4:
  DEC MCZA
  JMP MCMS1
MCMS2:
  LDY #$04
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  RTS
