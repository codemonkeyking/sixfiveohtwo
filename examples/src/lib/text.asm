; text.asm - fast text on the hires pages (ADR 0179).
;
; The font of bank 1 is a bit for each pixel, and HCHAR turns the bits into bytes
; each time. Here it waits in bank 1 as bytes, 64 for each character, so that the
; memory manager copies a character with one command. There are two such fonts:
; one with TXSET and TXCLR for its pixels, and the one that is copied to the page.
; That one is dyed from the first by two commands:
;
; - on paper, its clear pixels have the color of the paper, and the others are
;   left out. The place of the text is filled with the ink before.
; - over a picture, its set pixels have the ink, and the clear ones are left out.

TXFONT  = $F8           ; bank 1: page of the font of bits, 8 bytes a character
TXBYTES = $AE           ; page of the font of bytes, $1800 long
TXDYED  = $C6           ; page of the dyed one
TXPAGES = $18
TXSET   = $FF           ; colors that text cannot have
TXCLR   = $FE

TXROWS  = $0860
TXSSTR  = $0861
TXDSTR  = $0863
TXMKEY  = $0865
TXPAGE  = $0870         ; BANKSEL
TXMAIN  = $0880
TXOFF   = $0882
TXBANK  = $0884
TXLEN   = $0885
TXCMD   = $0887
TXFILL  = $0888
TXTO    = $0889
TXTOB   = $088B

; void text_load(void): expand the font. Again after a change of a glyph.
F_text_load:
  LDA #$00
  STA TXOFF
  STA TXLEN+1
  STA TXKIND
  STA MCT0              ; the character, from the first
  LDA #$01
  STA TXBANK
TXLD1:
  LDA #$00
  STA MCT0+1            ; its bits are at 8 times its number
  LDA MCT0
  ASL A
  ROL MCT0+1
  ASL A
  ROL MCT0+1
  ASL A
  ROL MCT0+1
  STA TXOFF
  LDA MCT0+1
  ORA #TXFONT
  STA TXOFF+1
  LDA #<TXBITS
  STA TXMAIN
  LDA #>TXBITS
  STA TXMAIN+1
  LDA #$08
  STA TXLEN
  LDA #$01              ; fetch
  STA TXCMD
  LDX #$3F
  LDY #$07
TXLD2:
  LDA TXBITS,Y          ; a row, from the right
  STA MCT1
TXLD3:
  LSR MCT1
  LDA #TXCLR
  ADC #$00              ; TXSET where the bit is set
  STA TXCELL,X
  DEX
  TXA
  AND #$07
  CMP #$07
  BNE TXLD3
  DEY
  BPL TXLD2
  LDA #<TXCELL
  STA TXMAIN
  LDA #>TXCELL
  STA TXMAIN+1
  LDA MCT0
  JSR TXPLACE
  CLC
  ADC #TXBYTES
  STA TXOFF+1
  LDA #$40
  STA TXLEN
  LDA #$00              ; stash
  STA TXCMD
  INC MCT0
  LDA MCT0
  CMP #$60
  BNE TXLD1
  RTS

; TXOFF = the low byte of 64 * A, and A = the high one.
TXPLACE:
  STA MCT1
  LDA #$00
  LSR MCT1
  ROR A
  LSR MCT1
  ROR A
  STA TXOFF
  LDA MCT1
  RTS

; void text_paper(unsigned char color): text covers what is below it.
F_text_paper:
  LDY #$00
  LDA (MCSP),Y

; Text covers what is below it with A.
TXPAPR:
  LDX #$01
  CPX TXKIND
  BNE TXPA1
  CMP TXCOLOR
  BEQ TXPA2
TXPA1:
  STX TXKIND
  LDY #TXCLR            ; copy the set pixels, which will be left out
  JMP TXDYE
TXPA2:
  RTS

; void text_over(void): text leaves the picture between its letters.
F_text_over:
  LDA #$00
  STA TXKIND
  RTS

; void text_keys(unsigned char color): of what stands in braces, or 0 to write the
; braces.
F_text_keys:
  LDY #$00
  LDA (MCSP),Y
  STA TXBRACE
  RTS

; Fill the dyed font with A, then copy the first one over it but for Y.
TXDYE:
  STA TXCOLOR
  STA TXFILL
  STY TXMKEY
  LDA #$00
  STA TXOFF
  STA TXLEN
  STA TXTO
  STA TXLEN+1
  LDA #$01
  STA TXBANK
  STA TXTOB
  STA TXROWS
  LDA #TXDYED
  STA TXOFF+1
  STA TXTO+1
  LDA #TXPAGES
  STA TXLEN+1
  LDA #$02              ; fill
  STA TXCMD
  LDA #TXBYTES
  STA TXOFF+1
  LDA #$08              ; a row, but for the key
  STA TXCMD
  RTS

; unsigned text_width(const char* s): in pixels, without braces that mark keys.
F_text_width:
  JSR TXTEXT

; MCAC = the width of the text at MCZA. Y is 0.
TXMEAS:
  LDA #$00
  STA MCAC
  STA MCACH
TXWI1:
  LDA (MCZA),Y
  BEQ TXWI4
  LDX TXBRACE
  BEQ TXWI2
  CMP #$7B
  BEQ TXWI3
  CMP #$7D
  BEQ TXWI3
TXWI2:
  CLC
  LDA MCAC
  ADC #$08
  STA MCAC
  BCC TXWI3
  INC MCACH
TXWI3:
  INC MCZA
  BNE TXWI1
  INC MCZA+1
  JMP TXWI1
TXWI4:
  RTS

; MCZA = the last argument, and Y = 0.
TXTEXT:
  LDY #$01
  LDA (MCSP),Y
  STA MCZA+1
  DEY
  LDA (MCSP),Y
  STA MCZA
  RTS

; void text_put(unsigned x, unsigned char y, const char* s, unsigned char color):
; on the page of BANKSEL. MCZB is the place on the page, MCZA the text, MCT2 the
; characters that fit in the row, and MCT3 those of a run of one color.
F_text_put:
  JSR TXAT
  LDY #$04
  LDA (MCSP),Y          ; y

; The same, with y in A and x in MCT2.
TXPUT:
  CMP #193
  BCS TXPU0
  JSR TXWHERE
  BCC TXPU0
  LSR A                 ; 8 columns to a character
  ROR MCT2
  LSR MCT2
  LSR MCT2
  BNE TXPU2
TXPU0:
  RTS
TXPU2:
  JSR TXSETUP
TXRUN:                  ; count what comes in one color
  LDY #$00
TXRU1:
  LDA (MCZA),Y
  BEQ TXRU3
  LDX TXBRACE
  BEQ TXRU2
  CMP #$7B
  BEQ TXRU3
  CMP #$7D
  BEQ TXRU3
TXRU2:
  INY
  CPY MCT2
  BNE TXRU1
TXRU3:
  STY MCT3
  TYA
  BNE TXRUF
  JMP TXRU9
TXRUF:
  LDX TXKIND
  DEX
  BEQ TXRU4
  LDA TXINK             ; over a picture: the font in the ink
  LDX #$02
  CPX TXKIND
  BNE TXRUD
  CMP TXCOLOR
  BEQ TXRUE
TXRUD:
  STX TXKIND
  LDY #TXSET
  LDX TXTOB             ; dyeing uses the registers
  STX MCT4
  JSR TXDYE
  LDA MCT4
  STA TXTOB
TXRUE:
  LDA #TXCLR
  STA TXMKEY
  JMP TXRU6
TXRU4:                  ; on paper: fill a row with the ink, and copy it down
  ASL A
  ASL A
  ASL A
  STA TXLEN
  LDA #$00
  ROL A
  STA TXLEN+1
  LDA TXTOB
  STA TXBANK
  LDA MCZB
  STA TXOFF
  LDA MCZB+1
  STA TXOFF+1
  LDA TXINK
  STA TXFILL
  LDA #$02              ; fill
  STA TXCMD
  LDA #$00
  STA TXSSTR
  LDA #$07
  STA TXROWS
  CLC
  LDA MCZB
  ADC #$40
  STA TXTO
  LDA MCZB+1
  ADC #$01
  STA TXTO+1
  LDA #$07              ; copy a rectangle
  STA TXCMD
  LDA #TXSET
  STA TXMKEY
TXRU6:
  LDA #$01
  STA TXBANK
  LDA #$08
  STA TXROWS
  STA TXSSTR
  STA TXLEN
  LDA #$00
  STA TXLEN+1
  STA TXSSTR+1
  LDY #$00
TXRU7:
  LDA MCZB
  STA TXTO
  CLC
  ADC #$08
  STA MCZB
  LDA MCZB+1
  STA TXTO+1
  BCC TXRU8
  INC MCZB+1
TXRU8:
  SEC
  LDA (MCZA),Y
  SBC #$20
  CMP #$5F              ; what is no character is blank, as with HCHAR
  BCC TXRUA
  LDA #$5F
TXRUA:
  JSR TXPLACE
  CLC
  ADC #TXDYED
  STA TXOFF+1
  LDA #$08              ; copy but for the key
  STA TXCMD
  INY
  CPY MCT3
  BNE TXRU7
  SEC
  LDA MCT2
  SBC MCT3
  STA MCT2
  BEQ TXRUX
TXRU9:
  LDA (MCZA),Y          ; the end, or a brace
  BEQ TXRUX
  LDX TXBRACE
  CMP #$7B
  BEQ TXRUB
  STY MCT3
  LDY #$00              ; back to the color of the text
  LDA (MCSP),Y
  TAX
  LDY MCT3
TXRUB:
  STX TXINK
  SEC                   ; go on behind it
  TYA
  ADC MCZA
  STA MCZA
  BCC TXRUC
  INC MCZA+1
TXRUC:
  JMP TXRUN
TXRUX:
  RTS

; MCT2 = the argument x of text_put and text_small.
TXAT:
  LDY #$06
  LDA (MCSP),Y
  STA MCT2
  INY
  LDA (MCSP),Y
  STA MCT2+1
  RTS

; For column MCT2 of row A: MCZB = the place on the page, and A and MCT2 = the
; columns from there to the edge. Carry is clear when it is behind the edge.
TXWHERE:
  STA MCZB+1
  LSR A                 ; row * 320 + column
  ROR MCZB
  LSR A
  ROR MCZB
  CLC
  ADC MCZB+1
  STA MCZB+1
  LDA MCZB
  AND #$C0
  CLC
  ADC MCT2
  STA MCZB
  LDA MCZB+1
  ADC MCT2+1
  STA MCZB+1
  SEC
  LDA #$40
  SBC MCT2
  STA MCT2
  LDA #$01
  SBC MCT2+1
  RTS

; And MCZA = the text, TXINK the color, and the page.
TXSETUP:
  LDY #$03
  LDA (MCSP),Y
  STA MCZA+1
  DEY
  LDA (MCSP),Y
  STA MCZA
  LDY #$00
  LDA (MCSP),Y
  STA TXINK
  STY TXLEN+1
  STY TXSSTR+1
TXTOPAG:                ; the page is where copies go
  LDA #$40
  STA TXDSTR
  LDA #$01
  STA TXDSTR+1
  LDA TXPAGE
  AND #$03
  STA TXTOB
  RTS

; void text_panel(unsigned char y, unsigned char lines, unsigned char paper): clear
; so many lines from row y on. text_line and text_right count from there.
F_text_panel:
  LDY #$04
  LDA (MCSP),Y
  STA TXTOP
  LDY #$00
  LDA (MCSP),Y
  STA TXPAPER
  LDY #$02
  LDA (MCSP),Y
  TAX
  LDA TXTOP

; Clear X lines from row A on with the paper of the panel.
TXBLANK:
  CPX #$1A              ; no more than the page has
  BCS TXBL0
  PHA
  TXA                   ; 2,560 bytes for each
  ASL A
  STA TXLEN+1
  ASL A
  ASL A
  CLC
  ADC TXLEN+1
  STA TXLEN+1
  LDA #$00
  STA TXLEN
  STA MCT2
  STA MCT2+1
  PLA
  JSR TXWHERE
  LDA MCZB
  STA TXOFF
  LDA MCZB+1
  STA TXOFF+1
  LDA TXPAGE
  AND #$03
  STA TXBANK
  LDA TXPAPER
  STA TXFILL
  LDA #$02              ; fill
  STA TXCMD
TXBL0:
  RTS

; void text_line(unsigned char n, const char* s, unsigned char color): line n of the
; panel is this text and nothing else.
F_text_line:
  JSR TXROW
  LDX #$01
  JSR TXBLANK
  LDA TXPAPER
  JSR TXPAPR
  LDA #$00
  STA MCT2
  STA MCT2+1
  JSR TXROW
  JMP TXPUT

; void text_right(unsigned char n, const char* s, unsigned char color): at the right
; end of line n, over what is there.
F_text_right:
  LDA TXPAPER
  JSR TXPAPR
  LDY #$03
  LDA (MCSP),Y
  STA MCZA+1
  DEY
  LDA (MCSP),Y
  STA MCZA
  LDY #$00
  JSR TXMEAS
  SEC
  LDA #$40
  SBC MCAC
  STA MCT2
  LDA #$01
  SBC MCACH
  STA MCT2+1
  BCS TXRI1
  LDA #$00              ; wider than the page: from the left
  STA MCT2
  STA MCT2+1
TXRI1:
  JSR TXROW
  JMP TXPUT

; A = the first row of the line that is the argument at 4.
TXROW:
  LDY #$04
  LDA (MCSP),Y
  ASL A
  ASL A
  ASL A
  CLC
  ADC TXTOP
  RTS

; void text_small(unsigned x, unsigned char y, const char* s, unsigned char color):
; capital letters and digits of 3 by 5 pixels, 4 columns apart, over the picture.
F_text_small:
  JSR TXAT
  LDY #$04
  LDA (MCSP),Y
  CMP #196
  BCC TXSM1
TXSM0:
  RTS
TXSM1:
  JSR TXWHERE
  BCC TXSM0
  STA MCT2+1
  JSR TXSETUP
TXSM3:
  LDA MCT2+1            ; does another one fit?
  BNE TXSM2
  LDA MCT2
  CMP #$03
  BCC TXSM0
TXSM2:
  LDY #$00
  LDA (MCZA),Y
  BEQ TXSM0
  CMP #$61              ; small letters look like the large ones
  BCC TXSM4
  SBC #$20
TXSM4:
  SEC
  SBC #$30
  CMP #$0A
  BCC TXSM5
  SBC #$07
  CMP #$0A
  BCC TXSM9
  CMP #$24
  BCS TXSM9
TXSM5:
  ASL A
  TAX
  LDA TXTINY,X
  STA MCT1
  LDA TXTINY+1,X
  STA MCT1+1
  LDX #$00
TXSM6:
  ASL MCT1+1            ; its pixels, 15 bits from the left
  ROL MCT1
  LDA TXINK
  BCS TXSM7
  EOR #$FF              ; what is left out
TXSM7:
  STA TXCELL,X
  INX
  CPX #$0F
  BNE TXSM6
  LDA TXINK
  EOR #$FF
  STA TXMKEY
  LDA #<TXCELL
  STA TXOFF
  LDA #>TXCELL
  STA TXOFF+1
  LDA MCZB
  STA TXTO
  LDA MCZB+1
  STA TXTO+1
  LDA #$00
  STA TXBANK            ; main memory
  LDA #$03
  STA TXLEN
  STA TXSSTR
  LDA #$05
  STA TXROWS
  LDA #$08              ; copy but for the key
  STA TXCMD
TXSM9:
  CLC
  LDA MCZB
  ADC #$04
  STA MCZB
  BCC TXSMA
  INC MCZB+1
TXSMA:
  SEC
  LDA MCT2
  SBC #$04
  STA MCT2
  LDA MCT2+1
  SBC #$00
  STA MCT2+1
  BCC TXSMB
  INC MCZA
  BNE TXSMC
  INC MCZA+1
TXSMC:
  JMP TXSM3
TXSMB:
  RTS

TXTOP:
  .byte 0
TXPAPER:
  .byte 0
TXTINY:                 ; 0 to 9 and A to Z, three bits a row
  .byte $F6, $DE, $59, $2E, $E7, $CE, $E7, $9E, $B7, $92, $F3, $9E
  .byte $F3, $DE, $E4, $A4, $F7, $DE, $F7, $9E, $57, $DA, $D7, $5C
  .byte $72, $46, $D6, $DC, $F3, $4E, $F3, $48, $72, $D6, $B7, $DA
  .byte $E9, $2E, $24, $D4, $B7, $5A, $92, $4E, $BF, $DA, $D6, $DA
  .byte $56, $D4, $D7, $48, $56, $E6, $D7, $5A, $71, $1C, $E9, $24
  .byte $B6, $DE, $B6, $D4, $B7, $FA, $B5, $5A, $B5, $24, $E5, $2E
TXKIND:                 ; what the dyed font is for: 1 paper, 2 over a picture
  .byte 0
TXCOLOR:                ; and its color
  .byte 0
TXBRACE:
  .byte 0
TXINK:
  .byte 0
TXBITS:
  .byte 0, 0, 0, 0, 0, 0, 0, 0
TXCELL:
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0
