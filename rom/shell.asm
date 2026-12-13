; OS shell at $DA00 (ADR 0065). go65 -root dir boots here with dir mounted
; as /. The image starts with the syscall jump table (include/os.asm), then
; the shell: a /path$ prompt, built-ins cd, mkdir, ls [-l], cat (with
; > redirection), mon, and exit, and /bin programs for every other name.
; A command word with / runs the .asm or binary file at that path.
;
; Syscalls store a request code 13-22 at $93 and call YIELD; the host
; works on the mounted root and sets ERRNO, so carry clear means success.
; Zero page: $A0-$AF syscall arguments, $B0-$BF and $40-$4C shell scratch.
; RAM: IOBUF $1800, CWDBUF $1900, ARGBUF $1A00 (copy of the command line).

YIELD    = $F7F0
COUT     = $FDED
RDKCUR   = $D10F
KTEXT    = $FFC0
KCLS     = $FFE7
MONITOR  = $F000
OSREQ    = $93
CURCOL   = $24
KEYLAT   = $27
PACK     = $26
SHCOL    = $70

PATHPTR  = $A0
FD       = $A2
OMODE    = $A3
COUNT    = $A4
ERRNO    = $A6
DFLAG    = $A7
SIZE     = $A8
ENTRY    = $AB
ARGPTR   = $AE

SHLEN    = $B0 ; typed line length
WORDN    = $B1 ; words on the line
WORDS    = $B2 ; offsets of up to 8 words ($B2-$B9)
LONGF    = $BA ; ls -l
INFD     = $BB
OUTFD    = $BC ; $FF: the screen
PRLO     = $BD ; print / compare pointer
PRHI     = $BE
CATI     = $BF ; word being worked on
REDIR    = $40 ; word index of > (0: none)
CEND     = $41 ; first word after the cat sources
NUMB     = $42 ; 24-bit number ($42-$44)
DIGF     = $45 ; a digit was printed
DIGC     = $46
TEMPA    = $47
TEMPB    = $48
TEMPC    = $49
JVEC     = $4A ; built-in jump vector ($4A/$4B)
SAVEY    = $4C

LINE     = $0200
IOBUF    = $1800
CWDBUF   = $1900
ARGBUF   = $1A00
ENOENT   = 2
EACCES   = 13
EEXIST   = 17
ENOTDIR  = 20
EISDIR   = 21
EMFILE   = 24

* = $DA00
  JMP sys_open
  JMP sys_read
  JMP sys_write
  JMP sys_close
  JMP sys_rdir
  JMP sys_chdir
  JMP sys_mkdir
  JMP sys_getcwd
  JMP sys_exec
  JMP sys_screen
  JMP shell
  JMP abort
  JMP prompt
  JMP sys_load

sys_open:
  LDA #13
  BNE syscall
sys_read:
  LDA #14
  BNE syscall
sys_write:
  LDA #15
  BNE syscall
sys_close:
  LDA #16
  BNE syscall
sys_rdir:
  LDA #17
  BNE syscall
sys_chdir:
  LDA #18
  BNE syscall
sys_mkdir:
  LDA #19
  BNE syscall
sys_getcwd:
  LDA #20
  BNE syscall
sys_exec:
  LDA #21
  BNE syscall
sys_load:
  LDA #24
  BNE syscall
sys_screen:
  STA OMODE
  LDA #22
syscall:
  STA OSREQ
  JSR YIELD
  LDA ERRNO
  CMP #1
  RTS

; Cold entry: text mode, shell color, clear screen.
shell:
  JSR KTEXT
  LDA #SHCOL
  STA PACK
  JSR KCLS

; Every command line starts here: all handles closed, line input, text
; mode, shell color, a fresh row, then the /path$ prompt.
prompt:
  LDX #$FF
  TXS
  JSR settle
pr_row:
  JSR sys_getcwd
  LDA #<CWDBUF
  LDX #>CWDBUF
  JSR puts
  LDA #$24
  JSR out
  LDA #$20
  JSR out
  JSR getline
  BCS prompt
  JSR tokenize
  LDA WORDN
  BEQ prompt
  LDX #0
  JSR wordptr
  LDX #0
  STX TEMPA
d_loop:
  LDA bnames,X
  BEQ d_bin
  JSR match
  BEQ d_hit
  INC TEMPA
  JMP d_loop
d_hit:
  LDA TEMPA
  ASL A
  TAX
  LDA btab,X
  STA JVEC
  LDA btab+1,X
  STA JVEC+1
  JMP (JVEC)

; Not built in: load /bin/<word 0> and JSR it with ARGPTR at the rest of
; the line.
d_bin:
  LDX #0
  JSR setpath
  JSR sys_exec
  BCC d_run
  CMP #ENOENT
  BNE d_err
  LDA IOBUF     ; a path's error has text; a /bin miss has none
  BNE d_err
  JSR name0
  LDA #<m_cnf
  LDX #>m_cnf
  JSR puts
  JMP prompt
d_err:
  JSR name0
  LDA #<IOBUF
  LDX #>IOBUF
  JSR puts
  JMP prompt
d_run:
  LDA #>ARGBUF
  STA ARGPTR+1
  LDA SHLEN
  LDX WORDN
  CPX #2
  BCC d_noarg
  LDA WORDS+1
d_noarg:
  STA ARGPTR
  JSR d_call
  JMP prompt
d_call:
  JMP (ENTRY)

; The host stops a program here (Ctrl+C, an unknown opcode): it leaves the
; reason in IOBUF. Print it on a fresh text row, then prompt.
abort:
  LDX #$FF
  TXS
  JSR settle
  LDA #<IOBUF
  LDX #>IOBUF
  JSR puts
  JSR crout
  JMP pr_row

; Close every handle, leave full screen, and start a fresh text row in
; the shell color.
settle:
  LDA #$FF
  STA FD
  JSR sys_close
  LDA #0
  STA KEYLAT
  JSR sys_screen
  JSR KTEXT
  LDA #SHCOL
  STA PACK
  LDA CURCOL
  BEQ st_ok
  JSR crout
st_ok:
  RTS

; Print word 0 and ": ".
name0:
  LDX #0
  JSR wordptr
  JSR putpr
  LDA #<m_sep
  LDX #>m_sep
  JMP puts

; Print "<word 0>: <PATHPTR>: <message for A>", then a new line.
fail:
  PHA
  JSR name0
  LDA PATHPTR
  LDX PATHPTR+1
  JSR puts
  LDA #<m_sep
  LDX #>m_sep
  JSR puts
  PLA
  JSR errmsg
  JMP crout

; Print the message for error code A.
errmsg:
  LDX #0
em_find:
  LDY ecode,X
  BEQ em_put
  CMP ecode,X
  BEQ em_put
  INX
  BNE em_find
em_put:
  LDA emlo,X
  PHA
  LDA emhi,X
  TAX
  PLA
  JMP puts

; cd [dir]: no argument goes to /.
b_cd:
  LDA WORDN
  CMP #2
  BCS cd_arg
  LDA #<s_root
  STA PATHPTR
  LDA #>s_root
  STA PATHPTR+1
  JMP cd_go
cd_arg:
  LDX #1
  JSR setpath
cd_go:
  JSR sys_chdir
  BCC cd_ok
  JSR fail
cd_ok:
  JMP prompt

; mkdir dir
b_mkdir:
  LDA WORDN
  CMP #2
  BCS mk_arg
  JSR name0
  LDA #<m_miss
  LDX #>m_miss
  JSR puts
  JMP prompt
mk_arg:
  LDX #1
  JSR setpath
  JSR sys_mkdir
  BCC mk_ok
  JSR fail
mk_ok:
  JMP prompt

; ls [-l] [path]
b_ls:
  LDA #0
  STA LONGF
  LDA #<s_dot
  STA PATHPTR
  LDA #>s_dot
  STA PATHPTR+1
  LDX #1
ls_args:
  CPX WORDN
  BCS ls_open
  LDY WORDS,X
  LDA LINE,Y
  CMP #$2D
  BNE ls_path
  LDA LINE+1,Y
  CMP #$6C
  BNE ls_next
  STA LONGF
  JMP ls_next
ls_path:
  STX CATI
  JSR setpath
  LDX CATI
ls_next:
  INX
  BNE ls_args
ls_open:
  LDA #0
  STA OMODE
  JSR sys_open
  BCC ls_ok
  JSR fail
  JMP prompt
ls_ok:
  LDA FD
  STA INFD
  BIT DFLAG
  BMI ls_dir
  LDA PATHPTR
  STA PRLO
  LDA PATHPTR+1
  STA PRHI
  JSR entry
  JMP prompt
ls_dir:
  LDA INFD
  STA FD
  JSR sys_rdir
  BCS ls_end
  LDA COUNT
  BEQ ls_end
  LDA #<IOBUF
  STA PRLO
  LDA #>IOBUF
  STA PRHI
  JSR entry
  JMP ls_dir
ls_end:
  JMP prompt

; Print one listing line for the name at PRLO/PRHI with DFLAG and SIZE.
entry:
  LDA LONGF
  BEQ en_name
  LDA #$2D
  BIT DFLAG
  BPL en_type
  LDA #$64
en_type:
  JSR out
  LDA #$20
  JSR out
  BIT DFLAG
  BPL en_size
  LDX #7
en_pad:
  LDA #$20
  JSR out
  DEX
  BNE en_pad
  LDA #$2D
  JSR out
  JMP en_gap
en_size:
  LDA SIZE
  STA NUMB
  LDA SIZE+1
  STA NUMB+1
  LDA SIZE+2
  STA NUMB+2
  JSR num8
en_gap:
  LDA #$20
  JSR out
en_name:
  JSR putpr
  BIT DFLAG
  BPL en_cr
  LDA #$2F
  JSR out
en_cr:
  JMP crout

; Print NUMB as eight right-aligned decimal columns.
num8:
  LDX #0
  STX DIGF
n_dig:
  LDA #0
  STA DIGC
n_sub:
  SEC
  LDA NUMB
  SBC p10lo,X
  STA TEMPA
  LDA NUMB+1
  SBC p10md,X
  STA TEMPB
  LDA NUMB+2
  SBC p10hi,X
  BCC n_put
  STA NUMB+2
  LDA TEMPB
  STA NUMB+1
  LDA TEMPA
  STA NUMB
  INC DIGC
  JMP n_sub
n_put:
  LDA DIGC
  ORA DIGF
  BNE n_digit
  CPX #7
  BEQ n_digit
  LDA #$20
  BNE n_out
n_digit:
  LDA #1
  STA DIGF
  LDA DIGC
  ORA #$30
n_out:
  STX TEMPC
  JSR out
  LDX TEMPC
  INX
  CPX #8
  BNE n_dig
  RTS

; cat file... [> file] and cat > file (typed lines until Ctrl+D).
b_cat:
  LDA #0
  STA REDIR
  LDX #1
ca_find:
  CPX WORDN
  BCS ca_found
  LDY WORDS,X
  LDA LINE,Y
  CMP #$3E
  BNE ca_next
  LDA LINE+1,Y
  BNE ca_next
  STX REDIR
  JMP ca_found
ca_next:
  INX
  BNE ca_find
ca_found:
  LDA #$FF
  STA OUTFD
  LDA WORDN
  STA CEND
  LDX REDIR
  BEQ ca_src
  STX CEND
  INX
  CPX WORDN
  BCC ca_out
  JSR name0
  LDA #<m_miss
  LDX #>m_miss
  JSR puts
  JMP prompt
ca_out:
  JSR setpath
  LDA #1
  STA OMODE
  JSR sys_open
  BCC ca_outok
  JSR fail
  JMP prompt
ca_outok:
  LDA FD
  STA OUTFD
  LDA CEND
  CMP #2
  BCS ca_src
  JMP ca_type
ca_src:
  LDX #1
ca_loop:
  STX CATI
  CPX CEND
  BCC ca_open
  JMP prompt
ca_open:
  JSR setpath
  LDA #0
  STA OMODE
  JSR sys_open
  BCC ca_inok
  JSR fail
  JMP ca_more
ca_inok:
  LDA FD
  STA INFD
ca_read:
  LDA INFD
  STA FD
  JSR sys_read
  BCC ca_got
  JSR fail
  JMP ca_close
ca_got:
  LDA COUNT
  ORA COUNT+1
  BEQ ca_close
  LDA OUTFD
  BMI ca_screen
  STA FD
  JSR sys_write
  BCC ca_read
  JSR fail
  JMP prompt
ca_screen:
  JSR pbuf
  JMP ca_read
ca_close:
  LDA INFD
  STA FD
  JSR sys_close
ca_more:
  LDX CATI
  INX
  JMP ca_loop

; cat > file: each typed line plus LF until Ctrl+D on an empty line.
ca_type:
  JSR getline
  BCC ca_line
  JMP prompt
ca_line:
  LDY #0
ca_copy:
  CPY SHLEN
  BEQ ca_lf
  LDA LINE,Y
  STA IOBUF,Y
  INY
  BNE ca_copy
ca_lf:
  LDA #$0A
  STA IOBUF,Y
  INY
  STY COUNT
  LDA #0
  STA COUNT+1
  LDA OUTFD
  STA FD
  JSR sys_write
  BCC ca_type
  JSR fail
  JMP prompt

; Print COUNT bytes of IOBUF, LF as a new line.
pbuf:
  LDY #0
pb_loop:
  LDA COUNT+1
  BNE pb_go
  CPY COUNT
  BEQ pb_done
pb_go:
  LDA IOBUF,Y
  CMP #$0A
  BNE pb_put
  LDA #$0D
pb_put:
  JSR out
  INY
  BNE pb_loop
pb_done:
  RTS

; mon [path]: load the file at path (printing its load address) and enter
; the monitor without running it.
b_mon:
  LDA WORDN
  CMP #2
  BCC mo_go
  LDX #1
  JSR setpath
  JSR sys_load
  BCC mo_ok
  JSR name0
  LDA PATHPTR
  LDX PATHPTR+1
  JSR puts
  LDA #<m_sep
  LDX #>m_sep
  JSR puts
  LDA #<IOBUF
  LDX #>IOBUF
  JSR puts
  JMP prompt
mo_ok:
  LDA #$24
  JSR out
  LDA ENTRY+1
  JSR hexout
  LDA ENTRY
  JSR hexout
  JSR crout
mo_go:
  JMP MONITOR

; Print A as two hex digits.
hexout:
  PHA
  LSR A
  LSR A
  LSR A
  LSR A
  JSR hexdig
  PLA
  AND #$0F
hexdig:
  CMP #10
  BCC hd_num
  ADC #6
hd_num:
  ADC #$30
  JMP out

; exit ends the session (request 23). The monitor's X and Q (request 4)
; come back to the prompt instead while a root is mounted.
b_exit:
  LDA #23
  STA OSREQ
  JSR YIELD
  JMP prompt

; Read a line into LINE with the cursor; length in SHLEN. Return ends it
; (carry clear, new line printed); Ctrl+D on an empty line returns carry
; set.
getline:
  LDA #0
  STA SHLEN
gl_rd:
  JSR RDKCUR
  CMP #$0D
  BEQ gl_cr
  CMP #$04
  BNE gl_nd
  LDY SHLEN
  BNE gl_rd
  SEC
  RTS
gl_nd:
  CMP #$08
  BEQ gl_bs
  CMP #$7F
  BEQ gl_bs
  CMP #$20
  BCC gl_rd
  LDY SHLEN
  CPY #254
  BEQ gl_rd
  STA LINE,Y
  INC SHLEN
  JSR out
  JMP gl_rd
gl_bs:
  LDA SHLEN
  BEQ gl_rd
  DEC SHLEN
  LDA #$08
  JSR out
  LDA #$20
  JSR out
  LDA #$08
  JSR out
  JMP gl_rd
gl_cr:
  JSR crout
  CLC
  RTS

; NUL-terminate LINE, copy it to ARGBUF, then split it in place into up to
; eight NUL-terminated words.
tokenize:
  LDY SHLEN
  LDA #0
  STA LINE,Y
  LDY #0
tk_copy:
  LDA LINE,Y
  STA ARGBUF,Y
  BEQ tk_split
  INY
  BNE tk_copy
tk_split:
  LDX #0
  LDY #0
tk_skip:
  LDA LINE,Y
  BEQ tk_end
  CMP #$20
  BNE tk_word
  INY
  BNE tk_skip
tk_word:
  CPX #8
  BEQ tk_end
  TYA
  STA WORDS,X
  INX
tk_in:
  INY
  LDA LINE,Y
  BEQ tk_end
  CMP #$20
  BNE tk_in
  LDA #0
  STA LINE,Y
  INY
  BNE tk_skip
tk_end:
  STX WORDN
  RTS

; PRLO/PRHI := word X; setpath also sets PATHPTR.
wordptr:
  LDA WORDS,X
  STA PRLO
  LDA #>LINE
  STA PRHI
  RTS
setpath:
  LDA WORDS,X
  STA PATHPTR
  LDA #>LINE
  STA PATHPTR+1
  RTS

; Compare the word at PRLO/PRHI with the name at bnames+X. Z set when
; equal. X ends after the name either way.
match:
  LDY #0
mt_loop:
  LDA bnames,X
  CMP (PRLO),Y
  BNE mt_skip
  INX
  INY
  CMP #0
  BNE mt_loop
  RTS
mt_skip:
  LDA bnames,X
  INX
  CMP #0
  BNE mt_skip
  LDA #1
  RTS

; Print the NUL-terminated string at A (lo) / X (hi), or at PRLO/PRHI.
puts:
  STA PRLO
  STX PRHI
putpr:
  LDY #0
ps_loop:
  LDA (PRLO),Y
  BEQ ps_done
  JSR out
  INY
  BNE ps_loop
ps_done:
  RTS

crout:
  LDA #$0D
; COUT keeping X and Y.
out:
  STY SAVEY
  STX TEMPC
  JSR COUT
  LDX TEMPC
  LDY SAVEY
  RTS

bnames:
  .text "cd"
  .byte 0
  .text "mkdir"
  .byte 0
  .text "ls"
  .byte 0
  .text "cat"
  .byte 0
  .text "mon"
  .byte 0
  .text "exit"
  .byte 0
  .byte 0
btab:
  .byte <b_cd, >b_cd, <b_mkdir, >b_mkdir, <b_ls, >b_ls
  .byte <b_cat, >b_cat, <b_mon, >b_mon, <b_exit, >b_exit

; Powers of ten 10^7 .. 10^0, 24-bit.
p10lo:
  .byte $80, $40, $A0, $10, $E8, $64, $0A, $01
p10md:
  .byte $96, $42, $86, $27, $03, $00, $00, $00
p10hi:
  .byte $98, $0F, $01, $00, $00, $00, $00, $00

ecode:
  .byte ENOENT, EACCES, EEXIST, ENOTDIR, EISDIR, EMFILE, 0
emlo:
  .byte <m_noent, <m_acces, <m_exist, <m_notdir, <m_isdir, <m_mfile, <m_io
emhi:
  .byte >m_noent, >m_acces, >m_exist, >m_notdir, >m_isdir, >m_mfile, >m_io

s_root:
  .text "/"
  .byte 0
s_dot:
  .text "."
  .byte 0
m_sep:
  .text ": "
  .byte 0
m_cnf:
  .text "command not found"
  .byte $0D, 0
m_miss:
  .text "missing operand"
  .byte $0D, 0
m_noent:
  .text "No such file or directory"
  .byte 0
m_acces:
  .text "Permission denied"
  .byte 0
m_exist:
  .text "File exists"
  .byte 0
m_notdir:
  .text "Not a directory"
  .byte 0
m_isdir:
  .text "Is a directory"
  .byte 0
m_mfile:
  .text "Too many open files"
  .byte 0
m_io:
  .text "I/O error"
  .byte 0
