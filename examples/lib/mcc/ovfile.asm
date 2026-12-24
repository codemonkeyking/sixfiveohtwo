; ovfile.asm - segments that stay in the image file, for mini-C (ADR 0130).
;
; mcc includes this in a program that has a segment above 5. The program opens
; its own image when it starts, finds its segments there, and keeps the file
; open, so that MCFAR can read one into the window. It is one of the four file
; handles. mcc defines MCOVSEGS, one more than the last segment, and MCOVTAB,
; 130 zeroed bytes for a table of 26 rows. Its five columns say where a
; segment starts in the file (low, middle and high byte) and how long it is
; (low and high).
; A program without such segments includes ovnone.asm instead.

MCFLCMD = $08C0 ; the file device (ADR 0099)
MCFLERR = $08C1
MCFLHND = $08C2
MCFLMOD = $08C3
MCFLPTH = $08C4
MCFLBUF = $08C6
MCFLCNT = $08C8
MCFLSIZ = $08CB ; the position, for seek

MCOVFH:
  .byte $FF       ; handle of the image, $FF for none
MCOVPOS:
  .byte $00, $00, $00
MCOVREM:
  .byte $00, $00  ; bytes of the segment that are still to be read
MCOVCNT:
  .byte $00       ; segment records that are left, or bytes asked for
MCOVASK:
  .byte $00

; MCOVOPEN opens the image, whose path the loader left in MCIOBUF, and fills in
; the table. The image must be this program's: its main bytes end at MCEND.
MCOVOPEN:
  LDA #$FF
  STA MCOVFH
  LDA #<MCIOBUF
  STA MCFLPTH
  LDA #>MCIOBUF
  STA MCFLPTH+1
  LDA #$00
  STA MCFLMOD
  STA MCOVPOS
  STA MCOVPOS+1
  STA MCOVPOS+2
  LDA #$01        ; open
  STA MCFLCMD
  LDA MCFLERR
  BNE MCOVOP9
  LDA MCFLHND
  STA MCOVFH
  LDA #$08
  JSR MCOVGET
  LDA MCIOBUF
  AND MCIOBUF+1
  CMP #$FF
  BNE MCOVOP9
  CLC
  LDA MCIOBUF+2
  ADC MCIOBUF+4
  TAX
  LDA MCIOBUF+3
  ADC MCIOBUF+5
  CMP #>MCEND
  BNE MCOVOP9
  CPX #<MCEND
  BNE MCOVOP9
  LDX MCIOBUF+4
  LDY MCIOBUF+5
  JSR MCOVSKIP
  LDA #$01
  JSR MCOVGET
  LDA MCIOBUF
  STA MCOVCNT
MCOVOP1:
  LDA MCOVCNT
  BEQ MCOVOP4
  DEC MCOVCNT
  LDA #$03
  JSR MCOVGET
  SEC
  LDA MCIOBUF
  SBC #$06
  BCC MCOVOP2
  TAX
  LDA MCOVPOS
  STA MCOVTAB,X
  LDA MCOVPOS+1
  STA MCOVTAB+26,X
  LDA MCOVPOS+2
  STA MCOVTAB+52,X
  LDA MCIOBUF+1
  STA MCOVTAB+78,X
  LDA MCIOBUF+2
  STA MCOVTAB+104,X
MCOVOP2:
  LDX MCIOBUF+1
  LDY MCIOBUF+2
  JSR MCOVSKIP
  JMP MCOVOP1
MCOVOP9:
  JMP MCOVFAIL
MCOVOP4:
  LDX #MCOVSEGS   ; every segment must have been there
MCOVOP5:
  DEX
  CPX #$06
  BCC MCOVOP6
  LDA MCOVTAB+72,X ; the length of segment X, in row X - 6
  ORA MCOVTAB+98,X
  BNE MCOVOP5
  BEQ MCOVOP9
MCOVOP6:
  RTS

; MCOVGET reads the next A bytes of the image to MCIOBUF.
MCOVGET:
  STA MCOVASK
  STA MCFLCNT
  LDA #$00
  STA MCFLCNT+1
  LDA #<MCIOBUF
  STA MCFLBUF
  LDA #>MCIOBUF
  STA MCFLBUF+1
  LDA MCOVPOS
  STA MCFLSIZ
  LDA MCOVPOS+1
  STA MCFLSIZ+1
  LDA MCOVPOS+2
  STA MCFLSIZ+2
  JSR MCOVSEEK
  LDA #$02        ; read
  STA MCFLCMD
  LDA MCFLERR
  BNE MCOVFAIL
  LDX MCFLCNT
  CPX MCOVASK
  BNE MCOVFAIL
  LDY #$00

; MCOVSKIP moves MCOVPOS on by X (low) and Y (high).
MCOVSKIP:
  CLC
  TXA
  ADC MCOVPOS
  STA MCOVPOS
  TYA
  ADC MCOVPOS+1
  STA MCOVPOS+1
  BCC MCOVSK1
  INC MCOVPOS+2
MCOVSK1:
  RTS

; MCOVSEEK moves the image to the position in MCFLSIZ.
MCOVSEEK:
  LDA MCOVFH
  STA MCFLHND
  LDA #$0D        ; seek
  STA MCFLCMD
  LDA MCFLERR
  BNE MCOVFAIL
  RTS

; MCOVFAIL ends the program with status 1. It cannot return: the code that
; called is not in the window any more.
MCOVFAIL:
  LDX #$00
MCOVFA1:
  LDA MCOVFTX,X
  BEQ MCOVFA2
  JSR MCPUTC
  INX
  BNE MCOVFA1
MCOVFA2:
  LDA #$01
  STA $AD
  JSR MCFCLOSEALL
  JSR MCOVCLOSE
  LDX MCSAVSP
  TXS
  RTS

; MCOVREAD reads segment A, 6 or more, into the window. MCFAR has a call in
; hand, so this leaves zero page alone.
MCOVREAD:
  SEC
  SBC #$06
  TAX
  LDA MCOVTAB,X
  STA MCFLSIZ
  LDA MCOVTAB+26,X
  STA MCFLSIZ+1
  LDA MCOVTAB+52,X
  STA MCFLSIZ+2
  LDA MCOVTAB+78,X
  STA MCOVREM
  LDA MCOVTAB+104,X
  STA MCOVREM+1
  JSR MCOVSEEK
  LDA #<MCOVBASE
  STA MCFLBUF
  LDA #>MCOVBASE
  STA MCFLBUF+1
  LDX MCOVREM+1
  BEQ MCOVRD2
  LDY #$02        ; read, for the whole loop
MCOVRD1:
  LDA #$00        ; whole pages
  STA MCFLCNT
  LDA #$01
  STA MCFLCNT+1
  STY MCFLCMD
  LDA MCFLERR
  BNE MCOVRD4
  LDA MCFLCNT+1
  BEQ MCOVRD4
  INC MCFLBUF+1
  DEX
  BNE MCOVRD1
MCOVRD2:
  LDA MCOVREM     ; and the rest
  BEQ MCOVRD3
  STA MCFLCNT
  LDA #$00
  STA MCFLCNT+1
  LDA #$02
  STA MCFLCMD
  LDA MCFLERR
  BNE MCOVRD4
  LDA MCFLCNT
  CMP MCOVREM
  BNE MCOVRD4
MCOVRD3:
  RTS
MCOVRD4:
  JMP MCOVFAIL

; MCOVCLOSE gives the handle back.
MCOVCLOSE:
  LDA MCOVFH
  BMI MCOVCL1
  STA MCFLHND
  LDA #$04        ; close
  STA MCFLCMD
  LDA #$FF
  STA MCOVFH
MCOVCL1:
  RTS

MCOVFTX:
  .text "mcc: cannot read the program's segments"
  .byte $0A, $00
