; sh: the OS shell, run from the ROM boot stub as /bin/sh (ADR 0065, ADR 0110).
; Loads at $BB00 and stays resident while programs run: a program returns to
; it with RTS. A /path$ prompt, built-ins cd, mkdir, ls [-al], cat, rm, mv,
; more, clear, mon, and exit, and /bin programs for every other name. The
; host checks each line for < > and | and hands the shell one stage at a time.
; A command word with / runs the .asm or binary file at that path.
;
; The part from $C800 on is the C stack of a program, so it does not stay: it
; waits in the text bank at $1700 and comes back before every line (ADR 0144).
; What runs once a program is loaded, and what a program calls, has to be in
; the first part.
;
; The entry table at $BB00 is what the ROM calls: shell (cold), abort, prompt
; and the queue syscall. The file syscalls are ROM at $D900 (include/os.asm).
; Zero page: $A0-$AF syscall arguments, $B0-$BF and $40-$4C shell scratch.
; RAM: IOBUF $0400, CWDBUF $0500, ARGBUF $0600 (copy of the command line).

.include "../../include/os.asm"

YIELD    = $F7F0
HEXHI    = $F7C0 ; the monitor's shared hex output (ADR 0109)
HEXLO    = $F7C3
COUT     = $FDED
KPRINT   = $E400 ; print the string at TXTPTR (ADR 0116)
KPRINTN  = $E403 ; print LINLEN bytes at TXTPTR
TXTPTR   = $0E
LINLEN   = $14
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


SHLEN    = $B0 ; typed line length
WORDN    = $B1 ; words on the line
LSCNT    = $B2 ; ls: paths on the line
LSLIN    = $B3 ; ls: nonzero when the files do not fit columns
LSALL    = $B4 ; ls: nonzero with -a
GPAT     = $B2 ; wildcards ($B2-$B9): offset of the word's last path part,
GSTART   = $B3 ;   of the word,
GEND     = $B4 ;   and of its end
GOUT     = $B5 ; length of the new line
GFLAG    = $B6 ; 1 when only the last path part has a wildcard
GREDIR   = $B7 ; the word before was < or >
GSTAR    = $B8 ; matcher: pattern offset after the last *, 0 before one
GNAME    = $B9 ;   and where in the name it began to match
LONGF    = $BA ; ls: $40 -l, $80 output is not the screen; 0 means columns
INFD     = $BB
PRLO     = $BD ; print / compare pointer
PRHI     = $BE
CATI     = $BF ; word being worked on
MROWS    = $40 ; more: rows shown since the last pause
MCOL     = $41 ; more: column, for wrapped rows
MREM     = $42 ; more: bytes left in IOBUF ($42/$43)
MIDX     = $44 ; more: next byte in IOBUF
MSRC     = $45 ; more: 0 standard input, else a file
NUMB     = $42 ; 24-bit number ($42-$44) for SYSNUM8, which uses $42-$49
TEMPA    = $47
TEMPB    = $48
TEMPC    = $49
SAVEY    = $4C
CLRNOW   = $4D ; $F0 with CLRCHK $0F: the next prompt is white on black
CLRCHK   = $4E

RDKEY    = $FD0C
STDSTAT  = $08A0 ; standard-I/O port (ADR 0068)
STDHOLD  = $01
LINE     = $0200
WORDS    = $0300 ; offsets of up to 127 words, over the stage table once a stage is open
NEWLINE  = $0700 ; the line with its wildcards expanded; the image loader's buffer and argv later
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
COLN     = $50 ; ls: names in the slots, and the longest; SYSCOLS uses $50-$55
COLW     = $51
COLMAX   = 38 ; longest name that leaves room for two columns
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
PART2    = $C800 ; the second part of the shell, 2,048 bytes (ADR 0144)
PART2LEN = $0800
PART2AT  = $1700 ; where it waits in the text bank
PLTAB    = $0300 ; stage table page, rebuilt from bank 1 $FC00 for every stage
PLENT    = $0310 ; 16 entries of cmd, in, out offsets; paths follow from $0340


* = $BB00
  JMP shell
  JMP abort
  JMP prompt
  JMP sys_queue

; The ROM syscalls under the shell's own names.
sys_open = SYSOPEN
sys_read = SYSREAD
sys_write = SYSWRITE
sys_rdir = SYSRDIR
sys_chdir = SYSCHDIR
sys_mkdir = SYSMKDIR
sys_getcwd = SYSGETCWD
sys_screen = SYSSCREEN
sys_load = SYSLOAD
sys_remove = SYSREMOVE
sys_rename = SYSRENAME
sys_stat = SYSSTAT

; Close-all also ends the pipeline.
sys_close:
  LDA FD
  CMP #$FF
  BNE sc_one
  JSR plkill
sc_one:
  JMP SYSCLOSE

; A command that cannot start ends the pipeline.
sys_exec:
  JSR SYSEXEC
  BCC se_ok
  PHA
  JSR plkill
  PLA
  SEC
se_ok:
  RTS

sys_redir:
  LDA #27
  BNE syscall
sys_stage:
  LDA #28
syscall:
  STA OSREQ
  JSR YIELD
  LDA ERRNO
  CMP #1
  RTS

; Cold entry: text mode, shell color, clear screen.
shell:
  LDA #MMSTASH    ; keep the second part before anything overwrites it
  JSR part2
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
  JSR glob        ; wildcards first, so a list that does not fit runs nothing
  BCS pr_bad
  JSR sys_line    ; split at < > |, open the first stage, LINE = its command
  BCC pr_ok
pr_bad:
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
  STA ENTRY
  LDA btab+1,X
  STA ENTRY+1
  BNE d_jsr       ; a built-in returns with RTS, as a program does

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
  LDA #EMCNF
  JSR plerr
d_err:
  LDA #1
  STA EXITST
  JSR name0
  JSR putio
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
d_jsr:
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
  LDA #EMARGS     ; too long for the queue
  JSR plerr
  JSR perr
db_done:
  JMP prompt

; The host stops a program here (Ctrl+C, an unknown opcode): it leaves the
; reason in IOBUF. Print it on a fresh text row, then prompt.
abort:
  LDX #$FF
  TXS
  JSR settle
  JSR putio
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

; Fetch the second part of the shell, clear the key latch, leave full screen,
; text mode, shell color. Runs before every line, queued line and stage.
tidy:
  LDA #MMFETCH
  JSR part2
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

; Stash the second part to the text bank, or fetch it (A = MMSTASH, MMFETCH).
part2:
  LDX #<PART2
  STX MMMAIN
  LDX #>PART2
  STX MMMAIN+1
  LDX #0
  STX PLLEN
  LDX #>PART2LEN
  STX PLLEN+1
  LDX #<PART2AT
  LDY #>PART2AT
  JMP mmrun

; Print the host's message in IOBUF and a new line.
perr:
  LDA #1
  STA EXITST
  JSR putio
  JMP crout

; Print word 0 and ": ".
name0:
  LDX #0
  JSR wordptr
  JSR putpr
sep:
  LDA #<m_sep
  LDX #>m_sep
  JMP puts

putpath:
  LDA PATHPTR
  LDX PATHPTR+1
  JMP puts

putio:
  LDA #<IOBUF
  LDX #>IOBUF
  JMP puts

; Print "<word 0>: <PATHPTR>: <message for A>", then a new line.
fail:
  PHA
  LDA #1
  STA EXITST
  JSR name0
  JSR putpath
  JSR sep
  PLA
fl_msg:
  JSR errmsg
  JMP crout

; Print the message for error code A.
errmsg:
  JSR SYSERRT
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
  BCC cd_rts
  JMP fail
cd_rts:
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
  RTS
ca_open:
  JSR setpath
  JSR openr
  BCC ca_inok
  JSR fail
  JMP ca_more
ca_inok:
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
  JSR ls_close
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
  RTS

; Print COUNT bytes of IOBUF, LF as a new line.
pbuf:
  LDA #<IOBUF
  STA TXTPTR
  LDA #>IOBUF
  STA TXTPTR+1
  LDA COUNT
  STA LINLEN
  LDA COUNT+1
  STA LINLEN+1
  JMP KPRINTN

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
  JSR putpath
  JSR sep
  JMP putio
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
  JSR HEXHI
  JSR out
  PLA
  JSR HEXLO
  JMP out

; clear: put the palette and the screen back to the boot defaults (SYSCLEAR in
; ROM, ADR 0110), then show the next prompt. Output that is redirected to a
; file or a pipe is left alone: nothing is written and the screen and palette
; stay as they are.
b_clear:
  BIT STDSTAT
  BMI cl_done
  JSR SYSCLEAR
cl_done:
  RTS

; exit ends the session (request 23). The monitor's X and Q (request 4)
; come back to the prompt instead while a root is mounted.
b_exit:
  LDA #23
  STA OSREQ
  JMP YIELD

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

; NUL-terminate LINE, copy it to ARGBUF, then split it in place into
; NUL-terminated words. 254 characters hold at most 127.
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
; Keeps X.
putpr:
  STX TEMPC
  LDA PRLO
  STA TXTPTR
  LDA PRHI
  STA TXTPTR+1
  JSR KPRINT
  LDX TEMPC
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
m_more:
  .text "--More--"
  .byte 0
m_blank:
  .text "        "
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
  JSR op1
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

; Z set when A is | < or >.
op1:
  CMP #$7C
  BEQ op_rts
  CMP #$3C
  BEQ op_rts
  CMP #$3E
op_rts:
  RTS

; X = offset of stage PLNUM's entry (PLNUM * 3).
entx:
  LDA PLNUM
  ASL A
  CLC
  ADC PLNUM
  TAX
  RTS

; Copy the message for code A to IOBUF and set carry. Y = its end.
plerr:
  JSR SYSERRT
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
  LDA #EMFA
  JMP plerrop
sp_pipe:
  LDA PLOPR
  BEQ spj2
  JMP sp_mf
spj2:
  LDA PLWDC
  BNE sp_pok
sp_mcn:
  LDA #EMCN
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
  LDA #EMTWO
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
  LDA #EMTMR
  JMP plerr
sp_pset:
  LDA PLPTH
  CMP #$FE
  BCC sp_pfit
  LDA #EMLNG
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
  LDA #EMLNG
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
  LDA #EMC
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
  LDA #EMMIS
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

; ---------------------------------------------------------------------------
; The second part (ADR 0144): built-ins and wildcards. A program may overwrite
; it. It must end below $D000.
; ---------------------------------------------------------------------------
* = $C800

; mkdir dir
b_mkdir:
  LDA WORDN
  CMP #2
  BCS mk_arg
no_arg:
  LDA #EMMISS
opmsg:
  PHA
  JSR name0
  PLA
  JMP fl_msg
mk_arg:
  LDX #1
  JSR setpath
  JSR sys_mkdir
  BCS failj
  RTS
failj:
  JMP fail

; ls [-al] [path...]. -a also lists names that start with a dot. One path, or none, is listed as it is. With more, the
; files come first, then each directory under its name.
b_ls:
  LDA STDSTAT
  AND #$80
  STA LONGF
  LDA #0
  STA LSCNT
  STA LSLIN
  STA LSALL
  LDX #1
ls_args:
  CPX WORDN
  BCS ls_go
  JSR ls_opt
  BNE ls_arg
ls_flag:
  INY
  LDA LINE,Y
  BEQ ls_next
  CMP #$61
  BNE ls_flagl
  STA LSALL
ls_flagl:
  CMP #$6C
  BNE ls_flag
  LDA #$40
  ORA LONGF
  STA LONGF
  BNE ls_flag
ls_arg:
  INC LSCNT
  JSR setpath
ls_next:
  INX
  BNE ls_args
ls_go:
  LDA LSCNT
  BNE ls_some
  LDA #<s_dot
  STA PATHPTR
  LDA #>s_dot
  STA PATHPTR+1
ls_path:
  JSR openr
  BCC ls_ok
  JMP fail
ls_ok:
  BIT DFLAG
  BPL ls_file
  JMP ls_dir
ls_file:
  LDA PATHPTR
  STA PRLO
  LDA PATHPTR+1
  STA PRHI
  JMP entry

ls_some:
  CMP #1
  BEQ ls_path     ; PATHPTR is the only one
ls_files:
  JSR ls_first
ls_fnext:
  JSR ls_stat
  BCS ls_fskip
  BIT DFLAG
  BMI ls_fskip
  LDA LONGF
  ORA LSLIN
  BEQ ls_fcol
  JSR ls_file
  JMP ls_fskip
ls_fcol:
  LDY #$FF
ls_fcopy:
  INY
  LDA (PATHPTR),Y
  STA IOBUF,Y
  BNE ls_fcopy
  JSR ls_put
  BCC ls_fskip
  INC LSLIN       ; does not fit columns: again, a name a line
  BNE ls_files
ls_fskip:
  JSR ls_step
  BCC ls_fnext
  JSR ls_cols
  JSR ls_first
ls_dnext:
  JSR ls_stat
  BCC ls_dstat
  JSR fail
  JMP ls_dskip
ls_dstat:
  BIT DFLAG
  BPL ls_dskip
  JSR putpath
  LDA #$3A
  JSR out
  JSR crout
  JSR ls_path
  JSR ls_close
ls_dskip:
  JSR ls_step
  BCC ls_dnext
  RTS

; Z set when word X is an option; Y = its offset in LINE.
ls_opt:
  LDY WORDS,X
  LDA LINE,Y
  CMP #$2D
  RTS

; Go to the first path, or from word CATI to the next. Carry set past the end.
; Also empties the columns.
ls_first:
  JSR ls_empty
  STA CATI
ls_step:
  INC CATI
  LDX CATI
  CPX WORDN
  BCS ls_srts
  JSR ls_opt
  BEQ ls_step
  CLC
ls_srts:
  RTS

; Describe the path at word CATI.
ls_stat:
  LDX CATI
  JSR setpath
  JMP sys_stat

; Open PATHPTR for reading -> INFD.
openr:
  LDA #0
  STA OMODE
  JSR sys_open
  BCS or_rts      ; A = the error
  LDA FD
  STA INFD
or_rts:
  RTS

ls_close:
  LDA INFD
  STA FD
  JMP SYSCLOSE

; A directory on the screen goes in columns (ADR 0127): stash every name in
; bank 1, then let the ROM lay them out. A name too long for two columns, or
; one more than there are slots, starts again with a name a line.
ls_dir:
  LDA LONGF
  BNE ls_line
  JSR ls_empty
ls_name:
  JSR ls_get
  BEQ ls_cols
  TAY
  BIT DFLAG
  BPL ls_nul
  CPY #COLMAX
  BCS ls_again
  LDA #$2F
  STA IOBUF,Y
  INY
ls_nul:
  LDA #0
  STA IOBUF,Y
  JSR ls_put
  BCC ls_name
ls_again:
  JSR ls_close
  JSR openr
  BCC ls_line
  JMP fail
ls_line:
  JSR ls_get
  BEQ ls_end
  LDA #<IOBUF
  STA PRLO
  LDA #>IOBUF
  STA PRHI
  JSR entry
  JMP ls_line

ls_empty:
  LDA #0
  STA COLN
  STA COLW
  RTS

; Print the names stashed so far, if any, in columns.
ls_cols:
  LDA COLN
  BEQ ls_end
  JMP SYSCOLS

; Stash the name in IOBUF, Y characters long. Carry set when it does not fit.
ls_put:
  CPY #COLMAX+1
  BCS ls_end
  CPY COLW
  BCC ls_stash
  STY COLW
ls_stash:
  LDA COLN
  CMP #255
  BCS ls_end
  JSR SYSSLOT
  LDA #MMSTASH
  STA MMCMD
  INC COLN
  CLC
  RTS

; ls_read, but without the names that start with a dot unless -a is given.
ls_get:
  JSR ls_read
  BEQ ls_end
  LDX IOBUF
  CPX #$2E
  BNE ls_end
  LDX LSALL
  BEQ ls_get
  RTS

; Next entry of the directory INFD: A = its name's length, 0 and Z at the end.
ls_read:
  LDA INFD
  STA FD
  JSR sys_rdir
  LDA #0
  BCS ls_end
  LDA COUNT
ls_end:
  RTS

; Print one listing line for the name at PRLO/PRHI with DFLAG and SIZE.
entry:
  BIT LONGF
  BVC en_name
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
  JSR SYSNUM8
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

; rm file...: remove each file; report the ones that fail.
b_rm:
  LDA WORDN
  CMP #2
  BCS rm_go
  JMP no_arg      ; the same missing-operand message as mkdir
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
  RTS

; mv src dst: move src to dst, or into dst when it is a directory. The
; destination path goes to IOBUF for SYSRENAME.
b_mv:
  LDA WORDN
  CMP #3
  BEQ mv_go
  BCC no_argj
  LDA #EMMANY
  JMP opmsg
no_argj:
  JMP no_arg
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
  BCS failk
  RTS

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
  JSR openr
  BCC mr_open
failk:
  JMP fail
mr_open:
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
  JSR ls_close
mr_end:
  RTS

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

; Replace each word of LINE whose last path part holds * or ? with the names
; that match, in name order; a word that matches nothing stays (ADR 0128). The
; new line is built at NEWLINE and copied back. A line with no wildcard is not
; touched. Carry set: message in IOBUF.
glob:
  LDY #0
gl_any:
  LDA LINE,Y
  BEQ gl_none
  JSR gl_wild
  BEQ gl_some
  INY
  BNE gl_any
gl_none:
  CLC
  RTS
gl_some:
  LDY #0
  STY GOUT
  STY GREDIR
gl_word:
  LDA LINE,Y
  BEQ gl_done
  CMP #$20
  BNE gl_begin
  INY
  BNE gl_word
gl_begin:
  STY GSTART
  STY GPAT
  LDA #0
  STA GFLAG
gl_scan:
  LDA LINE,Y
  BEQ gl_end
  CMP #$20
  BEQ gl_end
  JSR gl_wild
  BNE gl_slash
  LDA GFLAG
  ORA #1
  STA GFLAG
  INY
  BNE gl_scan
gl_slash:
  INY
  CMP #$2F
  BNE gl_scan
  STY GPAT        ; a wildcard before a slash moves out of bit 0
  ASL GFLAG
  JMP gl_scan
gl_end:
  STY GEND
  LDA GFLAG
  BEQ gl_plain
  LDA GREDIR
  BNE gl_bad
  LDA GFLAG
  LSR A
  BNE gl_plain
  JSR gl_list
  BCS gl_next     ; something matched
gl_plain:
  LDA GEND
  JSR gl_word1
gl_next:
  LDY GSTART
  JSR opkind
  CMP #$7C
  BNE gl_op
  LDA #0
gl_op:
  STA GREDIR
  LDY GEND
  JMP gl_word
gl_done:
  LDY GOUT
  STY SHLEN
  STA NEWLINE,Y
gl_back:
  LDA NEWLINE,Y
  STA LINE,Y
  DEY
  CPY #$FF
  BNE gl_back
  CLC
  RTS
gl_bad:
  LDA #EMWILD
  JMP plerr

; Z set when A is * or ?. Keeps A.
gl_wild:
  CMP #$2A
  BEQ gl_wrts
  CMP #$3F
gl_wrts:
  RTS

; Add a space, unless the line is empty, and LINE from GSTART up to offset A.
gl_word1:
  STA TEMPA
  LDA GOUT
  BEQ gl_w1
  LDA #$20
  JSR gl_put
gl_w1:
  LDX GSTART
gl_w2:
  CPX TEMPA
  BEQ gl_wrts
  LDA LINE,X
  JSR gl_put
  INX
  BNE gl_w2

; Add A to the new line. When it is full, leave by the prompt.
gl_put:
  LDY GOUT
  CPY #254
  BCS gl_full
  STA NEWLINE,Y
  INC GOUT
  RTS
gl_full:
  LDA #EMARGS
  JSR plerr
  JMP pr_bad      ; the prompt resets the stack and closes the directory

; Add every match of the word at GSTART. Carry set when there was one.
gl_list:
  LDA GOUT
  PHA
  LDA #>LINE
  STA PATHPTR+1
  LDA GSTART
  STA PATHPTR
  LDX GPAT
  CPX GSTART
  BNE gl_open
  LDA #<s_dot
  STA PATHPTR
  LDA #>s_dot
  STA PATHPTR+1
gl_open:
  LDA LINE,X      ; end the directory's path at the pattern
  PHA
  LDA #0
  STA LINE,X
  JSR openr
  PLA
  LDX GPAT
  STA LINE,X
  BCS gl_ldone
  BIT DFLAG
  BPL gl_lend
gl_read:
  JSR ls_read
  BEQ gl_lend
  JSR gl_match
  BCC gl_read
  LDA GPAT
  JSR gl_word1
  LDX #0
gl_name:
  LDA IOBUF,X
  BEQ gl_read
  JSR gl_put
  INX
  BNE gl_name
gl_lend:
  JSR ls_close
gl_ldone:
  PLA
  CMP GOUT
  CLC
  BEQ gl_lrts
  SEC
gl_lrts:
  RTS

; Does the name in IOBUF match the pattern at GPAT up to GEND? Carry set when
; it does. A name with a space, a hidden one unless the pattern starts with a
; dot, and the words < > | never do.
gl_match:
  LDX #0
gm_sp:
  LDA IOBUF,X
  BEQ gm_ok
  CMP #$21
  BCC gm_no
  INX
  BNE gm_sp
gm_ok:
  LDX GPAT
  LDA IOBUF
  CMP #$2E
  BNE gm_ops
  CMP LINE,X
  BNE gm_no
gm_ops:
  LDY IOBUF+1
  BNE gm_go
  JSR op1
  BEQ gm_no
gm_go:
  JMP SYSMATCH
gm_no:
  CLC
  RTS
