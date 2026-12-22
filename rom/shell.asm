; OS shell at $D900 (ADR 0065). go65 -root dir boots here with dir mounted
; as /. The image starts with the syscall jump table (include/os.asm), then
; the shell: a /path$ prompt, built-ins cd, mkdir, ls [-l], cat, rm, mv, more,
; clear, mon, and exit, and /bin programs for every other name. The host checks
; each line for < > and | and hands the shell one stage at a time.
; A command word with / runs the .asm or binary file at that path.
;
; Syscalls store a request code (13-22, 24, 26-29) at $93 and call YIELD; the host
; works on the mounted root and sets ERRNO, so carry clear means success.
; Zero page: $A0-$AF syscall arguments, $B0-$BF and $40-$4C shell scratch.
; RAM: IOBUF $0400, CWDBUF $0500, ARGBUF $0600 (copy of the command line).

YIELD    = $F7F0
COUT     = $FDED
RDKCUR   = $D00F
KTEXT    = $FFC0
KCLS     = $FFE7
KSETPAL  = $FFDE
MONITOR  = $F000
OSREQ    = $93
CURCOL   = $24
KEYLAT   = $27
PACK     = $26
SHCOL    = $70
CLRCOL   = $F0 ; white on black, the color after clear
PALPTR   = $0A ; SETPAL source pointer ($0A/$0B)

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
PRLO     = $BD ; print / compare pointer
PRHI     = $BE
CATI     = $BF ; word being worked on
MROWS    = $40 ; more: rows shown since the last pause
MCOL     = $41 ; more: column, for wrapped rows
MREM     = $42 ; more: bytes left in IOBUF ($42/$43)
MIDX     = $44 ; more: next byte in IOBUF
MSRC     = $45 ; more: 0 standard input, else a file
NUMB     = $42 ; 24-bit number ($42-$44)
DIGF     = $45 ; a digit was printed
DIGC     = $46
TEMPA    = $47
TEMPB    = $48
TEMPC    = $49
JVEC     = $4A ; built-in jump vector ($4A/$4B)
SAVEY    = $4C
CLRNOW   = $4D ; $F0 with CLRCHK $0F: the next prompt is white on black
CLRCHK   = $4E

RDKEY    = $FD0C
STDSTAT  = $08A0 ; standard-I/O port (ADR 0068)
STDHOLD  = $01
LINE     = $0200
IOBUF    = $0400
CWDBUF   = $0500
FILECMD  = $08C0 ; file device (ADR 0099)
FILEERR  = $08C1
FILEHND  = $08C2
FILEMOD  = $08C3
FILEPTH  = $08C4
FILEBUF  = $08C6
FILECNT  = $08C8
FILEDIR  = $08CA
FILESIZ  = $08CB
ARGBUF   = $0600
MMMAIN   = $0880 ; memory manager (ADR 0067): the stage list lives in bank 1
MMOFF    = $0882
MMBANK   = $0884
MMLEN    = $0885
MMCMD    = $0887
MMSTASH  = $00
MMFETCH  = $01
PLRDX    = $50 ; pipeline parser scratch ($50-$5A); a program may overwrite it
PLWRX    = $51
PLNUM    = $52
PLWDC    = $53
PLOPR    = $54
PLPTH    = $55
PLCUR    = $56
PLLEN    = $57 ; memory-manager length ($57/$58)
PLMMC    = $59
PLSIZ    = $5A
QHEAD    = $50 ; queue head slot, then count: the same $50-$55 scratch (ADR 0106)
QCNT     = $51
QOFFL    = $52 ; slot offset in bank 1 ($52/$53)
QOFFH    = $53
QLEN     = $55 ; bytes of the line being queued, with its NUL
QMETAH   = $F5 ; bank 1 $F500 holds head and count; the 16 slots of 80 bytes are $F000-$F4FF
QSLOTH   = $F0
QMAX     = 16
QMASK    = 15
QSIZE    = 80
EFBIG    = 27
PLTAB    = $0300 ; stage table page, rebuilt from bank 1 $FC00 for every stage
PLENT    = $0310 ; 16 entries of cmd, in, out offsets; paths follow from $0340
EXITST   = $AD ; exit status: a program or the shell sets it nonzero on failure (ADR 0095)
ENOENT   = 2
EACCES   = 13
EEXIST   = 17
ENOTDIR  = 20
EISDIR   = 21
EMFILE   = 24
EBUILD   = 200 ; a .asm or .c file the machine builds with run (ADR 0100)
EIMAGE   = 201 ; the host found an image: its path is in IOBUF, load it with ldimg (ADR 0108)
ENOEXEC  = 8
FOPEN    = 1
FREAD    = 2
FCLOSE   = 4

* = $D900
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
  JMP sys_remove
  JMP sys_rename
  JMP sys_stat
  JMP sys_queue

sys_open:
  LDA #1
  BNE filecall
sys_read:
  LDA #2
  BNE filecall
sys_write:
  LDA #3
  BNE filecall
sys_close:
  LDA FD
  CMP #$FF
  BNE closeone
  JSR plkill      ; close-all also ends the pipeline
  LDA #16
  BNE syscall
closeone:
  LDA #4
  BNE filecall
sys_rdir:
  LDA #6
  BNE filecall
sys_chdir:
  LDA #7
  BNE filecall
sys_mkdir:
  LDA #8
  BNE filecall
sys_getcwd:
  LDA #9
  BNE filecall
sys_exec:
  LDA #21
  JSR syscall
  BCC sx_ok
  CMP #EIMAGE
  BNE sx_fail
  JSR ldrun
  BCC sx_ok
sx_fail:
  PHA
  JSR plkill      ; a command that cannot start ends the pipeline
  PLA
  SEC
sx_ok:
  RTS
sys_load:
  LDA #24
  JSR syscall
  BCC sl_ret
  CMP #EIMAGE
  BNE sl_fail
  JMP ldrun
sl_fail:
  SEC
sl_ret:
  RTS
sys_remove:
  LDA #10
  BNE filecall
sys_rename:
  LDA #11
  BNE filecall
sys_stat:
  LDA #12
  BNE filecall
sys_redir:
  LDA #27
  BNE syscall
sys_stage:
  LDA #28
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

; File calls run on the file device (ADR 0099): A = command. The zero-page
; arguments go to the port, the result comes back, and DFLAG and SIZE are set
; only by a successful open, stat, or readdir that returned a name.
filecall:
  TAX
  LDA PATHPTR
  STA FILEPTH
  LDA PATHPTR+1
  STA FILEPTH+1
  LDA FD
  STA FILEHND
  LDA OMODE
  STA FILEMOD
  LDA COUNT
  STA FILECNT
  LDA COUNT+1
  STA FILECNT+1
  LDA #0
  STA FILEBUF
  LDA #>IOBUF
  CPX #9
  BNE fcbuf
  LDA #>CWDBUF
fcbuf:
  STA FILEBUF+1
  CPX #2
  BNE fcrun
  LDA #0
  STA FILECNT
  LDA #1
  STA FILECNT+1
fcrun:
  STX FILECMD
  LDA FILEHND
  STA FD
  LDA FILECNT
  STA COUNT
  LDA FILECNT+1
  STA COUNT+1
  LDA FILEERR
  STA ERRNO
  BNE fcdone
  CPX #6
  BNE fcinfo
  LDA COUNT
  ORA COUNT+1
  BEQ fcdone
fcinfo:
  CPX #1
  BEQ fccopy
  CPX #6
  BEQ fccopy
  CPX #12
  BNE fcdone
fccopy:
  LDA FILEDIR
  STA DFLAG
  LDA FILESIZ
  STA SIZE
  LDA FILESIZ+1
  STA SIZE+1
  LDA FILESIZ+2
  STA SIZE+2
fcdone:
  LDA ERRNO
  CMP #1
  RTS

; Cold entry: text mode, shell color, clear screen.
shell:
  JSR qdrop       ; start with an empty command queue
  JSR KTEXT
  LDA #SHCOL
  STA PACK
  JSR KCLS

; Every command line starts here: all handles closed, line input, text
; mode, shell color, a fresh row, then the /path$ prompt.
prompt:
  LDX #$FF
  TXS
  JSR plhead      ; header of the stage list in bank 1
  LDA PLTAB
  BEQ pr_plain
  LDA #1
  STA OMODE
  JSR sys_stage   ; end this stage, closing its redirects
  JSR qexit       ; a failing stage drops the queued lines
  JSR plhead
  INC PLTAB+1
  LDA PLTAB+1
  CMP PLTAB+2
  BCS pr_pdone
  JSR plput       ; remember the new stage number
  LDA PLTAB+1
  STA PLCUR
  JSR plstart     ; LINE = its command, COUNT = its length
  BCC pr_next
  JSR perr
  JMP prompt
pr_pdone:
  JSR plkill
pr_plain:
  LDA #0
  STA OMODE
  JSR sys_stage   ; end the program
  BCS pr_serr
  JSR qexit       ; a nonzero exit status drops the queue
  JSR qpop        ; COUNT = the next queued line's length, DFLAG set
  JMP pr_next
pr_serr:
  JSR perr
  JMP prompt
pr_next:
  LDA COUNT
  BEQ pr_idle
  STA SHLEN
  JSR tidy        ; between stages: no prompt and no new row
  LDA DFLAG
  BEQ pr_go
  JSR echoq       ; a queued line: show it, then run it as if typed
  JMP pr_line
pr_go:
  JMP pr_cmd
pr_idle:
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
  BCC pr_line
  JMP prompt
pr_line:
  LDY SHLEN
  LDA #0
  STA LINE,Y
  JSR sys_line    ; split at < > |, open the first stage, LINE = its command
  BCC pr_ok
  JSR perr
  JMP prompt
pr_ok:
  LDA COUNT
  STA SHLEN
pr_cmd:
  JSR tokenize
  LDA WORDN
  BNE pr_have
  JMP prompt
pr_have:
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
  CMP #EBUILD
  BEQ d_build
  CMP #ENOENT
  BNE d_err
  LDA IOBUF     ; a path's error has text; a /bin miss has none
  BNE d_err
  LDA #1
  STA EXITST
  JSR name0
  LDA #<m_cnf
  LDX #>m_cnf
  JSR puts
  JMP prompt
d_err:
  LDA #1
  STA EXITST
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
  LDA #0
  STA EXITST
  JSR d_call
  JMP prompt
d_call:
  JMP (ENTRY)

; A source file: the host left its path in IOBUF. Queue "run <path> <args>"
; (built in CWDBUF) and let the queue build it, then run the image.
d_build:
  LDX #0
  LDY #0
db_run:
  LDA m_run,X
  BEQ db_path
  STA CWDBUF,Y
  INX
  INY
  BNE db_run
db_path:
  LDX #0
db_cp:
  LDA IOBUF,X
  BEQ db_sp
  STA CWDBUF,Y
  INX
  INY
  BNE db_cp
db_sp:
  LDA #0
  LDX WORDN
  CPX #2
  BCC db_end
  LDA #$20
  STA CWDBUF,Y
  INY
  LDX WORDS+1
db_args:
  LDA ARGBUF,X
  STA CWDBUF,Y
  BEQ db_q
  INX
  INY
  BNE db_args
db_end:
  STA CWDBUF,Y
db_q:
  LDA #<CWDBUF
  STA PATHPTR
  LDA #>CWDBUF
  STA PATHPTR+1
  JSR sys_queue
  BCC db_done
  LDA #1
  STA EXITST
db_done:
  JMP prompt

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

; Print the queued line the host left in LINE on its own row.
echoq:
  LDA CURCOL
  BEQ eq_go
  JSR crout
eq_go:
  LDA #<LINE
  LDX #>LINE
  JSR puts
  JMP crout

; Close every handle, leave full screen, and start a fresh text row in
; the shell color.
settle:
  LDA #$FF
  STA FD
  JSR sys_close
  JSR tidy
  LDA CURCOL
  BEQ st_ok
  JSR crout
st_ok:
  RTS

; Clear the key latch, leave full screen, text mode, shell color.
tidy:
  LDA #0
  STA KEYLAT
  JSR sys_screen
  JSR KTEXT
  LDA #SHCOL
  LDX CLRNOW
  CPX #CLRCOL
  BNE td_set
  LDX CLRCHK
  CPX #$0F
  BNE td_set
  LDA #CLRCOL     ; clear asked for white on black, for this prompt only
td_set:
  STA PACK
  LDX #0
  STX CLRNOW
  STX CLRCHK
  RTS

; Print the host's message in IOBUF and a new line.
perr:
  LDA #1
  STA EXITST
  LDA #<IOBUF
  LDX #>IOBUF
  JSR puts
  JMP crout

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
  LDA #1
  STA EXITST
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

; cat file...: print each file. With no file, copy standard input: input
; bytes until $04 when it is redirected, otherwise typed lines until
; Ctrl+D, echoed to the screen under hold.
b_cat:
  LDA WORDN
  CMP #2
  BCS ca_src
  JMP ca_std
ca_src:
  LDX #1
ca_loop:
  STX CATI
  CPX WORDN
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

ca_std:
  BIT STDSTAT
  BVS ca_pipe
ca_type:
  LDA #STDHOLD
  STA STDSTAT
  JSR getline
  LDA #0
  STA STDSTAT
  BCS ca_end
  LDY #0
ca_put:
  CPY SHLEN
  BEQ ca_cr
  LDA LINE,Y
  JSR out
  INY
  BNE ca_put
ca_cr:
  JSR crout
  JMP ca_type
ca_pipe:
  JSR RDKEY
  CMP #$04
  BEQ ca_end
  JSR out
  JMP ca_pipe
ca_end:
  JMP prompt

; rm file...: remove each file; report the ones that fail.
b_rm:
  LDA WORDN
  CMP #2
  BCS rm_go
  JSR name0
  LDA #<m_miss
  LDX #>m_miss
  JSR puts
  JMP prompt
rm_go:
  LDX #1
rm_loop:
  STX CATI
  JSR setpath
  JSR sys_remove
  BCC rm_next
  JSR fail
rm_next:
  LDX CATI
  INX
  CPX WORDN
  BCC rm_loop
  JMP prompt

; mv src dst: move src to dst, or into dst when it is a directory. The
; destination path goes to IOBUF for SYSRENAME.
b_mv:
  LDA WORDN
  CMP #3
  BEQ mv_go
  LDX #<m_miss
  LDY #>m_miss
  BCC mv_err
  LDX #<m_many
  LDY #>m_many
mv_err:
  STX TEMPA
  STY TEMPB
  JSR name0
  LDA TEMPA
  LDX TEMPB
  JSR puts
  JMP prompt
mv_go:
  LDX #2
  JSR wordptr
  LDY #$FF
mv_copy:
  INY
  LDA (PRLO),Y
  STA IOBUF,Y
  BNE mv_copy
  LDX #1
  JSR setpath
  JSR sys_rename
  BCC mv_ok
  JSR fail
mv_ok:
  JMP prompt

; more [file]: print the file, or standard input until $04, pausing with
; --More-- after 23 rows unless output is redirected. Space shows a page,
; Return one row, q quits.
b_more:
  LDA #0
  STA MROWS
  STA MCOL
  STA MREM
  STA MREM+1
  STA MSRC
  LDA WORDN
  CMP #2
  BCC mr_next
  LDX #1
  JSR setpath
  LDA #0
  STA OMODE
  JSR sys_open
  BCC mr_open
  JSR fail
  JMP prompt
mr_open:
  LDA FD
  STA INFD
  INC MSRC
mr_next:
  JSR mr_get
  BCS mr_done
  STA TEMPB
  JSR out
  BIT STDSTAT
  BMI mr_next
  LDA TEMPB
  CMP #$0D
  BEQ mr_row
  INC MCOL
  LDA MCOL
  CMP #80
  BCC mr_next
mr_row:
  LDA #0
  STA MCOL
  INC MROWS
  LDA MROWS
  CMP #23
  BCC mr_next
  JSR mr_wait
  BCC mr_next
mr_done:
  LDA MSRC
  BEQ mr_end
  LDA INFD
  STA FD
  JSR sys_close
mr_end:
  JMP prompt

; Next byte in A, LF as CR; carry set at the end.
mr_get:
  LDA MSRC
  BNE mg_file
  JSR RDKEY
  CMP #$04
  BEQ mg_end
  CLC
  RTS
mg_end:
  SEC
  RTS
mg_file:
  LDA MREM
  ORA MREM+1
  BNE mg_byte
  LDA INFD
  STA FD
  JSR sys_read
  BCS mg_end
  LDA COUNT
  STA MREM
  LDA COUNT+1
  STA MREM+1
  ORA MREM
  BEQ mg_end
  LDA #0
  STA MIDX
mg_byte:
  LDX MIDX
  LDA IOBUF,X
  INC MIDX
  LDX MREM
  BNE mg_dec
  DEC MREM+1
mg_dec:
  DEC MREM
  CMP #$0A
  BNE mg_ok
  LDA #$0D
mg_ok:
  CLC
  RTS

; --More-- on the bottom row; read a key from the keyboard under hold.
; Carry set when q quits.
mr_wait:
  LDA #<m_more
  LDX #>m_more
  JSR puts
mw_key:
  LDA #STDHOLD
  STA STDSTAT
  JSR RDKEY
  LDX #0
  STX STDSTAT
  CMP #$20
  BEQ mw_page
  CMP #$0D
  BEQ mw_line
  CMP #$71
  BNE mw_key
  JSR mw_erase
  SEC
  RTS
mw_page:
  LDX #0
  BEQ mw_set
mw_line:
  LDX #22
mw_set:
  STX MROWS
  JSR mw_erase
  CLC
  RTS
mw_erase:
  LDA #0
  STA CURCOL
  LDA #<m_blank
  LDX #>m_blank
  JSR puts
  LDA #0
  STA CURCOL
  RTS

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

; clear: put palette slots 0-15 back to the default text colors and the hires
; slots 16-255 back to the default gray ramp, blank the text page, and show the next prompt on row 0 in white on black. Output that is
; redirected to a file or a pipe is left alone: nothing is written and the
; screen and palette stay as they are.
b_clear:
  BIT STDSTAT
  BMI cl_done
  LDA #<pal_text
  STA PALPTR
  LDA #>pal_text
  STA PALPTR+1
  LDX #0
cl_text:
  STX TEMPA
  JSR KSETPAL
  LDA PALPTR
  CLC
  ADC #4
  STA PALPTR
  BCC cl_nc
  INC PALPTR+1
cl_nc:
  LDX TEMPA
  INX
  CPX #16
  BNE cl_text
  LDA #<IOBUF     ; slots 16-255: gray i,i,i opaque, as the host boots them
  STA PALPTR
  LDA #>IOBUF
  STA PALPTR+1
  LDA #255
  STA IOBUF+3
  LDA #16
  STA TEMPA
cl_ramp:
  STA IOBUF
  STA IOBUF+1
  STA IOBUF+2
  LDX TEMPA
  JSR KSETPAL
  INC TEMPA
  LDA TEMPA
  BNE cl_ramp
  JSR KCLS
  LDA #CLRCOL
  STA CLRNOW
  LDA #$0F
  STA CLRCHK
cl_done:
  JMP prompt

; Default RGBA of the 16 text palette slots (internal/text defaultPalette).
pal_text:
  .byte 0, 0, 0, 255
  .byte 152, 40, 40, 255
  .byte 40, 136, 48, 255
  .byte 152, 80, 40, 255
  .byte 40, 48, 136, 255
  .byte 136, 40, 136, 255
  .byte 40, 136, 136, 255
  .byte 170, 170, 170, 255
  .byte 85, 85, 85, 255
  .byte 255, 85, 85, 255
  .byte 85, 255, 85, 255
  .byte 255, 255, 85, 255
  .byte 85, 85, 255, 255
  .byte 255, 85, 255, 255
  .byte 85, 255, 255, 255
  .byte 255, 255, 255, 255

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
  CMP #$09
  BEQ gl_tab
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
; Tab: spaces up to the next multiple-of-4 column of the line (1 to 4),
; ignored when they would not fit.
gl_tab:
  LDA SHLEN
  AND #3
  EOR #3
  CLC
  ADC #1
  CLC
  ADC SHLEN
  BCS gl_rd
  CMP #255
  BCS gl_rd
gl_tl:
  LDY SHLEN
  LDA #$20
  STA LINE,Y
  INC SHLEN
  JSR out
  LDA SHLEN
  AND #3
  BNE gl_tl
  JMP gl_rd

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
  .text "rm"
  .byte 0
  .text "mv"
  .byte 0
  .text "more"
  .byte 0
  .text "clear"
  .byte 0
  .byte 0
btab:
  .byte <b_cd, >b_cd, <b_mkdir, >b_mkdir, <b_ls, >b_ls
  .byte <b_cat, >b_cat, <b_mon, >b_mon, <b_exit, >b_exit
  .byte <b_rm, >b_rm, <b_mv, >b_mv, <b_more, >b_more, <b_clear, >b_clear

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
m_run:
  .text "run "
  .byte 0
m_cnf:
  .text "command not found"
  .byte $0D, 0
m_miss:
  .text "missing operand"
  .byte $0D, 0
m_many:
  .text "too many operands"
  .byte $0D, 0
m_more:
  .text "--More--"
  .byte 0
m_blank:
  .text "        "
  .byte 0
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

; ---------------------------------------------------------------------------
; Pipelines and redirects, parsed here (ADR 0101). A line with a bare | < or >
; word is split in place into one command string per stage; the < and > paths
; go to the table page. Both are stashed in bank 1 at $FC00 (table) and $FD00
; (commands) because a program in an earlier stage can overwrite main RAM.
;
; Table page ($0300): +0 active, +1 current stage, +2 stage count, then 16
; three-byte entries from $0310 (command offset in the stashed line, < path
; offset, > path offset; 0 means none) and the NUL-terminated paths from $0340.
; ---------------------------------------------------------------------------

; Split LINE (NUL-terminated, SHLEN long). No operator: COUNT = SHLEN and the
; line is left alone. Otherwise start stage 0. Carry set: message in IOBUF.
sys_line:
  LDY #0
sl_next:
  LDA LINE,Y
  BEQ sl_none
  CMP #$20
  BNE sl_word
  INY
  BNE sl_next
sl_word:
  JSR opkind
  BNE sl_parse
sl_skip:
  INY
  LDA LINE,Y
  BEQ sl_none
  CMP #$20
  BNE sl_skip
  BEQ sl_next
sl_none:
  LDA SHLEN
  STA COUNT
  LDA #0
  STA COUNT+1
  CLC
  RTS

; A = the operator char when the word at LINE,Y is a bare | < or >, else 0.
opkind:
  LDA LINE,Y
  CMP #$7C
  BEQ ok_chk
  CMP #$3C
  BEQ ok_chk
  CMP #$3E
  BNE ok_no
ok_chk:
  LDX LINE+1,Y
  BEQ ok_yes
  CPX #$20
  BNE ok_no
ok_yes:
  LDA LINE,Y
  RTS
ok_no:
  LDA #0
  RTS

; X = offset of stage PLNUM's entry (PLNUM * 3).
entx:
  LDA PLNUM
  ASL A
  CLC
  ADC PLNUM
  TAX
  RTS

; Copy the NUL-terminated message at A/X to IOBUF and set carry. Y = its end.
plerr:
  STA PRLO
  STX PRHI
  LDY #0
pe_c:
  LDA (PRLO),Y
  STA IOBUF,Y
  BEQ pe_d
  INY
  BNE pe_c
pe_d:
  SEC
  RTS

; The same, followed by the operator PLOPR.
plerrop:
  JSR plerr
  LDA PLOPR
  STA IOBUF,Y
  LDA #0
  STA IOBUF+1,Y
  SEC
  RTS

sl_parse:
  LDA #0
  STA PLRDX
  STA PLWRX
  STA PLNUM
  STA PLWDC
  STA PLOPR
  LDX #$3F
sp_clr:
  STA PLTAB,X
  DEX
  BPL sp_clr
  LDA #$40
  STA PLPTH
sp_loop:
  LDY PLRDX
sp_ws:
  LDA LINE,Y
  BNE sp_nz
  JMP sp_end
sp_nz:
  CMP #$20
  BNE sp_w
  INY
  BNE sp_ws
sp_w:
  STY PLRDX
  JSR opkind
  BEQ sp_text
  CMP #$7C
  BEQ sp_pipe
  LDX PLOPR
  BEQ spj1
  JMP sp_mf
spj1:
  STA PLOPR
  INC PLRDX
  JMP sp_loop
sp_mf:
  LDA #<m_mfa
  LDX #>m_mfa
  JMP plerrop
sp_pipe:
  LDA PLOPR
  BEQ spj2
  JMP sp_mf
spj2:
  LDA PLWDC
  BNE sp_pok
sp_mcn:
  LDA #<m_mcn
  LDX #>m_mcn
  JMP plerr
sp_pok:
  LDY PLWRX
  LDA #0
  STA LINE,Y
  INY
  STY PLWRX
  INC PLNUM
  LDA PLNUM
  CMP #16
  BCC sp_pnew
  LDA #<m_two
  LDX #>m_two
  JMP plerr
sp_pnew:
  JSR entx
  LDA PLWRX
  STA PLENT,X
  LDA #0
  STA PLWDC
  INC PLRDX
  JMP sp_loop
sp_text:
  LDA PLOPR
  BNE sp_path
  LDY PLWRX
  LDA PLWDC
  BEQ sp_c1
  LDA #$20
  STA LINE,Y
  INY
sp_c1:
  LDX PLRDX
sp_cc:
  LDA LINE,X
  BEQ sp_cd
  CMP #$20
  BEQ sp_cd
  STA LINE,Y
  INX
  INY
  BNE sp_cc
sp_cd:
  STX PLRDX
  STY PLWRX
  INC PLWDC
  JMP sp_loop
sp_path:
  JSR entx
  LDA PLOPR
  CMP #$3C
  BEQ sp_pin
  LDA PLENT+2,X
  JMP sp_pchk
sp_pin:
  LDA PLENT+1,X
sp_pchk:
  BEQ sp_pset
  LDA #<m_tmr
  LDX #>m_tmr
  JMP plerr
sp_pset:
  LDA PLPTH
  CMP #$FE
  BCC sp_pfit
  LDA #<m_lng
  LDX #>m_lng
  JMP plerr
sp_pfit:
  LDY PLOPR
  CPY #$3C
  BEQ sp_sin
  STA PLENT+2,X
  BNE sp_pcp
sp_sin:
  STA PLENT+1,X
sp_pcp:
  LDY PLPTH
  LDX PLRDX
sp_pc:
  LDA LINE,X
  BEQ sp_pd
  CMP #$20
  BEQ sp_pd
  CPY #$FE
  BCS sp_pl
  STA PLTAB,Y
  INX
  INY
  BNE sp_pc
sp_pl:
  LDA #<m_lng
  LDX #>m_lng
  JMP plerr
sp_pd:
  LDA #0
  STA PLTAB,Y
  INY
  STY PLPTH
  STX PLRDX
  STA PLOPR
  JMP sp_loop
sp_end:
  LDA PLOPR
  BEQ spj3
  JMP sp_mf
spj3:
  LDA PLWDC
  BNE sp_fin
  LDA PLNUM
  BEQ spj4
  JMP sp_mcn
spj4:
  LDA #<m_mc
  LDX #>m_mc
  JMP plerr
sp_fin:
  LDY PLWRX
  LDA #0
  STA LINE,Y
  LDA PLNUM
  CLC
  ADC #1
  STA PLTAB+2
  LDX #0
  LDY #0
sp_chk:
  LDA PLENT+1,X
  BEQ sp_c2
  CPY #0
  BNE sp_bad
sp_c2:
  LDA PLENT+2,X
  BEQ sp_c3
  CPY PLNUM
  BNE sp_bad
sp_c3:
  INX
  INX
  INX
  INY
  CPY PLNUM
  BCC sp_chk
  BEQ sp_chk
  LDA #1
  STA PLTAB
  LDA #0
  STA PLTAB+1
  JSR plsave
  LDA #0
  STA PLCUR
  JMP plstart
sp_bad:
  LDA #<m_mis
  LDX #>m_mis
  JMP plerr

; Run the memory manager: A = command, MMMAIN set, X/Y = bank 1 offset lo/hi,
; PLLEN = length (256 is $0100).
mmrun:
  STA PLMMC
  STX MMOFF
  STY MMOFF+1
  LDA #1
  STA MMBANK
  LDA PLLEN
  STA MMLEN
  LDA PLLEN+1
  STA MMLEN+1
  LDA PLMMC
  STA MMCMD
  RTS

; Point the manager at main page A and set the length to X bytes (0 is 256).
mmset:
  STA MMMAIN+1
  LDA #0
  STA MMMAIN
  STX PLLEN
  LDA #0
  CPX #0
  BNE ms_ok
  LDA #1
ms_ok:
  STA PLLEN+1
  RTS

; Stash the table page and LINE.
plsave:
  LDA #>PLTAB
  LDX #0
  JSR mmset
  LDA #MMSTASH
  LDX #0
  LDY #$FC
  JSR mmrun
  LDA #>LINE
  LDX #0
  JSR mmset
  LDA #MMSTASH
  LDX #0
  LDY #$FD
  JMP mmrun

; Fetch the whole table page, or only its three header bytes.
plfetch:
  LDX #0
  BEQ pf_go
plhead:
  LDX #3
pf_go:
  LDA #>PLTAB
  JSR mmset
  LDA #MMFETCH
  LDX #0
  LDY #$FC
  JMP mmrun

; Stash the three header bytes.
plput:
  LDX #3
  LDA #>PLTAB
  JSR mmset
  LDA #MMSTASH
  LDX #0
  LDY #$FC
  JMP mmrun

; Mark the pipeline finished: stash one zero byte at bank 1 $FC00.
plkill:
  LDA #<zerob
  STA MMMAIN
  LDA #>zerob
  STA MMMAIN+1
  LDA #1
  STA PLLEN
  LDA #0
  STA PLLEN+1
  LDA #MMSTASH
  LDX #0
  LDY #$FC
  JMP mmrun

; Start stage PLCUR: fetch the table and its command into LINE, open the
; stage's redirects and pipe ends, and leave COUNT = the command's length.
; Carry set: message in IOBUF, and the pipeline is over.
plstart:
  JSR plfetch
  LDA PLCUR
  ASL A
  CLC
  ADC PLCUR
  TAX
  LDA #>LINE
  LDY #255
  STY PLLEN
  LDY #0
  STY PLLEN+1
  STY MMMAIN
  STA MMMAIN+1
  LDA PLENT,X
  TAX
  LDY #$FD
  LDA #MMFETCH
  JSR mmrun       ; X = command offset
  LDY #0
ps_len:
  LDA LINE,Y
  BEQ ps_got
  INY
  BNE ps_len
ps_got:
  STY PLSIZ
  LDA #0
  STA OMODE
  LDA PLCUR
  BEQ ps_nopi
  LDA #1
  STA OMODE
ps_nopi:
  LDA PLCUR
  ASL A
  CLC
  ADC PLCUR
  TAX
  LDA PLENT+1,X
  BEQ ps_noin
  STA PATHPTR
  LDA #>PLTAB
  STA PATHPTR+1
  LDA OMODE
  ORA #4
  STA OMODE
ps_noin:
  LDA PLENT+2,X
  BEQ ps_noout
  STA COUNT
  LDA #>PLTAB
  STA COUNT+1
  LDA OMODE
  ORA #8
  STA OMODE
ps_noout:
  LDA PLCUR
  CLC
  ADC #1
  CMP PLTAB+2
  BCS ps_last
  LDA OMODE
  ORA #2
  STA OMODE
ps_last:
  LDA OMODE
  BEQ ps_ok
  JSR sys_redir
  BCC ps_ok
  JSR plkill
  SEC
  RTS
ps_ok:
  LDA PLSIZ
  STA COUNT
  LDA #0
  STA COUNT+1
  STA DFLAG
  CLC
  RTS

; Queue the line at PATHPTR for the shell (ADR 0106). The queue is 16 slots
; of 80 bytes in bank 1; it fails with EFBIG when full or the line is over 79
; bytes, and then changes nothing. Uses only $50-$55 and the memory manager.
sys_queue:
  LDY #0
sq_len:
  LDA (PATHPTR),Y
  BEQ sq_got
  INY
  CPY #QSIZE
  BCC sq_len
  BCS sq_big
sq_got:
  CPY #0
  BEQ sq_ok       ; an empty line queues nothing
  INY
  STY QLEN        ; the line and its NUL
  JSR qget
  LDA QCNT
  CMP #QMAX
  BCS sq_big
  CLC
  ADC QHEAD
  AND #QMASK
  JSR qoff
  LDA PATHPTR
  STA MMMAIN
  LDA PATHPTR+1
  STA MMMAIN+1
  LDA QLEN
  STA PLLEN
  LDA #0
  STA PLLEN+1
  LDA #MMSTASH
  LDX QOFFL
  LDY QOFFH
  JSR mmrun
  INC QCNT
  JSR qput
sq_ok:
  LDA #0
  STA ERRNO
  CLC
  RTS
sq_big:
  LDA #EFBIG
  STA ERRNO
  SEC
  RTS
; The command queue (ADR 0106). QHEAD/QCNT are fetched from and stashed to
; bank 1 $F500 around every change.
qget:
  LDA #MMFETCH
  BNE qmeta
qput:
  LDA #MMSTASH
qmeta:
  LDX #QHEAD
  STX MMMAIN
  LDX #0
  STX MMMAIN+1
  STX PLLEN+1
  LDX #2
  STX PLLEN
  LDY #QMETAH
  JMP mmrun       ; X = 0 is the offset's low byte

; Empty the queue.
qdrop:
  LDA #0
  STA QHEAD
  STA QCNT
  JMP qput

; A nonzero exit status ends the queue and is cleared.
qexit:
  LDA EXITST
  BEQ qx_ret
  LDA #0
  STA EXITST
  JMP qdrop
qx_ret:
  RTS

; QOFFL/QOFFH = bank 1 address of slot A (0-15): $F000 + A*80.
qoff:
  ASL A
  ASL A
  ASL A
  ASL A
  TAX
  STA QOFFL
  LDA #0
  STA QOFFH
  ASL QOFFL
  ROL QOFFH
  ASL QOFFL
  ROL QOFFH
  TXA
  CLC
  ADC QOFFL
  STA QOFFL
  LDA QOFFH
  ADC #QSLOTH
  STA QOFFH
  RTS

; Hand the oldest queued line to the shell as if typed: LINE and COUNT hold
; it and DFLAG is $80, so the shell echoes it and checks it for < > and |.
; With nothing queued COUNT is 0. Carry is clear on return.
qpop:
  LDA #0
  STA COUNT
  STA COUNT+1
  STA DFLAG
  JSR qget
  LDA QCNT
  BEQ qp_end
  LDA QHEAD
  JSR qoff
  LDA #<LINE
  STA MMMAIN
  LDA #>LINE
  STA MMMAIN+1
  LDA #QSIZE
  STA PLLEN
  LDA #0
  STA PLLEN+1
  LDA #MMFETCH
  LDX QOFFL
  LDY QOFFH
  JSR mmrun
  LDY #0
qp_len:
  LDA LINE,Y
  BEQ qp_got
  INY
  CPY #QSIZE
  BCC qp_len
qp_got:
  STY COUNT
  LDA #$80
  STA DFLAG
  LDA QHEAD
  CLC
  ADC #1
  AND #QMASK
  STA QHEAD
  DEC QCNT
  JSR qput
qp_end:
  CLC
  RTS

zerob:
  .byte 0
m_mfa:
  .text "missing file after "
  .byte 0
m_mcn:
  .text "missing command near |"
  .byte 0
m_mc:
  .text "missing command"
  .byte 0
m_tmr:
  .text "too many redirects"
  .byte 0
m_mis:
  .text "misplaced redirect"
  .byte 0
m_two:
  .text "too many commands"
  .byte 0
m_lng:
  .text "redirect paths too long"
  .byte 0

; Image loader (ADR 0108). The host leaves the path of an image in IOBUF with
; EIMAGE: a file in the root, or /dev/image for one it built. A plain image is
; a load address and bytes. An extended image is $FFFF, the load address, the
; length, the entry, the bytes, a segment count, and per segment its number,
; length and bytes. Pass 0 reads the whole file and checks it; pass 1 reads
; it again and writes, so a refused image changes nothing. Segments go to
; their overlay slot through the memory manager. Zero page $50-$5A and
; $A4/$A5/$A7 are scratch; the block buffer is $0700.
LDBI     = $50 ; next byte in the block
LDBC     = $51 ; bytes in the block
LDPS     = $52 ; pass
LDDL     = $53 ; write pointer ($53/$54)
LDDH     = $54
LDRL     = $55 ; bytes left ($55/$56)
LDRH     = $56
LDNN     = $57 ; chunk size, then message length
LDT0     = $58
LDT1     = $59
LDSC     = $5A ; segments left
LDSO     = $A4 ; segment offset ($A4/$A5)
LDSB     = $A7 ; segment bank, 0 while the main bytes are read
LDBF     = $0700

* = $EA00
; Load the image the host named: PATHPTR to IOBUF, then ldimg. On failure the
; machine forgets the program the host started, and the text is in IOBUF.
ldrun:
  LDA PATHPTR
  PHA
  LDA PATHPTR+1
  PHA
  LDA #<IOBUF
  STA PATHPTR
  LDA #>IOBUF
  STA PATHPTR+1
  JSR ldimg
  BCC lr_ok
  LDA #16
  JSR syscall     ; close every handle, end the program
  LDA #ENOEXEC
  SEC
lr_ok:
  TAX             ; give the caller its path pointer back; carry is kept
  PLA
  TAY
  PLA
  STA PATHPTR
  STY PATHPTR+1
  TXA
  RTS

; Load the image at PATHPTR -> ENTRY. Carry set: the text is in IOBUF.
ldimg:
  LDA #0
  STA LDPS
ld_pass:
  JSR ld_open
  BCS ld_ret
  JSR ld_body
  PHP
  JSR ld_close
  PLP
  BCS ld_bad
  INC LDPS
  LDA LDPS
  CMP #2
  BCC ld_pass
  CLC
  RTS
ld_bad:
  LDA #ENOEXEC
  SEC
ld_ret:
  RTS

ld_open:
  LDA PATHPTR
  STA FILEPTH
  LDA PATHPTR+1
  STA FILEPTH+1
  LDA #0
  STA FILEMOD
  LDA #FOPEN
  STA FILECMD
  LDA FILEERR
  BNE ld_oerr
  LDA FILEHND
  STA FD
  LDA #0
  STA LDBI
  STA LDBC
  CLC
  RTS
ld_oerr:
  PHA
  LDA #<m_lop
  LDX #>m_lop
  JSR ld_err
  PLA
  SEC
  RTS

ld_close:
  LDA FD
  STA FILEHND
  LDA #FCLOSE
  STA FILECMD
  RTS

; Refill the block: carry set at the end of the file.
ld_fill:
  LDA #<LDBF
  STA FILEBUF
  LDA #>LDBF
  STA FILEBUF+1
  LDA #255
  STA FILECNT
  LDA #0
  STA FILECNT+1
  LDA FD
  STA FILEHND
  LDA #FREAD
  STA FILECMD
  LDA FILEERR
  BNE ld_eof
  LDA FILECNT
  BEQ ld_eof
  STA LDBC
  LDA #0
  STA LDBI
  CLC
  RTS
ld_eof:
  SEC
  RTS

; The next byte in A; carry set at the end of the file.
ld_byte:
  LDX LDBI
  CPX LDBC
  BCC ld_have
  JSR ld_fill
  BCS ld_bret
  LDX LDBI
ld_have:
  LDA LDBF,X
  INC LDBI
  CLC
ld_bret:
  RTS

; The next two bytes in LDT0/LDT1.
ld_word:
  JSR ld_byte
  BCS ld_wret
  STA LDT0
  JSR ld_byte
  BCS ld_wret
  STA LDT1
  CLC
ld_wret:
  RTS

; Read, check and (in pass 1) place the image. Carry set: text in IOBUF.
ld_body:
  LDA #0
  STA LDSB
  LDA FILESIZ+2
  ORA FILESIZ+1
  BNE ld_szok
  LDA FILESIZ
  CMP #3
  BCS ld_szok
  LDA #<m_lnx
  LDX #>m_lnx
  JMP ld_err
ld_szok:
  JSR ld_word
  BCS ld_tj
  LDA LDT0
  AND LDT1
  CMP #$FF
  BEQ ld_ext
  LDA LDT0
  STA LDDL
  STA ENTRY
  LDA LDT1
  STA LDDH
  STA ENTRY+1
  LDA FILESIZ+2
  BNE ld_huge
  LDA FILESIZ
  SEC
  SBC #2
  STA LDRL
  LDA FILESIZ+1
  SBC #0
  STA LDRH
  JMP ld_main
ld_huge:
  LDA #$FF
  STA LDRL
  STA LDRH
  JMP ld_main
ld_tj:
  JMP ld_trunc
ld_ext:
  JSR ld_word
  BCS ld_tj
  LDA LDT0
  STA LDDL
  LDA LDT1
  STA LDDH
  JSR ld_word
  BCS ld_tj
  LDA LDT0
  STA LDRL
  LDA LDT1
  STA LDRH
  JSR ld_word
  BCS ld_tj
  LDA LDT0
  STA ENTRY
  LDA LDT1
  STA ENTRY+1
  JSR ld_main
  BCS ld_sret
  JSR ld_byte
  BCS ld_tj
  STA LDSC
  JMP ld_sloop
ld_tk:
  JMP ld_trunc
ld_sloop:
  LDA LDSC
  BEQ ld_sdone
  JSR ld_byte
  BCS ld_tk
  STA LDSB
  JSR ld_word
  BCS ld_tk
  LDA LDSB
  CMP #4
  BCC ld_slot
  LDA #<m_lsl
  LDX #>m_lsl
  JMP ld_ovl
ld_slot:
  LDA LDT0
  STA LDRL
  LDA LDT1
  STA LDRH
  CMP #$50
  BCC ld_fits
  BNE ld_toobig
  LDA LDRL
  BEQ ld_fits
ld_toobig:
  LDA #<m_lbg
  LDX #>m_lbg
  JMP ld_ovl
ld_fits:
  LDX LDSB
  LDA #0
  STA LDSO
  LDA ld_soff,X
  STA LDSO+1
  LDA ld_sbnk,X
  STA LDSB
  JSR ld_eat
  BCS ld_tk
  DEC LDSC
  JMP ld_sloop
ld_sdone:
  CLC
ld_sret:
  RTS

ld_trunc:
  LDA #<m_ltr
  LDX #>m_ltr
  JMP ld_err

; The main bytes: check the range, then eat them.
ld_main:
  LDA LDRL
  ORA LDRH
  BEQ ld_mdone
  CLC
  LDA LDDL
  ADC LDRL
  TAX
  LDA LDDH
  ADC LDRH
  BCS ld_fw
  CMP #$D0
  BCC ld_mos
  BNE ld_fw
  CPX #0
  BNE ld_fw
ld_mos:
  LDA LDDH
  CMP #$0A
  BCS ld_mw
  LDA LDDL
  STA LDT0
  LDA LDDH
  STA LDT1
  LDA #<m_los
  LDX #>m_los
  JMP ld_errh
ld_fw:
  LDA #0
  STA LDT0
  LDA #$D0
  STA LDT1
  LDA LDDH
  CMP #$D0
  BCC ld_fwm
  LDA LDDL
  STA LDT0
  LDA LDDH
  STA LDT1
ld_fwm:
  LDA #<m_lfw
  LDX #>m_lfw
  JMP ld_errh
ld_mw:
  JSR ld_eat
  BCS ld_trunc
ld_mdone:
  CLC
  RTS

; Eat LDRL/LDRH bytes: skip them in pass 0, store them at LDDL (main) or
; stash them in the bank LDSB at LDSO (a segment) in pass 1.
ld_eat:
  LDA LDRL
  ORA LDRH
  BNE ld_ehas
  CLC
  RTS
ld_ehas:
  LDX LDBI
  CPX LDBC
  BCC ld_eavl
  JSR ld_fill
  BCC ld_eavl
  RTS
ld_eavl:
  LDA LDBC
  SEC
  SBC LDBI
  STA LDNN
  LDA LDRH
  BNE ld_euse
  LDA LDRL
  CMP LDNN
  BCS ld_euse
  STA LDNN
ld_euse:
  LDA LDPS
  BEQ ld_eadv
  LDA LDSB
  BNE ld_estash
  LDX LDBI
  LDY #0
ld_ecp:
  LDA LDBF,X
  STA (LDDL),Y
  INX
  INY
  CPY LDNN
  BCC ld_ecp
  CLC
  LDA LDDL
  ADC LDNN
  STA LDDL
  BCC ld_eadv
  INC LDDH
  JMP ld_eadv
ld_estash:
  LDA LDBI
  STA MMMAIN
  LDA #>LDBF
  STA MMMAIN+1
  LDA LDSO
  STA MMOFF
  LDA LDSO+1
  STA MMOFF+1
  LDA LDSB
  STA MMBANK
  LDA LDNN
  STA MMLEN
  LDA #0
  STA MMLEN+1
  LDA #MMSTASH
  STA MMCMD
  CLC
  LDA LDSO
  ADC LDNN
  STA LDSO
  BCC ld_eadv
  INC LDSO+1
ld_eadv:
  CLC
  LDA LDBI
  ADC LDNN
  STA LDBI
  SEC
  LDA LDRL
  SBC LDNN
  STA LDRL
  BCS ld_eat2
  DEC LDRH
ld_eat2:
  JMP ld_eat
ld_eret:
  RTS

; Error text: A/X = the message. ld_errh adds LDT1/LDT0 as four hex digits,
; ld_ovl adds the segment number LDSB and the tail at ld_ovt.
ld_err:
  LDY #0
  STY LDNN
  JSR ld_msg
  JMP ld_fin
ld_errh:
  LDY #0
  STY LDNN
  JSR ld_msg
  JSR ld_hex
  JMP ld_fin
ld_ovl:
  PHA
  TXA
  PHA
  LDY #0
  STY LDNN
  LDA #<m_lov
  LDX #>m_lov
  JSR ld_msg
  JSR ld_dec
  PLA
  TAX
  PLA
  JSR ld_msg
  JMP ld_fin
ld_fin:
  LDX LDNN
  LDA #0
  STA IOBUF,X
  SEC
  RTS

; Append the text at A/X to IOBUF at LDNN.
ld_msg:
  STA PRLO
  STX PRHI
  LDY #0
  LDX LDNN
ld_mc:
  LDA (PRLO),Y
  BEQ ld_mend
  STA IOBUF,X
  INX
  INY
  BNE ld_mc
ld_mend:
  STX LDNN
  RTS

ld_hex:
  LDA LDT1
  JSR ld_hb
  LDA LDT0
ld_hb:
  PHA
  LSR A
  LSR A
  LSR A
  LSR A
  JSR ld_hn
  PLA
  AND #$0F
ld_hn:
  CMP #$0A
  BCC ld_hd
  ADC #$06
ld_hd:
  ADC #$30
ld_put:
  LDX LDNN
  STA IOBUF,X
  INC LDNN
  RTS

; Append LDSB in decimal.
ld_dec:
  LDA #0
  STA LDT0
  LDA LDSB
  LDX #100
  JSR ld_dd
  LDX #10
  JSR ld_dd
  CLC
  ADC #$30
  JMP ld_put
ld_dd:
  STX LDT1
  LDX #$2F
ld_dd1:
  INX
  SEC
  SBC LDT1
  BCS ld_dd1
  ADC LDT1
  PHA
  TXA
  CMP #$30
  BNE ld_ddp
  LDX LDT0
  BEQ ld_ddn
ld_ddp:
  STA LDT0
  JSR ld_put
ld_ddn:
  PLA
  RTS

; Overlay slots (ADR 0091): three 20 KB in bank 3, then bank 2 at $8000.
ld_soff:
  .byte $00, $50, $A0, $80
ld_sbnk:
  .byte 3, 3, 3, 2

m_lnx:
  .text "not an executable"
  .byte 0
m_lfw:
  .text "writes firmware at $"
  .byte 0
m_los:
  .text "writes OS memory at $"
  .byte 0
m_lov:
  .text "overlay "
  .byte 0
m_lsl:
  .text " has no slot in the store"
  .byte 0
m_lbg:
  .text " is larger than its slot"
  .byte 0
m_ltr:
  .text "truncated image"
  .byte 0
m_lop:
  .text "cannot open image"
  .byte 0
