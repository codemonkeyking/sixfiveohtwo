; cp.asm - copy files: cp src dst, or cp src... directory (ADR 0151).
;
; A copy is written to .cp~ beside its destination and renamed, so a copy that
; fails leaves the old file, and a file can be copied onto itself.

.include "../lib/bin/tool.asm"

INTO     = $C0 ; $80 when the last argument is a directory
SRCX     = $C1 ; the argument that is copied
LASTX    = $C2 ; the last argument
OUTFD    = $C3
CODE     = $C4 ; an error, while files are closed and removed
DSTBUF   = $2000 ; path of the copy
DSTLAST  = $1FFF ; DSTBUF - 1
TMPBUF   = $2100 ; and of the file that is renamed to it

main:
  JSR args
  LDX ARGC
  CPX #2
  BCS two
  LDA #EMMISS
  JMP opfail
two:
  DEX
  STX LASTX
  JSR setpath
  LDA #0
  STA SRCX
  STA INTO
  JSR SYSSTAT
  BCS no_dir
  LDA DFLAG
  STA INTO
no_dir:
  BIT INTO
  BMI next
  LDA LASTX
  CMP #1
  BEQ next
  LDA #ENOTDIR
  JMP fail
next:
  JSR copy
  BCC copied
  JSR fail
copied:
  INC SRCX
  LDA SRCX
  CMP LASTX
  BCC next
  RTS

; Copy argument SRCX. Carry set: A = the error, and PATHPTR the argument.
copy:
  LDX SRCX
  JSR setpath
  JSR openr
  BCS co_rts
  LDA #EISDIR
  BIT DFLAG
  BMI co_input
  JSR paths
  BCS co_input
  LDA #<DSTBUF    ; a directory would take the file in
  LDX #>DSTBUF
  JSR usepath
  JSR SYSSTAT
  BCS co_open
  LDA #EISDIR
  BIT DFLAG
  BMI co_input
co_open:
  LDA #<TMPBUF
  LDX #>TMPBUF
  JSR usepath
  LDA #OMWRITE
  STA OMODE
  JSR SYSOPEN
  BCS co_input
  LDA FD
  STA OUTFD
co_block:
  LDA INFD
  STA FD
  JSR SYSREAD
  BCS co_drop
  LDA COUNT
  ORA COUNTH
  BEQ co_end
  LDA OUTFD
  STA FD
  JSR SYSWRITE
  BCC co_block
co_drop:
  STA CODE
  JSR co_close
co_remove:
  JSR SYSREMOVE   ; PATHPTR is still TMPBUF
  JMP co_error
co_end:
  JSR co_close
  LDY #$FF
co_name:
  INY
  LDA DSTBUF,Y
  STA IOBUF,Y
  BNE co_name
  JSR SYSRENAME
  BCC co_rts
  STA CODE
  JMP co_remove
co_input:
  STA CODE
  JSR closer
co_error:
  LDX SRCX
  JSR setpath
  LDA CODE
  SEC
co_rts:
  RTS
co_close:
  LDA OUTFD
  STA FD
  JSR SYSCLOSE
  JMP closer

usepath:
  STA PATHPTR
  STX PATHPTRH
  RTS

; DSTBUF = the path of the copy of the file at PATHPTR, and TMPBUF = .cp~ in
; the same directory. Carry set: A = the error, for a path over 255 characters.
paths:
  LDX LASTX
  LDA WORDS,X
  STA TTEXT
  LDA ARGPTRH
  STA TTEXT+1
  LDY #$FF
pa_copy:
  INY
  LDA (TTEXT),Y
  STA DSTBUF,Y
  BNE pa_copy
  TYA
  TAX             ; X = length of DSTBUF
  BIT INTO
  BPL pa_temp
  LDA #$2F
  CMP DSTLAST,X
  BEQ pa_base
  STA DSTBUF,X
  INX
  BEQ pa_long
pa_base:
  LDY #$FF        ; the last part of the source's path
  STY KEEPY
pa_scan:
  INY
  LDA (PATHPTR),Y
  BEQ pa_part
  CMP #$2F
  BNE pa_scan
  STY KEEPY
  BEQ pa_scan
pa_part:
  LDY KEEPY
pa_add:
  INY
  LDA (PATHPTR),Y
  STA DSTBUF,X
  BEQ pa_temp
  INX
  BNE pa_add
pa_long:
  LDA #ERRIO
  SEC
  RTS
pa_temp:
  LDX #0          ; X = offset after the last slash of DSTBUF
  LDY #0
pa_slash:
  LDA DSTBUF,Y
  STA TMPBUF,Y
  BEQ pa_hidden
  INY
  CMP #$2F
  BNE pa_slash
  TYA
  TAX
  JMP pa_slash
pa_hidden:
  LDY #0
pa_tail:
  LDA m_temp,Y
  STA TMPBUF,X
  BEQ pa_rts
  INX
  BEQ pa_long
  INY
  BNE pa_tail
pa_rts:
  CLC
  RTS

tool:
  .text "cp"
  .byte 0
m_temp:
  .text ".cp~"
  .byte 0
