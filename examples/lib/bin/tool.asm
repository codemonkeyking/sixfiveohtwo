; tool.asm - what the commands of the shell in /bin share (ADR 0151).
;
; The first include of such a program. It sets the origin and jumps to `main`,
; and brings the arguments, the input files and the error messages. The
; program has to define two labels: `main`, and `tool`, its name with a NUL.
; Unlike the files of include/ it has code.

.include "../../../include/os.asm"

TCOUT    = $FDED ; kernal COUT
TPRINT   = $E400 ; kernal PRINT: the string at TTEXT
TTEXT    = $0E
STDSTAT  = $08A0 ; standard-I/O port (ADR 0068): bit 7 output, bit 6 input
STDHOLD  = $01   ;   is redirected; write 1 to reach the screen and keyboard
WORDS    = $0700 ; low bytes of the arguments' addresses; the loader is done

ARGC     = $D0 ; arguments
ARGX     = $D1 ; the next one to open
INKIND   = $D2 ; the open input: 0 standard input, 1 a file, $80 none
INFD     = $D3 ; its handle
INPOS    = $D4 ; next byte of the block in IOBUF, or of the typed line
INEND    = $D5 ;   and where it ends, 0 for 256
INHAS    = $D6 ; nonzero while the block or line has bytes
KEEPX    = $D7
KEEPY    = $D8

* = $0A00
  JMP main

; Split the arguments in place into NUL-terminated words, whose own spaces the
; shell passes as ARGSP (ADR 0156).
args:
  LDX #0
  LDY #0
ar_skip:
  LDA (ARGPTR),Y
  BEQ ar_end
  INY
  CMP #$20
  BEQ ar_skip
  DEY
  TYA
  CLC
  ADC ARGPTR
  STA WORDS,X
  INX
ar_word:
  LDA (ARGPTR),Y
  BEQ ar_end
  CMP #$20
  BEQ ar_cut
  CMP #ARGSP
  BNE ar_next
  LDA #$20
  STA (ARGPTR),Y
ar_next:
  INY
  BNE ar_word
ar_cut:
  LDA #0
  STA (ARGPTR),Y
  INY
  BNE ar_skip
ar_end:
  STX ARGC
  RTS

; PATHPTR = argument X. Keeps X.
setpath:
  LDA WORDS,X
  STA PATHPTR
  LDA ARGPTRH
  STA PATHPTRH
  RTS

; Open PATHPTR for reading -> INFD. Carry set: A = the error.
openr:
  LDA #OMREAD
  STA OMODE
  JSR SYSOPEN
  BCS or_rts
  LDA FD
  STA INFD
or_rts:
  RTS

closer:
  LDA INFD
  STA FD
  JMP SYSCLOSE

; The files of a command that also reads standard input: infirst with X = the
; first argument that is one, then innext until it gives carry set. A file that
; cannot be read is reported and left out. The path stays at PATHPTR.
infirst:
  STX ARGX
  LDA #$80
  STA INKIND
  CPX ARGC
  BCC in_rts
  LDA #0          ; no file: standard input, once
  STA ARGX
  STA ARGC
  STA INHAS
  STA INKIND
in_rts:
  RTS
innext:
  LDA INKIND
  BNE in_file
  LDA ARGX        ; standard input
  BNE in_end
  INC ARGX
  CLC
  RTS
in_file:
  BMI in_open
  JSR closer
  LDA #$80
  STA INKIND
in_open:
  LDX ARGX
  CPX ARGC
  BCS in_rts
  INC ARGX
  JSR setpath
  JSR openr
  BCS in_bad
  BIT DFLAG
  BPL in_ok
  JSR closer
  LDA #EISDIR
in_bad:
  JSR fail
  JMP in_open
in_ok:
  LDA #1
  STA INKIND
  LDA #0
  STA INHAS
  CLC
  RTS
in_end:
  SEC
  RTS

; The next block of the file in IOBUF, COUNT bytes. Carry set at its end, or
; after an error, which is reported.
block:
  LDA INFD
  STA FD
  JSR SYSREAD
  BCS bl_bad
  LDA COUNT
  ORA COUNTH
  BEQ in_end
  CLC
  RTS
bl_bad:
  JSR fail
  SEC
  RTS

; Make sure that the block in IOBUF has bytes, from INPOS up to INEND. Carry set
; at the end of the file.
refill:
  LDA INHAS
  BNE re_ok
  JSR block
  BCS re_rts
  LDA COUNT
  STA INEND
  LDA #0
  STA INPOS
  INC INHAS
re_ok:
  CLC
re_rts:
  RTS

; The next byte of the input in A, with LF at the end of a line. Carry set at
; the end of the input. Typed lines come from the shell's line editor.
getb:
  LDA INKIND
  BEQ gb_std
  LDA INHAS
  BNE gb_byte
  JSR refill
  BCS gb_rts
gb_byte:
  LDY INPOS
  LDA IOBUF,Y
  INY
  STY INPOS
  CPY INEND
  BNE gb_ok
  DEC INHAS
gb_ok:
  CLC
gb_rts:
  RTS
gb_std:
  BIT STDSTAT
  BVC gb_typed
  JSR $FD0C       ; RDKEY
  CMP #$04
  BEQ in_end
  CMP #$0D
  BNE gb_ok
  LDA #$0A
  BNE gb_ok
gb_typed:
  LDA INHAS
  BNE gb_char
  LDA #STDHOLD
  STA STDSTAT
  JSR SHGETLN
  LDA #0
  STA STDSTAT
  STA INPOS
  BCS gb_rts
  INC INHAS
gb_char:
  LDY INPOS
  CPY SHLINEN
  BEQ gb_line
  LDA SHLINE,Y
  INC INPOS
  CLC
  RTS
gb_line:
  DEC INHAS
  LDA #$0A
  CLC
  RTS

; Print "<tool>: <PATHPTR>: <message for A>" and leave exit status 1.
fail:
  PHA
  JSR toolname
  LDA PATHPTR
  LDX PATHPTRH
  JSR puts
  JSR sep
  JMP fl_msg
; Print "<tool>: <message for A>".
opfail:
  PHA
  JSR toolname
fl_msg:
  LDA #1
  STA EXITST
  PLA
  JSR SHERRT
; Print the string at A (low) and X (high), and a new line.
putline:
  JSR puts
crout:
  LDA #$0D
; Print A, LF as a new line. Keeps X and Y.
out:
  STX KEEPX
  STY KEEPY
  CMP #$0A
  BNE ou_go
  LDA #$0D
ou_go:
  JSR TCOUT
  LDX KEEPX
  LDY KEEPY
  RTS

toolname:
  LDA #<tool
  LDX #>tool
  JSR puts
sep:
  LDA #$3A
  JSR out
  LDA #$20
  BNE out

; Print the string at A (low) and X (high).
puts:
  STA TTEXT
  STX TTEXT+1
  JMP TPRINT
