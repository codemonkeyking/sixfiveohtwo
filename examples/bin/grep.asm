; grep.asm - print the lines that hold a text, of files or of standard input:
; grep [-inv] text [file...] (ADR 0151).
;
; The text has no special characters. -i ignores the case of letters, -n prints
; the number of each line, -v prints the lines without the text. The exit status
; is 0 when a line was printed, 1 when none was, and 2 after an error.
;
; A line is held in 4,096 bytes; what is longer is searched in such pieces.

.include "../lib/bin/tool.asm"

TPRINTN  = $E403 ; kernal PRINTN: TLEN bytes at TTEXT, LF as a new line
TLEN     = $14
LINEBUF  = $2000
LINETOP  = $30   ; high byte of its end

TEXT     = $C0 ; the text ($C0/$C1)
TEXTLEN  = $C2
ENDP     = $C3 ; end of the line ($C3/$C4)
AT       = $C5 ; page of the line that is scanned ($C5/$C6)
PLACE    = $C7 ; where the text is compared ($C7/$C8)
NOCASE   = $C9 ; nonzero with -i,
NUMBERS  = $CA ;   -n,
WITHOUT  = $CB ;   and -v
MANY     = $CC ; nonzero with several files
PRINTED  = $CD ; nonzero after a line was printed
MIDDLE   = $CE ; nonzero when the line goes on from the piece before
FIRST    = $CF ; first character of the text
LINENO   = $E0 ; 24 bits
VALUE    = $E3 ; scratch of the decimal print, 24 bits
LASTAT   = $E6 ; the last place where the text fits ($E6/$E7)
OTHER    = $E8 ; FIRST as a capital with -i, else the same

main:
  LDX #6
  LDA #0
zero:
  STA NOCASE,X    ; up to FIRST
  DEX
  BPL zero
  JSR args
  LDX #0
option:
  CPX ARGC
  BCS bad         ; no text
  JSR setpath
  LDY #0
  LDA (PATHPTR),Y
  CMP #$2D
  BNE text
letter:
  INY
  LDA (PATHPTR),Y
  BEQ after
  CMP #$69
  BNE not_i
  STA NOCASE
  JMP letter
not_i:
  CMP #$6E
  BNE not_n
  STA NUMBERS
  JMP letter
not_n:
  CMP #$76
  BNE bad
  STA WITHOUT
  JMP letter
after:
  INX
  BNE option
bad:
  LDA #2
  STA EXITST
  LDA #<m_usage
  LDX #>m_usage
  JMP putline

text:
  LDA PATHPTR
  STA TEXT
  LDA PATHPTRH
  STA TEXT+1
  LDY #$FF
measure:
  INY
  LDA (TEXT),Y
  BEQ measured
  JSR fold
  STA (TEXT),Y
  JMP measure
measured:
  STY TEXTLEN
  LDY #0
  LDA (TEXT),Y
  STA FIRST
  STA OTHER
  BIT NOCASE
  BVC no_other
  CMP #$61
  BCC no_other
  CMP #$7B
  BCS no_other
  AND #$DF
  STA OTHER
no_other:
  INX
  TXA
  CLC
  ADC #1
  CMP ARGC
  BCS one         ; one file, or none
  INC MANY
one:
  JSR infirst
file:
  JSR innext
  BCS finish
  LDA #0
  STA LINENO
  STA LINENO+1
  STA LINENO+2
  STA MIDDLE
line:
  JSR getline
  BCS file
  JSR search
  LDA #0          ; carry is set when the text is there
  ROL A
  LDX WITHOUT
  BEQ wanted
  EOR #1
wanted:
  TAX
  BEQ line
  JSR show
  JMP line
finish:
  LDA EXITST
  BEQ clean
  LDA #2
  BNE leave
clean:
  LDA PRINTED
  EOR #1
leave:
  STA EXITST
  RTS

; Read a line, or a piece of one, to LINEBUF, up to ENDP. Carry set at the end
; of the input.
getline:
  LDA #<LINEBUF
  STA ENDP
  LDA #>LINEBUF
  STA ENDP+1
  LDA MIDDLE
  BNE gl_byte
  INC LINENO
  BNE gl_byte
  INC LINENO+1
  BNE gl_byte
  INC LINENO+2
gl_byte:
  LDA INKIND
  BNE gl_file
  JSR getb
  BCS gl_last
  CMP #$0A
  BEQ gl_whole
  LDY #0
  STA (ENDP),Y
  INC ENDP
  BNE gl_byte
  INC ENDP+1
  LDA ENDP+1
  CMP #LINETOP
  BNE gl_byte
gl_full:
  STA MIDDLE
  CLC
  RTS
gl_file:
  JSR refill      ; a file is copied without a call for each byte
  BCS gl_last
  LDX INPOS
  LDY ENDP        ; ENDP itself is the page meanwhile
  LDA #0
  STA ENDP
gl_copy:
  LDA IOBUF,X
  INX
  CMP #$0A
  BEQ gl_lf
  STA (ENDP),Y
  INY
  BEQ gl_page
gl_on:
  CPX INEND
  BNE gl_copy
  STY ENDP
  DEC INHAS
  JMP gl_byte
gl_page:
  INC ENDP+1
  LDA ENDP+1
  CMP #LINETOP
  BNE gl_on
  JSR gl_took
  LDA #LINETOP
  BNE gl_full
gl_lf:
  STY ENDP
  JSR gl_took
gl_whole:
  LDA MIDDLE      ; the LF right after a full piece ends it, and is no line
  BEQ gl_line
  LDA #0
  STA MIDDLE
  LDA ENDP
  BNE gl_line
  LDA ENDP+1
  CMP #>LINEBUF
  BNE gl_line
  JMP getline
gl_line:
  CLC
  RTS
gl_last:
  LDA ENDP        ; a last line without LF
  BNE gl_line
  LDA ENDP+1
  CMP #>LINEBUF
  BNE gl_line
  SEC
  RTS

; The block was read up to X.
gl_took:
  STX INPOS
  CPX INEND
  BNE gt_rts
  DEC INHAS
gt_rts:
  RTS

; Carry set when the line holds the text.
search:
  SEC             ; LASTAT = the last place where the text fits
  LDA ENDP
  SBC TEXTLEN
  STA LASTAT
  LDA ENDP+1
  SBC #0
  STA LASTAT+1
  LDY #0
  LDA FIRST       ; behind the line, so that the scan always ends
  STA (ENDP),Y
  STY AT
  LDA #>LINEBUF
  STA AT+1
se_scan:
  LDA (AT),Y
  CMP FIRST
  BEQ se_hit
  CMP OTHER
  BEQ se_hit
se_step:
  INY
  BNE se_scan
  INC AT+1
  BNE se_scan
se_hit:
  LDA AT+1
  STA PLACE+1
  STY PLACE
  LDA LASTAT
  CMP PLACE
  LDA LASTAT+1
  SBC PLACE+1
  BCC se_rts      ; past the last place
  LDY #0
se_more:
  INY
  CPY TEXTLEN
  BEQ se_rts      ; carry is set
  LDA (PLACE),Y
  JSR fold
  CMP (TEXT),Y
  BEQ se_more
  LDY PLACE
  JMP se_step
se_rts:
  RTS

; A capital letter as a small one with -i. Keeps X and Y.
fold:
  BIT NOCASE      ; $69 has bit 6 set
  BVC fo_rts
  CMP #$41
  BCC fo_rts
  CMP #$5B
  BCS fo_rts
  ORA #$20
fo_rts:
  RTS

; Print the line, after the file's name and the number if they are wanted.
show:
  LDA #1
  STA PRINTED
  LDA MANY
  BEQ sh_number
  LDA PATHPTR
  LDX PATHPTRH
  JSR puts
  LDA #$3A
  JSR out
sh_number:
  LDA NUMBERS
  BEQ sh_line
  JSR decimal
  LDA #$3A
  JSR out
sh_line:
  LDA #<LINEBUF
  STA TTEXT
  LDA #>LINEBUF
  STA TTEXT+1
  LDA ENDP
  STA TLEN
  SEC
  LDA ENDP+1
  SBC #>LINEBUF
  STA TLEN+1
  ORA TLEN
  BEQ sh_end
  JSR TPRINTN
sh_end:
  JMP crout

; Print LINENO: divide by ten and push the digits.
decimal:
  LDX #2
de_copy:
  LDA LINENO,X
  STA VALUE,X
  DEX
  BPL de_copy
  LDA #0
  PHA             ; ends the digits
de_digit:
  LDA #0
  LDY #24
de_bit:
  ASL VALUE
  ROL VALUE+1
  ROL VALUE+2
  ROL A
  CMP #10
  BCC de_small
  SBC #10
  INC VALUE
de_small:
  DEY
  BNE de_bit
  ORA #$30
  PHA
  LDA VALUE
  ORA VALUE+1
  ORA VALUE+2
  BNE de_digit
de_print:
  PLA
  BEQ de_rts
  JSR out
  JMP de_print
de_rts:
  RTS

tool:
  .text "grep"
  .byte 0
m_usage:
  .text "usage: grep [-inv] text [file...]"
  .byte 0
