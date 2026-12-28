; pics.asm - pictures that are drawn at once (ADR 0180).
;
; A picture is 256 bytes in bank 1, a color each and 0 for see-through, at page
; $40 and up. The sprites that k_sprdraw draws are packed, and it works out each
; row. Here the memory manager copies all rows with one command, also when the
; edge of the page cuts the picture.

PCFIRST = $40           ; page of picture 0
PCROWS  = $0860
PCSSTR  = $0861
PCDSTR  = $0863
PCKEY   = $0865
PCPAL   = $0866
PCPAGE  = $0870         ; BANKSEL
PCOFF   = $0882
PCBANK  = $0884
PCLEN   = $0885
PCCMD   = $0887
PCFILL  = $0888
PCTO    = $0889
PCTOB   = $088B

; void pic_load(unsigned char n, const void* packed, unsigned char attr): packed as
; for k_sprput, and attr as for k_sprdraw: palette row, 1 mirrored, 2 upside down.
F_pic_load:
  LDY #$04
  LDA (MCSP),Y
  CLC
  ADC #PCFIRST
  STA PCOFF+1
  STA PCTO+1
  LDA #$00
  STA PCOFF
  STA PCTO
  STA PCFILL
  STA PCLEN
  LDX #$01
  STX PCLEN+1
  STX PCBANK
  STX PCTOB
  LDA #$02              ; clear it, as the packed copy leaves 0 out
  STA PCCMD
  LDA #$00
  STA PCBANK            ; from main memory
  STA PCDSTR+1
  STA PCSSTR+1
  STA PCLEN+1
  LDA #$10
  STA PCDSTR
  STA PCROWS
  STA PCLEN
  LDA #$08
  STA PCSSTR
  LDY #$02
  LDA (MCSP),Y
  STA MCT0
  INY
  LDA (MCSP),Y
  STA MCT0+1
  LDY #$00
  LDA (MCSP),Y
  PHA
  AND #$F0
  STA PCPAL
  PLA
  LSR A
  BCC PCLOAD1
  TAX
  LDA #$07              ; from the last pixel of a row, right to left
  JSR PCADD
  LDA PCPAL
  ORA #$03
  STA PCPAL
  TXA
PCLOAD1:
  LSR A
  BCC PCLOAD2
  LDA #$78              ; from the last row up
  JSR PCADD
  LDA #$F8
  STA PCSSTR
  LDA #$FF
  STA PCSSTR+1
PCLOAD2:
  LDA MCT0
  STA PCOFF
  LDA MCT0+1
  STA PCOFF+1
  LDA #$09              ; the packed copy
  STA PCCMD
  RTS

; MCT0 += A.
PCADD:
  CLC
  ADC MCT0
  STA MCT0
  BCC PCADD1
  INC MCT0+1
PCADD1:
  RTS

; void pic_tall(unsigned char n, int x, int y, unsigned char rows): the first row of
; a picture, again and again.
F_pic_tall:
  LDY #$00
  STY PCSSTR
  LDA (MCSP),Y
  BEQ PCPUT0
  LDY #$02
  BNE PCPUT

; void pic_put(unsigned char n, int x, int y): on the page of BANKSEL.
F_pic_put:
  LDA #$10
  STA PCSSTR
  LDY #$00

; Y = where y is in the arguments, and A = the rows. MCT0 = the place on the page,
; MCT2 = rows, MCT3 = columns, and MCT4 = where in the picture it starts.
PCPUT:
  STA MCT2
  LDA #$00
  STA MCT4
  STA PCSSTR+1
  STA PCLEN+1
  INY
  LDA (MCSP),Y
  BEQ PCPUTY
  CMP #$FF
  BNE PCPUT0
  DEY                   ; above the page: leave out the first rows
  LDA (MCSP),Y
  CLC
  ADC MCT2
  BCC PCPUT0
  BEQ PCPUT0
  STA MCT2
  SEC
  LDA #$00
  SBC (MCSP),Y
  LDX PCSSTR
  BEQ PCPUT1
  CMP #$10
  BCS PCPUT0
  ASL A
  ASL A
  ASL A
  ASL A
  STA MCT4
PCPUT1:
  LDA #$00
  BEQ PCPUT2
PCPUT0:
  RTS
PCPUTY:
  DEY
  SEC
  LDA #200              ; rows down to the edge
  SBC (MCSP),Y
  BCC PCPUT0
  BEQ PCPUT0
  CMP MCT2
  BCS PCPUT3
  STA MCT2
PCPUT3:
  LDA (MCSP),Y
PCPUT2:                 ; MCT0 = A * 320
  STA MCT0+1
  LSR A
  ROR MCT0
  LSR A
  ROR MCT0
  CLC
  ADC MCT0+1
  STA MCT0+1
  LDA MCT0
  AND #$C0
  STA MCT0
  LDX #$10
  INY
  INY
  INY
  LDA (MCSP),Y          ; x, the high byte
  DEY
  CMP #$FF
  BEQ PCPUTL
  CMP #$02
  BCS PCPUT0
  CMP #$01
  LDA (MCSP),Y
  BCC PCPUT5
  CMP #$31              ; from 305 on, the edge cuts it
  BCC PCPUT4
  SEC
  LDA #$40
  SBC (MCSP),Y
  BCC PCPUT0
  BEQ PCPUT0
  TAX
  CLC
  LDA (MCSP),Y
PCPUT4:
  INC MCT0+1
PCPUT5:
  CLC
  ADC MCT0
  STA MCT0
  BCC PCPUT6
  INC MCT0+1
  BCS PCPUT6
PCPUTL:                 ; left of the page
  LDA (MCSP),Y
  CLC
  ADC #$10
  BCC PCPUT0
  BEQ PCPUT0
  TAX
  SEC
  LDA #$00
  SBC (MCSP),Y
  ORA MCT4
  STA MCT4
PCPUT6:
  STX PCLEN
  LDA MCT0
  STA PCTO
  LDA MCT0+1
  STA PCTO+1
  LDA MCT2
  STA PCROWS
  LDA MCT4
  STA PCOFF
  INY
  INY
  CLC
  LDA (MCSP),Y          ; n
  ADC #PCFIRST
  STA PCOFF+1
  LDA #$40
  STA PCDSTR
  LDA #$01
  STA PCDSTR+1
  STA PCBANK
  LDA PCPAGE
  AND #$03
  STA PCTOB
  LDA #$00
  STA PCKEY
  LDA #$08              ; copy, but for 0
  STA PCCMD
  RTS
