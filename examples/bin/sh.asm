; sh: the OS shell, run from the ROM boot stub as /bin/sh (ADR 0065, ADR 0110).
; Loads at $BB00 and stays resident while programs run: a program returns to
; it with RTS. A /path$ prompt, the built-ins cd, mon, exit and sh, and /bin
; programs for every other name, ls and cat among them (ADR 0151). The host
; checks each line for < > and | and hands the shell one stage at a time.
; A command word with / runs the .asm or binary file at that path.
;
; Quotes turn into codes for the characters that they protect, so what reads the
; line does not see those; && || and ; are taken apart before anything is
; expanded, one command at a time (ADR 0156).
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
TXTPTR   = $0E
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
GPAT     = $B2 ; wildcards ($B2-$B9): offset of the word's last path part,
GSTART   = $B3 ;   of the word,
GEND     = $B4 ;   and of its end
GOUT     = $B5 ; length of the new line
GFLAG    = $B6 ; 1 when only the last path part has a wildcard
GREDIR   = $B7 ; the word before was < or >
GSTAR    = $B8 ; matcher: pattern offset after the last *, 0 before one
GNAME    = $B9 ;   and where in the name it began to match
INFD     = $BB
PRLO     = $BD ; print / compare pointer
PRHI     = $BE
ECUR     = $B2 ; line editor ($B2-$B4): cursor's offset in the line,
EMODE    = $B3 ;   1 at the prompt, 0 for text typed to a command,
HPOS     = $B4 ;   and how many lines back in the history, 0 the typed one
CPST     = $B5 ; completion ($B5-$BA): offset of the word,
CPPT     = $B6 ;   of its last path part,
CPCNT    = $B7 ;   names that match, none, one or more,
CPLEN    = $B8 ;   characters they share,
CPCMD    = $B9 ;   1 when the word is a command,
CPDIR    = $BA ;   and $80 when the first match is a directory
VNAME    = $B2 ; variables: offset of a name in the line
SDEP     = $5A ; how many scripts are running,
BDEP     = $5B ;   and how many blocks are open (ADR 0185)
TEMPA    = $47
TEMPB    = $48
TEMPC    = $49
SAVEY    = $4C
CLRNOW   = $4D ; $F0 with CLRCHK $0F: the next prompt is white on black
CLRCHK   = $4E

RDKEY    = $FD0C
LINE     = $0200
WORDS    = $0300 ; offsets of up to 127 words, over the stage table once a stage is open
NEWLINE  = $0700 ; the line with its wildcards expanded; the image loader's buffer and argv later
LINEM1   = $01FF ; LINE - 1, NEWLINE - 1 and WORDS - 1
NEWM1    = $06FF
WORDSM1  = $02FF
ARGBUF   = $0600
MMMAIN   = $0880 ; memory manager (ADR 0067): the stage list lives in bank 1
MMOFF    = $0882
MMBANK   = $0884
MMLEN    = $0885
MMCMD    = $0887
MMDST    = $0889
MMSTASH  = $00
MMFETCH  = $01
MMMOVE   = $03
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
VFROM    = $47 ; special parameters: the first and the last word to copy,
VTO      = $48
VCOUNT   = $49 ;   and how many there are
COLN     = $50 ; completion: names in the slots, and the longest; SHCOLS uses $50-$55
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
QFULL    = 14    ; lines that leave no room for the three stages of a build
QSIZE    = 80
HISTS    = 8     ; lines of history, 128 bytes each from bank 1 $0000 (ADR 0145)
HISTPG   = $00
VARPG    = $1F ; variables: bank 1 $1F00, "NAME=value" strings and a NUL
SCRPG    = $F6 ; scripts: 4 records of 128 bytes from bank 1 $F600, each the
SCRPATH  = 4   ;   position of its next line (3 bytes) and its path from byte 4;
SDEPLO   = $02 ;   how many are running is at $F502
SCRMAX   = 4
BLOCKS   = 8     ; blocks in each other, in all scripts
FORS     = 3     ; loops of those
B_IF     = 0     ; states of a block: the condition of an if runs,
B_THEN   = 1     ;   its branch does,
B_ELSE   = 2     ;   none has yet, so elif and else count,
B_OVER   = 3     ;   the rest is passed over,
B_PASS   = 4     ;   a loop does not run,
B_FOR    = 5     ;   a do has to come,
B_LOOP   = 6     ;   the loop runs,
B_NONE   = 7     ;   and there is no block
DO_NEW   = $10   ; begin a block in the state of the low digit
DO_IF    = $20   ; ask the status
DO_FOR   = $40   ; less is to end the block, and more to go round
FORREST  = $0603 ; the page of a loop, in ARGBUF
FORTEXT  = $0604
FORLINE  = 4
FORLEN   = 252
KLEFT    = $08
KRIGHT   = $15
KUP      = $10
KDOWN    = $0E
KHOME    = $01
KEND     = $05
SEGPG    = $FB   ; bank 1 $FB00: the command as it was typed, for d_build (ADR 0165)
MAXBUILD = 8     ; builds in a row before the shell gives up
WORDPG   = $EB   ; bank 1 $EB00: the last word of the previous command, for $_, and
                 ;   from $EC00 a page for each script: its name and arguments (ADR 0152)
PART2    = $C800 ; the second part of the shell, 2,048 bytes (ADR 0144)
PART2LEN = $0800
PART2AT  = $1700 ; where it waits in the text bank
PART3    = $B800 ; the third part, 768 bytes at most (ADR 0156),
PART4    = $B400 ;   and the fourth, 1,024 (ADR 0185)
PART3PG  = $03
PART4PG  = $04
PART3AT  = $E2   ; where they wait in bank 1, and what was there while one of them
PART4AT  = $DE   ;   is here: $E200, $DE00, and $B400 of the slots of SYSSLOT
PARTSV   = $B4
SLOTS    = 240   ; slots before that
RESTPG   = $E5   ; bank 1 $E500: what is left of a line, a page for the prompt, for
RESTQ    = 5     ;   each script and for the queue: an operator and the text
QCODES   = 11    ; codes for protected characters, from 1 (qtab)
QDOLLAR  = 12    ; a $ in double quotes
ENCF     = $4A   ; bit 7: gl_put protects what it adds
KEEPX    = $4B
QCHAR    = $B2   ; the open quote
PLAPP    = $0303 ; $10 when the output is appended
PLTAB    = $0300 ; stage table page, rebuilt from bank 1 $FC00 for every stage
PLENT    = $0310 ; 16 entries of cmd, in, out offsets; paths follow from $0340


; ---------------------------------------------------------------------------
; The fourth part (ADR 0185): quotes, and the blocks of if and for. It waits in
; bank 1, and is here only while a line is read. The image starts here, so its
; first bytes are the entry.
; ---------------------------------------------------------------------------
* = $B400
  JMP shell

; Block 0 is there when no other is. These arrays stay in the first 256 bytes,
; which go back to bank 1 after every command.
bstate:           ; B_IF to B_NONE
  .byte B_NONE, 0, 0, 0, 0, 0, 0, 0, 0
blevel:           ; how many scripts were running when it began
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0
bnext:            ; for: offset of the next word in its page
  .byte 0, 0, 0, 0, 0, 0, 0, 0, 0
forpg:            ; pages of bank 1 for loops in each other: 252 bytes from byte 4
  .byte $F5, $FE, $FF

; What a word does in the innermost block: a B_ state to go to, or a DO_.
; Columns: B_IF, B_THEN, B_ELSE, B_OVER, B_PASS, B_FOR, B_LOOP, B_NONE.
bwhat:
  .byte $10, $10, $13, $13, $13, $80, $10, $10 ; if
  .byte $20, $80, $02, $03, $80, $80, $80, $80 ; then
  .byte $80, $03, $00, $03, $80, $80, $80, $80 ; elif
  .byte $80, $03, $01, $03, $80, $80, $80, $80 ; else
  .byte $80, $30, $30, $30, $80, $80, $80, $80 ; fi
  .byte $40, $40, $14, $14, $14, $80, $40, $40 ; for
  .byte $80, $80, $80, $80, $04, $06, $80, $80 ; do
  .byte $80, $80, $80, $80, $30, $80, $50, $80 ; done
bwords:
  .text "if"
  .byte 0
  .text "then"
  .byte 0
  .text "elif"
  .byte 0
  .text "else"
  .byte 0
  .text "fi"
  .byte 0
  .text "for"
  .byte 0
  .text "do"
  .byte 0
  .text "done"
  .byte 0, 0
W_FI     = 18     ; offsets in bwords
W_DO     = 25
W_DONE   = 28
t_mpl:
  .text "misplaced "
  .byte 0
bword:
  .byte 0         ; offset of the word in bwords,
bafter:
  .byte 0         ;   and of what follows it in LINE

; The one entry. A = 0: take the quotes of LINE away. A = 1: LINE is a command;
; carry set when it is not to be run. A = 2: there are no more lines at the
; prompt or in the script. Uses SDEP and BDEP as scget left them.
part4in:
  TAX
  BNE bl_drop
  JMP qt_start
bl_drop:
  LDY BDEP        ; exit may have left blocks of its script
  LDA SDEP
  CMP blevel,Y
  BCS bl_ask
  DEC BDEP
  JMP bl_drop
bl_ask:
  DEX
  BEQ bl_line
  JSR btop
  CPX #B_NONE
  BNE bl_open
  JMP bl_run
bl_open:
  LDY #W_FI
  CPX #B_PASS
  BCC bl_miss
  LDY #W_DONE
bl_miss:
  STY bword
  LDA #<t_quote
  LDX #>t_quote
  JMP bl_err

; A command, or what is left of one after a word such as then.
bl_line:
  JSR find
  BCS bl_none
  JSR btop
  STX TEMPA
  TYA             ; the row of the word
  ASL A
  ASL A
  ASL A
  ORA TEMPA
  TAX
  LDA bwhat,X
  BPL bl_does
  JMP bl_bad
bl_does:
  LDX BDEP
  CMP #DO_NEW
  BCC bl_state
  CMP #DO_IF
  BCC bl_new
  BEQ bl_if
  CMP #DO_FOR
  BCC bl_end
  BNE bl_round
  JMP bl_for
bl_round:
  JMP bl_done
bl_if:
  LDA status
  BEQ bl_yes
  LDA #1
bl_yes:
  CLC
  ADC #B_THEN     ; or B_ELSE
bl_state:
  STA bstate,X
bl_more:
  LDY bafter
  JSR strip
  JMP bl_line
bl_new:
  AND #7
  JSR bpush
  JMP bl_more

; fi and the done of a loop that did not run: nothing may follow.
bl_end:
  JSR alone
  LDX BDEP
  DEC BDEP
  LDA bstate,X
  CMP #B_ELSE
  BNE bl_skip
  LDA #0          ; no branch ran
  STA status
  BEQ bl_skip

; No word of a block: it runs unless it is in one that does not.
bl_none:
  JSR btop
  CPX #B_ELSE
  BCC bl_run
  CPX #B_FOR
  BCC bl_skip
  BNE bl_run
  LDA SHLEN
  BEQ bl_skip
  LDY #W_DO
  JMP bl_miss
bl_run:
  CLC
  BCC bl_keep
bl_skip:
  SEC
bl_keep:
  PHP
  JSR scput
  LDA #>PART4
  LDX #0
  JSR mmset
  LDA #MMSTASH
  LDY #PART4AT
  JSR mmrun
  PLP
  RTS

bl_deep:
  LDA #<t_two
  LDX #>t_two
  JSR plerr
  JMP bl_stop
bl_bad:
  LDA #<t_mpl
  LDX #>t_mpl
bl_err:           ; the text at A (low) and X (high), and the word
  JSR plerr
  LDX bword
be_1:
  LDA bwords,X
  STA IOBUF,Y
  INX
  INY
  CMP #0
  BNE be_1
bl_stop:          ; it ends the scripts and the line, as Ctrl+C does
  JSR scdrop
  LDY #RESTPG
  JSR pgzero
  JMP pr_bad

; for name in words: they are expanded now, and wait with the rest of the line
; and the place in the script. The page has that place (3 bytes), the offset of
; the rest, the line without its for, and the rest.
bl_for:
  LDY bafter
  JSR strip
  JSR vexp
  JSR glob
  BCS bl_stop
  LDX #0
  LDA LINE
  JSR vfirst
  BCC bf_bad
  JSR vend
  LDY #0
  BEQ bf_in
bf_bad:
  JMP bl_bad
bf_in:            ; " in" and the end of the word
  LDA LINE,X
  CMP s_in,Y
  BNE bf_bad
  INX
  INY
  CPY #3
  BNE bf_in
  LDA LINE,X
  AND #$DF        ; a space or the end
  BNE bf_bad
  TXA
  CLC
  ADC #FORLINE
  PHA
  LDA #B_FOR
  JSR bpush
  PLA
  STA bnext,X
  LDA SDEP
  BEQ bf_line     ; at the prompt the place does not matter
  LDA #MMFETCH
  JSR screc
  LDX #2
bf_pos:
  LDA NEWLINE,X
  STA ARGBUF,X
  DEX
  BPL bf_pos
bf_line:
  LDX #0
  LDY #FORLINE
bf_1:
  LDA LINE,X
  STA ARGBUF,Y
  INX
  INY
  CPY #FORLEN
  BCS bf_long
  CMP #0
  BNE bf_1
  STY FORREST
  TYA
  PHA
  JSR rs_page
  LDA #>NEWLINE
  JSR pg_to
  PLA
  TAY
  LDX #0
bf_2:
  LDA NEWLINE,X
  STA ARGBUF,Y
  BEQ bf_put
  INX
  INY
  CPY #FORLEN
  BCC bf_2
bf_long:
  LDA #<t_args
  LDX #>t_args
  JSR plerr
  JMP bl_stop
bf_put:
  LDA #MMSTASH
  JSR forpage
  JSR fornext
  BCS bf_skip
  LDX BDEP        ; no words
  LDA #B_PASS
  STA bstate,X
  LDA #0
  STA status
bf_skip:
  JMP bl_skip

; done: the next word, and back to what follows the for.
bl_done:
  JSR alone
  LDA #MMFETCH
  JSR forpage
  JSR fornext
  BCS bd_go
  DEC BDEP
  JMP bl_skip
bd_go:
  LDX BDEP
  LDA #B_FOR
  STA bstate,X
  LDX FORREST
  LDY #0
bd_1:
  LDA ARGBUF,X
  STA NEWLINE,Y
  INX
  INY
  CMP #0
  BNE bd_1
  JSR rs_page
  LDA #<NEWLINE
  LDX #>NEWLINE
  JSR pgput
  LDA SDEP
  BEQ bf_skip
  LDA #MMFETCH
  JSR screc
  LDX #2
bd_pos:
  LDA ARGBUF,X
  STA NEWLINE,X
  DEX
  BPL bd_pos
  LDA #MMSTASH
  JSR screc
  JMP bl_skip

; Set the variable of the loop whose page is in ARGBUF to its next word. Carry
; clear when there is none.
fornext:
  LDX BDEP
  LDA bnext,X
  TAX
fn_sp:
  LDA ARGBUF,X
  BEQ fn_none
  INX
  CMP #$20
  BEQ fn_sp
  DEX
  LDY #$FF
fn_name:
  INY
  LDA FORTEXT,Y
  STA LINE,Y
  CMP #$20
  BNE fn_name
  LDA #$3D
  BNE fn_put
fn_word:
  LDA ARGBUF,X
  BEQ fn_set
  CMP #$20
  BEQ fn_set
  INX
fn_put:
  STA LINE,Y
  INY
  BNE fn_word
fn_set:
  LDA #0
  STA LINE,Y
  TXA
  LDX BDEP
  STA bnext,X
  JSR vset        ; carry set
  RTS
fn_none:
  CLC
  RTS

; Begin a block in state A. X = its number.
bpush:
  LDX BDEP
  CPX #BLOCKS
  BEQ bp_deep
  INX
  STX BDEP
  STA bstate,X
  LDA SDEP
  STA blevel,X
  RTS
bp_deep:
  JMP bl_deep

; Stash ARGBUF as the page of the innermost loop, or fetch it (A).
forpage:
  PHA
  LDX BDEP
  LDY #$FF
fp_1:
  LDA bstate,X
  CMP #B_FOR
  BCC fp_2        ; block 0 is B_NONE, but not looked at
  INY
fp_2:
  DEX
  BNE fp_1
  CPY #FORS
  BCS bp_deep
  LDA forpg,Y
  TAY
  LDA #>ARGBUF
  LDX #FORLEN
  JSR mmset
  PLA
  LDX #4
  JMP mmrun

; X = the state of the innermost block of this script or of the prompt.
btop:
  LDX BDEP
  LDA blevel,X
  CMP SDEP
  BEQ bt_1
  LDX #0
bt_1:
  LDA bstate,X
  TAX
  RTS

; Y = the number of the word that LINE starts with, and bword, bafter. Carry
; set when it is none of a block.
find:
  LDX #$FF
fi_sp:
  INX
  LDA LINE,X
  CMP #$20
  BEQ fi_sp
  STX TEMPA       ; where it starts
  LDX #0
  STX TEMPB
fi_try:
  STX bword
  LDY TEMPA
fi_ch:
  LDA bwords,X
  BEQ fi_fits
  CMP LINE,Y
  BNE fi_next
  INX
  INY
  BNE fi_ch
fi_fits:
  LDA LINE,Y
  AND #$DF
  BEQ fi_got
fi_next:
  LDA bwords,X
  INX
  CMP #0
  BNE fi_next
  INC TEMPB
  LDA bwords,X
  BNE fi_try
  SEC
  RTS
fi_got:
  STY bafter
  LDY TEMPB
  CLC
  RTS

; Nothing but spaces may follow the word.
alone:
  LDY bafter
  JSR strip
  TYA
  BNE al_bad
  RTS
al_bad:
  JMP bl_bad

s_in:
  .text " in"

; Put what is in quotes into codes and take the quotes away (ADR 0156), and cut
; the comment of a script's line. NEWLINE = the line after a ;.
qt_start:
  LDX #0
  STX QCHAR
  LDY #1
  LDA #$3B
  STA NEWLINE
qt_next:
  LDA LINE,X
  BEQ qt_end
  INX
  STA TEMPA
  CMP #$22
  BEQ qt_mark
  CMP #$27
  BEQ qt_mark
  CMP #$23
  BNE qt_char
  LDA QCHAR       ; # begins a comment at the start of a word
  ORA queued
  BNE qt_char
  LDA SDEP
  BEQ qt_char
  CPY #1
  BEQ qt_end
  LDA NEWM1,Y
  CMP #$20
  BEQ qt_end
qt_char:
  LDA QCHAR
  BEQ qt_plain
  CMP #$22
  BNE qt_code
  LDA TEMPA
  CMP #$24
  BNE qt_code
  LDA #QDOLLAR
  BNE qt_put
qt_mark:
  LDA QCHAR
  BEQ qt_open
  EOR TEMPA
  BNE qt_code     ; the other quote is text
  BEQ qt_set
qt_open:
  LDA TEMPA
qt_set:
  STA QCHAR
  JMP qt_next
qt_code:
  LDA TEMPA
  JSR encode
  JMP qt_put
qt_plain:
  LDA TEMPA
qt_put:
  STA NEWLINE,Y
  INY
  BNE qt_next
qt_end:
  LDA #0
  STA NEWLINE,Y
  LDA QCHAR
  BEQ qt_rts
  STA PLOPR
  LDA #<t_quote
  LDX #>t_quote
  JSR plerrop
  JMP pr_bad
qt_rts:
  RTS

; ---------------------------------------------------------------------------
; The third part (ADR 0156): completion. It waits in bank 1, and is here only
; while Tab works.
; ---------------------------------------------------------------------------
* = $B800

part3at:
  TAX
  BEQ complete
  JMP build

; Complete the word left of the cursor (ADR 0145). The names that match are
; stashed for SHCOLS as ls does; NEWLINE holds the first of them, of which
; CPLEN characters are common to all.
complete:
  LDY ECUR
cp_back:
  TYA
  BEQ cp_word
  LDA LINEM1,Y
  CMP #$20
  BEQ cp_word
  DEY
  BNE cp_back
cp_word:
  STY CPST
  STY CPPT
  LDX #0
  STX CPCMD
  STX CPCNT
  STX NEWLINE+128
  JSR ls_empty
cp_part:
  CPY ECUR
  BEQ cp_first
  LDA LINE,Y
  INY
  CMP #$2F
  BNE cp_part
  STY CPPT
  BEQ cp_part
cp_first:
  LDY CPST        ; a command starts the line or follows a |
cp_f1:
  DEY
  CPY #$FF
  BEQ cp_cmd
  LDA LINE,Y
  CMP #$20
  BEQ cp_f1
  CMP #$7C
  BNE cp_file
cp_cmd:
  LDA CPPT
  CMP CPST
  BNE cp_file     ; it has a slash
  CMP ECUR
  BEQ cp_rts
  INC CPCMD
  LDX #0
cp_b1:
  LDY #0
cp_b2:
  LDA bnames,X
  STA IOBUF,Y
  INX
  INY
  CMP #0
  BNE cp_b2
  STA DFLAG
  STX TEMPA
  JSR cp_name
  LDX TEMPA
  LDA bnames,X
  BNE cp_b1
  LDA #<s_bin
  LDX #>s_bin
  BNE cp_dir
cp_rts:
  RTS
cp_file:
  LDA #<s_dot
  LDX #>s_dot
  LDY CPPT
  CPY CPST
  BEQ cp_dir
  LDA CPST
  LDX #>LINE
cp_dir:
  STA PATHPTR
  STX PATHPTR+1
  LDY CPPT
  LDA LINE,Y
  PHA
  LDA #0
  STA LINE,Y      ; end the directory's path before the last part
  JSR openr
  PLA
  LDY CPPT
  STA LINE,Y
  BCS cp_all
  BIT DFLAG
  BPL cp_close
cp_read:
  JSR ls_read
  BEQ cp_close
  JSR cp_entry
  JMP cp_read
cp_close:
  JSR ls_close
cp_all:
  LDA CPCNT
  BEQ cp_done2
  LDA ECUR
  SEC
  SBC CPPT
  TAX
  CPX CPLEN
  BEQ cp_done
cp_add:
  LDA NEWLINE,X
  JSR ed_ins
  INX
  CPX CPLEN
  BNE cp_add
  LDY CPCNT
  DEY
  BNE cp_done2
cp_done:
  LDY CPCNT
  DEY
  BNE cp_list
  LDA #$20
  BIT CPDIR
  BPL cp_end
  LDA #$2F
cp_end:
  JMP ed_ins
cp_done2:
  RTS

; The choices, then the prompt and the line again.
cp_list:
  LDA ECUR
  PHA
  JSR ed_end
  JSR crout
  JSR ls_cols
  JSR prtext
  LDA #0
  STA ECUR
  JSR ed_end
  PLA
  STA TEMPA
cp_l1:
  LDA ECUR
  CMP TEMPA
  BEQ cp_done2
  JSR ed_left
  JMP cp_l1

; A name of a directory. For a command it has to be a program: no extension, or
; .asm or .c, which goes. A built-in of that name hides it.
cp_entry:
  LDA CPCMD
  BEQ cp_name
  BIT DFLAG
  BMI cp_erts
  LDY #$FF
cp_e1:
  INY
  LDA IOBUF,Y
  BEQ cp_e4
  CMP #$2E
  BNE cp_e1
  LDX #0
cp_e2:
  LDA s_ext,X
  BEQ cp_erts
  STX TEMPB
  STY TEMPA
cp_e3:
  LDA s_ext,X
  CMP IOBUF,Y
  BNE cp_enx
  INX
  INY
  CMP #0
  BNE cp_e3
  LDY TEMPA
  LDA #0
  STA IOBUF,Y
  BEQ cp_e4
cp_enx:
  LDX TEMPB
cp_es:
  LDA s_ext,X
  INX
  CMP #0
  BNE cp_es
  LDY TEMPA
  JMP cp_e2
cp_e4:
  LDA #<IOBUF
  STA PRLO
  LDA #>IOBUF
  STA PRHI
  JSR builtin
  BNE cp_name
cp_erts:
  RTS

; The name in IOBUF: count and stash it if it matches.
cp_name:
  LDY #0
  LDX CPPT
cp_n1:
  CPX ECUR
  BEQ cp_n2
  LDA LINE,X
  CMP IOBUF,Y
  BNE cp_no
  INX
  INY
  BNE cp_n1
cp_n2:
  TYA
  BNE cp_n3
  LDA IOBUF       ; a hidden name only when its dot is typed
  CMP #$2E
  BEQ cp_no
cp_n3:
  LDY #0
  LDX #0          ; stays 0 while it is the name before
cp_n4:
  LDA IOBUF,Y
  CMP NEWLINE+128,Y
  BEQ cp_n5
  INX
cp_n5:
  STA NEWLINE+128,Y
  CMP #0
  BEQ cp_n6
  CMP #$21
  BCC cp_no
  INY
  BPL cp_n4
cp_no:
  RTS
cp_n6:
  TXA
  BEQ cp_no
  LDA CPCNT
  BNE cp_more
  STY CPLEN
  LDA DFLAG
  STA CPDIR
cp_c1:
  LDA IOBUF,Y
  STA NEWLINE,Y
  DEY
  BPL cp_c1
  BMI cp_put
cp_more:
  LDY #0
cp_m1:
  CPY CPLEN
  BEQ cp_put
  LDA IOBUF,Y
  CMP NEWLINE,Y
  BNE cp_m2
  INY
  BNE cp_m1
cp_m2:
  STY CPLEN
cp_put:
  LDA CPCNT
  CMP #2
  BEQ cp_p0
  INC CPCNT
cp_p0:
  LDY #$FF
cp_p1:
  INY
  LDA IOBUF,Y
  BNE cp_p1
  BIT DFLAG
  BPL cp_p2
  LDA #$2F
  STA IOBUF,Y
  INY
cp_p2:
  CPY #COLMAX
  BCC cp_p3
  LDY #COLMAX
cp_p3:
  LDA #0
  STA IOBUF,Y
  JMP ls_put
s_bin:
  .text "/bin"
  .byte 0
s_ext:
  .text ".asm"
  .byte 0
  .text ".c"
  .byte 0, 0

; A source file: the host left its path in IOBUF. Carry set: LINE is the command
; that builds it, "run -l <path>", which runs next. It and what it queues have a
; queue of their own behind the lines that wait. When that is empty, the command
; at SEGPG runs again, with its pipe and its redirects (ADR 0165, ADR 0189).
; Carry clear: the text in IOBUF says why not. A source from the future is
; always newer than its image, so there is an end to building.
build:
  LDX #$FF
bu_run:
  INX
  LDA m_run,X
  STA LINE,X
  BNE bu_run
  TAY
bu_path:
  LDA IOBUF,Y
  JSR encode
  STA LINE,X
  INX
  INY
  CMP #0
  BNE bu_path
  DEX
  STX SHLEN
  LDA #0
  STA OMODE
  JSR sys_stage   ; end the stage, and close its redirects
  BCS bu_no
  INC built
  LDA built
  CMP #MAXBUILD
  LDA #<t_nob
  LDX #>t_nob
  BCS bu_err
  JSR qget
  LDA QCNT
  CMP #QFULL
  LDA #<t_two
  LDX #>t_two
  BCS bu_err
  LDA QCNT
  STA outq+1
  LDA QHEAD
  STA outq
  ADC QCNT        ; carry is clear
  AND #QMASK
  STA QHEAD
  LDA qrest
  STA outrest
  LDA #0
  STA QCNT
  STA qrest
  JSR qput
  INC inner
  LDA #$81
  STA queued
  SEC
  RTS
bu_err:
  JSR plerr
bu_no:
  CLC
  RTS

ls_empty:
  LDA #0
  STA COLN
  STA COLW
  RTS

; Print the names stashed so far, if any, in columns.
ls_cols:
  LDA COLN
  BEQ ls_end
  JMP columns

; Stash the name in IOBUF, Y characters long. Carry set when it does not fit.
ls_put:
  CPY #COLMAX+1
  BCS ls_end
  CPY COLW
  BCC ls_stash
  STY COLW
ls_stash:
  LDA COLN
  CMP #SLOTS
  BCS ls_end
  JSR SYSSLOT
  LDA #MMSTASH
  STA MMCMD
  INC COLN
  CLC
ls_end:
  RTS

; ---------------------------------------------------------------------------
; The part that stays.
; ---------------------------------------------------------------------------
* = $BB00
  JMP shell
  JMP abort
  JMP prompt
  JMP sys_queue
  JMP getline     ; for cat and others (ADR 0151)
  JMP errtext     ; SHERRT and SHCOLS (ADR 0153)
  JMP columns

; The ROM syscalls under the shell's own names.
sys_open = SYSOPEN
sys_read = SYSREAD
sys_write = SYSWRITE
sys_rdir = SYSRDIR
sys_chdir = SYSCHDIR
sys_getcwd = SYSGETCWD
sys_screen = SYSSCREEN
sys_load = SYSLOAD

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
  LDA #MMSTASH    ; keep the other parts before anything overwrites them
  JSR part2
  JSR stash34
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
  LDA #MMFETCH    ; what follows is in the second part
  JSR part2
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
  LDA qrest
  BNE pr_rest
  JSR qpop        ; COUNT = the next queued line's length, DFLAG set
  JMP pr_next
pr_serr:
  JSR perr
  JMP prompt
pr_rest:
  JSR tidy
  LDA #$80        ; it is no line of a build, also after one that failed
  STA queued
  JSR rest        ; the rest of a queued line
  BCS pr_seg
  LDA status
  BEQ prj
  JSR qdrop
  JMP prompt
pr_next:
  LDA COUNT
  BEQ pr_idle
  STA SHLEN
  JSR tidy        ; between stages: no prompt and no new row
  LDA DFLAG
  BEQ pr_go
  STA queued
  JSR echoq       ; a queued line: show it, then run it as if typed
  JMP pr_line
pr_go:
  JMP pr_cmd
pr_idle:
  JSR settle
  JSR scnext      ; the next line of a script
  BCS pr_line
pr_row:
  JSR prtext
  JSR getcmd
  BCC pr_line
  JMP prompt
pr_line:
  LDY SHLEN
  LDA #0
  STA LINE,Y
  JSR quote       ; protect what is in quotes, and take the first command
pr_seg:
  JSR block       ; if and for
  BCS prj
  LDA inner       ; a line of a build leaves the command that waits for it
  BNE pr_exp
  LDA #<LINE      ; it runs again if its program has to be built first
  LDX #>LINE
  LDY #SEGPG
  JSR pgput
pr_exp:
  JSR vexp        ; variables first
  JSR vset
  BCS prj         ; the line set one
  JSR glob        ; then wildcards, before the operators, so a list that does not fit runs nothing
  BCS pr_bad
  JSR sys_line    ; split at < > |, open the first stage, LINE = its command
  BCC pr_ok
pr_bad:
  JSR perr
prj:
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
  JSR unquote     ; and keep the last word for $_
  LDX #0
  JSR wordptr
  JSR builtin
  BNE d_bin
  LDA TEMPA
  CMP #2
  BEQ pr_exit     ; exit leaves the status of the command before it
  LDX #0
  STX status
pr_exit:
  ASL A
  TAX
  LDA btab,X
  STA ENTRY
  LDA btab+1,X
  STA ENTRY+1
  BNE d_jsr       ; a built-in returns with RTS, as a program does

; Z set when the word at PRLO/PRHI is a built-in; TEMPA = its number.
builtin:
  LDX #0
  STX TEMPA
bi_loop:
  LDA bnames,X
  BEQ bi_none
  JSR match
  BEQ bi_rts
  INC TEMPA
  JMP bi_loop
bi_none:
  LDA #1
bi_rts:
  RTS

; Print the prompt.
prtext:
  JSR sys_getcwd
  LDA #<CWDBUF
  LDX #>CWDBUF
  JSR puts
  LDA #$24
  JSR out
  LDA #$20
  JMP out

; Not built in: load /bin/<word 0> and JSR it with ARGPTR at the rest of
; the line.
d_bin:
  LDX #0
  JSR setpath
  JSR unarg
  JSR sys_exec
  BCC d_run
  JMP d_fail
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
  STA status
d_jsr:
  JSR d_call
  JMP prompt
d_call:
  JMP (ENTRY)

; The host stops a program here (Ctrl+C, an unknown opcode): it leaves the
; reason in IOBUF and the status in EXITST. Print it on a fresh text row, then
; prompt.
abort:
  LDX #$FF
  TXS
  JSR settle
  LDA #0
  STA qrest
  STA outrest     ; of the line that waits for a build too
  JSR qexit       ; the queue, the scripts and the rest of the line end too
  JSR scdrop
  LDY #RESTPG
  JSR pgzero
  JSR putio
  JSR crout
  JMP pr_row

; Print the queued line the host left in LINE on its own row.
echoq:
  LDA CURCOL
  BEQ eq_go
  JSR crout
eq_go:
  LDA LINE        ; one that starts with a space is not shown (ADR 0175)
  CMP #$20
  BEQ eq_end
  LDY #0
eq_ch:
  LDA LINE,Y
  BEQ eq_cr
  JSR decode
  JSR out
  INY
  BNE eq_ch
eq_cr:
  JMP crout
eq_end:
  RTS

; Close every handle, leave full screen, and start a fresh text row in
; the shell color.
settle:
  LDA #0
  STA queued
  STA built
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
  JSR name0
  JSR putpath
  JSR sep
  PLA
fl_msg:
  LDX #1
  STX EXITST
  JSR errmsg
  JMP crout

; Print the message for error code A.
errmsg:
  JSR errtext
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
  JMP mo_fail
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

; exit ends the session (request 23). The monitor's X and Q (request 4)
; come back to the prompt instead while a root is mounted.
b_exit:
  JSR scget
  LDA SDEP
  BNE ex_script
  LDA #23
  STA OSREQ
  JMP YIELD
ex_script:
  DEC SDEP        ; in a script it ends only that
  JMP scput

; Read a line into LINE with the cursor; length in SHLEN. Return ends it
; (carry clear, new line printed); Ctrl+D on an empty line returns carry
; set. The arrows, Home and End move in the line. At the prompt (getcmd) Up and
; Down bring back earlier lines and Tab completes a name (ADR 0145).
getline:
  LDA #0
  BEQ gl_init
getcmd:
  LDA #1
gl_init:
  STA EMODE
  LDA #0
  STA SHLEN
  STA ECUR
  STA HPOS
gl_rd:
  JSR RDKCUR
  CMP #$0D
  BEQ gl_cr
  CMP #$04
  BNE gl_key
  LDY SHLEN
  BNE gl_rd
  SEC
  RTS
gl_cr:
  JSR ed_end
  JSR crout
  LDA EMODE
  BEQ gl_ok
  JSR hs_add
gl_ok:
  CLC
  RTS
gl_key:
  JSR ed_key
  JMP gl_rd

ed_key:
  CMP #$20
  BCC ed_ctl
  CMP #$7F
  BNE ed_ins

; Remove the character before the cursor.
  LDY ECUR
  BEQ ed_rts
  JSR ed_left
ed_bs1:
  LDA LINE,Y
  STA LINEM1,Y
  INY
  CPY SHLEN
  BCC ed_bs1
  DEC SHLEN

; Print the line from the cursor on and a space, and move back.
ed_tail:
  LDY ECUR
ed_t1:
  CPY SHLEN
  BEQ ed_t2
  LDA LINE,Y
  JSR out
  INY
  BNE ed_t1
ed_t2:
  LDA #$20
  JSR out
ed_t3:
  LDA #$08
  JSR out
  CPY ECUR
  BEQ ed_rts
  DEY
  JMP ed_t3
ed_rts:
  RTS

ed_ctl:
  CMP #KLEFT
  BEQ ed_left
  CMP #KRIGHT
  BEQ ed_right
  CMP #KHOME
  BEQ ed_home
  CMP #KEND
  BEQ ed_end
  CMP #$09
  BNE ed_hist
  LDA EMODE
  BEQ ed_tab
  JMP tab
ed_hist:
  LDX EMODE
  BEQ ed_rts
  CMP #KUP
  BEQ hs_upj
  CMP #KDOWN
  BNE ed_rts
  JMP hs_down
hs_upj:
  JMP hs_up

; Put A into the line at the cursor. Keeps X.
ed_ins:
  LDY SHLEN
  CPY #254
  BCS ed_rts
  PHA
ed_i1:
  CPY ECUR
  BEQ ed_i2
  LDA LINEM1,Y
  STA LINE,Y
  DEY
  JMP ed_i1
ed_i2:
  PLA
  STA LINE,Y
  INC SHLEN
  INC ECUR
  JSR out
  LDA ECUR
  CMP SHLEN
  BNE ed_tail
  RTS

; These four keep X and Y.
ed_left:
  LDA ECUR
  BEQ ed_done
  DEC ECUR
  LDA #$08
  JMP out
ed_home:
  LDA ECUR
  BEQ ed_done
  JSR ed_left
  JMP ed_home
ed_right:
  LDA ECUR
  CMP SHLEN
  BEQ ed_done
  STY SAVEY
  LDY ECUR
  INC ECUR
  LDA LINE,Y
  LDY SAVEY
  JMP out
ed_end:
  LDA ECUR
  CMP SHLEN
  BEQ ed_done
  JSR ed_right
  JMP ed_end
ed_done:
  RTS

; Tab in text: spaces up to the next multiple-of-4 column of the line (1 to 4),
; ignored when they would not fit.
ed_tab:
  LDA ECUR
  AND #3
  EOR #3
  TAX             ; one less than the spaces
  SEC
  ADC SHLEN
  BCS ed_done
  CMP #255
  BCS ed_done
ed_tl:
  LDA #$20
  JSR ed_ins
  DEX
  BPL ed_tl
  RTS

; Copy 128 bytes between NEWLINE and record X of the ones that start at page Y
; of bank 1 (A = MMSTASH or MMFETCH).
rec:
  PHA
  TYA
  PHA
  TXA
  PHA
  LDA #>NEWLINE
  LDX #128
  JSR mmset
  PLA
  LSR A
  STA PLMMC
  LDA #0
  ROR A
  TAX
  PLA
  CLC
  ADC PLMMC
  TAY
  PLA
  JMP mmrun

; Keep the line as the newest of the history, unless it is empty, too long or
; the same as the newest.
hs_add:
  LDY SHLEN
  BEQ hs_rts
  BMI hs_rts
  LDA #0
  STA LINE,Y
  LDX #0
  JSR hs_get
  LDY #$FF
hs_same:
  INY
  LDA LINE,Y
  CMP NEWLINE,Y
  BNE hs_new
  CMP #0
  BNE hs_same
hs_rts:
  RTS
hs_new:
  LDA #$80        ; the others move up
  STA MMDST
  STA PLLEN
  LDA #HISTPG
  STA MMDST+1
  LDA #3
  STA PLLEN+1
  LDA #MMMOVE
  LDX #0
  LDY #HISTPG
  JSR mmrun
  LDA #>LINE
  LDX #128
  JSR mmset
  LDA #MMSTASH
  LDX #0
  LDY #HISTPG
  JMP mmrun
hs_get:
  LDY #HISTPG
  LDA #MMFETCH
  JMP rec

hs_up:
  LDX HPOS
  CPX #HISTS
  BEQ hs_done
  JSR hs_get
  LDA NEWLINE
  BEQ hs_done
  LDA HPOS
  BNE hs_u1
  LDY SHLEN       ; keep the typed line for the way down
  STA LINE,Y
hs_save:
  LDA LINE,Y
  STA ARGBUF,Y
  DEY
  CPY #$FF
  BNE hs_save
hs_u1:
  INC HPOS
  BNE hs_show
hs_down:
  LDX HPOS
  BEQ hs_done
  DEC HPOS
  DEX
  BEQ hs_typed
  DEX
  JSR hs_get
  JMP hs_show
hs_typed:
  LDY #$FF
hs_back:
  INY
  LDA ARGBUF,Y
  STA NEWLINE,Y
  BNE hs_back

; Show the line at NEWLINE in place of the typed one.
hs_show:
  JSR ed_home
  LDX SHLEN
  LDY #0
hs_s1:
  LDA NEWLINE,Y
  BEQ hs_s2
  STA LINE,Y
  JSR out
  INY
  BNE hs_s1
hs_s2:
  STY SHLEN
  STY ECUR
  STX TEMPA
hs_s3:
  CPY TEMPA       ; blank what is left of a longer one
  BCS hs_s4
  LDA #$20
  JSR out
  INY
  BNE hs_s3
hs_s4:
  CPY SHLEN
  BEQ hs_done
  LDA #$08
  JSR out
  DEY
  JMP hs_s4
hs_done:
  RTS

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
  .text "mon"
  .byte 0
  .text "exit"
  .byte 0
  .text "sh"
  .byte 0
  .byte 0
btab:
  .byte <b_cd, >b_cd, <b_mon, >b_mon, <b_exit, >b_exit, <b_sh, >b_sh

s_root:
  .text "/"
  .byte 0
s_dot:
  .text "."
  .byte 0
m_sep:
  .text ": "
  .byte 0
t_nob:
  .text "cannot build"
  .byte 0
m_run:
  .text "run -l "
  .byte 0
; ---------------------------------------------------------------------------
; Pipelines and redirects, parsed here (ADR 0101). A line with a bare | < or >
; word is split in place into one command string per stage; the < and > paths
; go to the table page. Both are stashed in bank 1 at $FC00 (table) and $FD00
; (commands) because a program in an earlier stage can overwrite main RAM.
;
; Table page ($0300): +3 append flag, +0 active, +1 current stage, +2 stage count, then 16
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

; A = the operator char when the word at LINE,Y is a bare | < > or >> (which
; gives >), else 0.
opkind:
  LDA LINE,Y
  JSR op1
  BNE ok_no
ok_chk:
  LDX LINE+1,Y
  BEQ ok_yes
  CPX #$20
  BEQ ok_yes
  LDA LINE,Y      ; >> is one too
  CMP #$3E
  BNE ok_no
  CPX #$3E
  BNE ok_no
  LDX LINE+2,Y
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

; Copy the message at A (low) and X (high) to IOBUF and set carry. Y = its end.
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
  CMP #$3E
  BNE spj1b
  CMP LINE+1,Y
  BNE spj1b
  INC PLRDX
  LDX #$10
  STX PLAPP
spj1b:
  JMP sp_loop
sp_mf:
  LDA #<t_mfa
  LDX #>t_mfa
  JMP plerrop
sp_pipe:
  LDA PLOPR
  BEQ spj2
  JMP sp_mf
spj2:
  LDA PLWDC
  BNE sp_pok
sp_mcn:
  LDA #$7C
  STA PLOPR
  LDA #<t_mcn
  LDX #>t_mcn
  JMP plerrop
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
  LDA #<t_two
  LDX #>t_two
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
  LDA #<t_tmr
  LDX #>t_tmr
  JMP plerr
sp_pset:
  LDA PLPTH
  CMP #$FE
  BCC sp_pfit
  LDA #<t_lng
  LDX #>t_lng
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
  JSR decode
  STA PLTAB,Y
  INX
  INY
  BNE sp_pc
sp_pl:
  LDA #<t_lng
  LDX #>t_lng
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
  LDA #<t_mc
  LDX #>t_mc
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
  LDA #<t_mis
  LDX #>t_mis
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
  LDY #$FC
pgzero:           ; the same for page Y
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
  ORA PLAPP       ; $10: append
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
  PHA
  JSR plkill
  PLA
  JMP ioerr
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
  LDX #0
  LDY #QMETAH
  JMP mmrun

; Empty the queue.
qdrop:
  LDA #0
  STA QHEAD
  STA QCNT
  JMP qput

; A nonzero exit status is kept for $?, ends the queue and is cleared. The kept
; one gets its 0 when a command starts, so an empty line does not change it.
qexit:
  LDA EXITST
  BEQ qx_ret
  STA status
  LDA #0
  STA EXITST
  JSR outer       ; a build that fails is a command that does
  LDA qrest       ; its || may follow
  BNE qx_ret
  JMP qdrop
qx_ret:
  RTS

; The build has ended: go on with the queue that waited for it.
outer:
  LDA inner
  BEQ ou_rts
  LDA outq
  STA QHEAD
  LDA outq+1
  STA QCNT
  LDA outrest
  STA qrest
  LDA #0
  STA inner
  JMP qput
ou_rts:
  RTS

; Decode ARGBUF for a program, but not the spaces inside its arguments.
unarg:
  LDY #0
ua_ch:
  LDA ARGBUF,Y
  BEQ ua_rts
  CMP #ARGSP
  BEQ ua_next
  JSR decode
  STA ARGBUF,Y
ua_next:
  INY
  BNE ua_ch
ua_rts:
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

; Replace each $NAME of the line by its value (ADR 0145), and the special
; parameters (ADR 0152). The new line is built
; and copied back as for wildcards.
vexp:
  LDY #0
ve_any:
  LDA LINE,Y
  BEQ ve_rts
  CMP #$24
  BEQ ve_some
  CMP #QDOLLAR
  BEQ ve_some
  INY
  BNE ve_any
ve_rts:
  RTS
ve_some:
  JSR vfetch
  LDX #0
  STX GOUT
ve_loop:
  LDA LINE,X
  BNE ve_char
  JMP gl_done
ve_char:
  INX
  LDY #0
  CMP #QDOLLAR
  BNE ve_flag
  LDY #$80
  LDA #$24
ve_flag:
  STY ENCF
  CMP #$24
  BNE ve_put
  JSR vspec
  BCS ve_loop
  LDA LINE,X
  JSR vfirst
  LDA #$24
  BCC ve_put
  STX VNAME
  LDY #0
ve_find:
  LDA IOBUF,Y
  BEQ ve_skip
  JSR vmatch
  BCC ve_find
ve_val:
  INY
  LDA IOBUF,Y
  BEQ ve_skip
  STY TEMPB
  JSR gl_put
  LDY TEMPB
  BNE ve_val
ve_skip:
  LDX VNAME
  JSR vend
  JMP ve_loop
ve_put:
  JSR gl_put
  JMP ve_loop

; Carry set when A can be in a name, or for vfirst, start one.
vfirst:
  CMP #$41
  BCC vc_rts
vchar:
  CMP #$5F
  BEQ vc_rts      ; carry is set
  CMP #$30
  BCC vc_rts
  CMP #$3A
  BCC vc_yes
  AND #$DF
  CMP #$41
  BCC vc_rts
  CMP #$5B
  BCC vc_yes
  CLC
vc_rts:
  RTS
vc_yes:
  SEC
  RTS

; X = the end of the name at LINE,X.
vend:
  LDA LINE,X
  JSR vchar
  BCC vc_rts
  INX
  BNE vend

; Does the variable at IOBUF,Y have the name at VNAME? Carry set and Y at its =,
; or carry clear and Y at the next one.
vmatch:
  LDX VNAME
vm_1:
  LDA IOBUF,Y
  CMP #$3D
  BEQ vm_eq
  CMP LINE,X
  BNE vnext
  INX
  INY
  BNE vm_1
vm_eq:
  LDA LINE,X
  JSR vchar
  BCS vnext
  SEC
  RTS
vnext:
  LDA IOBUF,Y
  INY
  CMP #0
  BNE vnext
  CLC
  RTS

vfetch:
  LDA #>IOBUF
  LDX #0
  JSR mmset
  LDA #MMFETCH
vstore:
  LDX #0
  LDY #VARPG
  JMP mmrun

; A line that is only NAME=value sets a variable: carry set. The others are
; copied to NEWLINE, then this one, unless its value is empty.
vset:
  LDX #$FF
vs_sp:
  INX
  LDA LINE,X
  CMP #$20
  BEQ vs_sp
  STX VNAME
  JSR vfirst
  BCC vc_rts
  JSR vend
  LDA LINE,X
  CMP #$3D
  CLC
  BNE vc_rts
  STX TEMPB       ; the =
vs_val:
  INX
  LDA LINE,X
  BEQ vs_yes
  CMP #$20
  BNE vs_val
  STX TEMPA
vs_tail:
  INX             ; only spaces may follow the value
  LDA LINE,X
  BEQ vs_cut
  CMP #$20
  BEQ vs_tail
  CLC
  RTS
vs_cut:
  LDX TEMPA
  STA LINE,X
vs_yes:
  JSR vfetch
  LDX #0
  STX status
  STX GOUT
  LDY #0
vs_loop:
  LDA IOBUF,Y
  BEQ vs_add
  STY TEMPA
  JSR vmatch
  BCC vs_keep
  JSR vnext
  JMP vs_loop
vs_keep:
  LDY TEMPA
  LDX GOUT
vs_copy:
  LDA IOBUF,Y
  STA NEWLINE,X
  INX
  INY
  CMP #0
  BNE vs_copy
  STX GOUT
  BEQ vs_loop
vs_add:
  LDX GOUT
  LDY TEMPB
  LDA LINE+1,Y
  BEQ vs_end
  LDY VNAME
vs_a1:
  LDA LINE,Y
  STA NEWLINE,X
  INX
  CPX #255
  BCS vs_full
  INY
  CMP #0
  BNE vs_a1
vs_end:
  LDA #0
  STA NEWLINE,X
  LDA #>NEWLINE
  LDX #0
  JSR mmset
  LDA #MMSTASH
  JSR vstore
  SEC
  RTS
vs_full:
  LDA #1
  STA EXITST
  LDA #<m_vars
  LDX #>m_vars
  JSR puts
  JSR crout
  SEC
  RTS
m_vars:
  .text "no room for variables"
  .byte 0
m_long:
  .text "line too long"
  .byte 0

; SHERRT (ADR 0153): A = an error code. Returns the address of its text,
; NUL-terminated, in A (low) and X (high). An unknown code is "I/O error".
; Clobbers Y. Programs call it, so its texts stay with it in the first part; the
; messages that only the shell prints are in the second.
errtext:
  LDY #0
et_find:
  LDX etcode,Y
  BEQ et_got
  CMP etcode,Y
  BEQ et_got
  INY
  BNE et_find
et_got:
  LDX ethi,Y
  LDA etlo,Y
  RTS
etcode:
  .byte ENOENT, EACCES, EBUSY, EEXIST, ENOTDIR, EISDIR, EMFILE, EMMISS, EMMANY, 0
etlo:
  .byte <t_noent, <t_acces, <t_busy, <t_exist, <t_notdir
  .byte <t_isdir, <t_mfile, <t_miss, <t_many, <t_io
ethi:
  .byte >t_noent, >t_acces, >t_busy, >t_exist, >t_notdir
  .byte >t_isdir, >t_mfile, >t_miss, >t_many, >t_io
t_noent:
  .text "No such file or directory"
  .byte 0
t_acces:
  .text "Permission denied"
  .byte 0
t_busy:
  .text "File is the output"
  .byte 0
t_exist:
  .text "File exists"
  .byte 0
t_notdir:
  .text "Not a directory"
  .byte 0
t_isdir:
  .text "Is a directory"
  .byte 0
t_mfile:
  .text "Too many open files"
  .byte 0
t_miss:
  .text "missing operand"
  .byte 0
t_many:
  .text "too many operands"
  .byte 0
t_io:
  .text "I/O error"
  .byte 0

; SHCOLS (ADR 0127, ADR 0153): print the names in the slots of bank 1 (see SYSSLOT) in
; equal columns, in order down each. In: $50 = how many (1-255), $51 = length
; of the longest (1-38). As many columns as fit 79 characters, two spaces
; between them: 81 / ($51 + 2). A row of 80 would leave a blank row after its
; new line. Each name passes through $0400. PRINT and
; COUT are called at their entries, where the host copies output. Clobbers A, X, Y, $00-$09,
; $0E/$0F, $51-$55.
columns:
  INC $51
  INC $51         ; width of a column
  LDX #0
  LDA #81
  SEC
col_n:
  INX
  SBC $51
  BCS col_n
  DEX
  STX $55         ; columns
  LDX #0
  LDA $50
col_r:
  INX
  SEC
  SBC $55
  BEQ col_rok
  BCS col_r
col_rok:
  STX $52         ; rows
  LDA #0
  STA $53
col_row:
  LDA #0
  STA $55         ; where the column starts
  LDA $53
col_cell:
  STA $54         ; the name's number
  JSR SYSSLOT
  LDA #1
  STA MMCMD
  LDA #0
  STA $0E
  LDA #4
  STA $0F
  JSR KPRINT
  CLC
  LDA $54
  ADC $52
  BCS col_eol
  CMP $50
  BCS col_eol
  STA $54
  LDA $55
  ADC $51
  STA $55
col_pad:
  LDA #$20
  JSR COUT
  LDA CURCOL
  CMP $55
  BCC col_pad
  LDA $54
  BCS col_cell
col_eol:
  LDA #$0D
  JSR COUT
  INC $53
  LDA $53
  CMP $52
  BCC col_row
  RTS

; A = the code of a character that quotes protect, or the character of a code.
; Others stay. Both keep X and Y.
encode:
  STX KEEPX
  LDX #QCODES
en_find:
  CMP qtab,X
  BEQ en_code
  DEX
  BNE en_find
  BEQ en_end
en_code:
  TXA
en_end:
  LDX KEEPX
  RTS
decode:
  CMP #QCODES+1
  BCS de_rts
  STX KEEPX
  TAX
  LDA qtab,X
  LDX KEEPX
de_rts:
  RTS
qtab:
  .byte 0, $20, $24, $2A, $3F, $3C, $3E, $7C, $3B, $26, $27, $22 ; the space is ARGSP

zerob:
  .byte 0
status:
  .byte 0         ; $?: the exit status of the last command
queued:
  .byte 0         ; not 0 while a line from the queue runs
built:
  .byte 0         ; programs built since the prompt or the script went on
qrest:
  .byte 0         ; not 0 while there is more of that line
inner:
  .byte 0         ; 1 while a build runs, with a queue of its own (ADR 0189)
outq:
  .byte 0, 0      ; QHEAD, QCNT and qrest of the queue that waits for it
outrest:
  .byte 0
before:
  .byte 0         ; $? when the command began

; ---------------------------------------------------------------------------
; The second part (ADR 0144): wildcards, completion and scripts. A program may overwrite
; it. It must end below $D000.
; ---------------------------------------------------------------------------
* = $C800

; Keep the last word of the command for $_, unless it comes from the queue.
lastword:
  LDA queued
  BNE lw_rts
  LDX WORDN
  LDA WORDSM1,X
  LDX #>LINE
  LDY #WORDPG

; Stash the 256 bytes at A (lo) / X (hi) as page Y of bank 1.
pgput:
  PHA
  TXA
  LDX #0
  JSR mmset
  PLA
  STA MMMAIN
  LDA #MMSTASH
pg_run:
  LDX #0
  JMP mmrun
lw_rts:
  RTS

; ARGBUF := page Y of bank 1.
pgget:
  LDA #>ARGBUF
pg_to:            ; main page A := page Y
  LDX #0
  JSR mmset
  LDA #MMFETCH
  BNE pg_run

; ARGBUF := the name and the arguments of the running script, or sh.
sargs:
  JSR scget
  LDA SDEP
  BEQ sa_none
  CLC
  ADC #WORDPG
  TAY
  BNE pgget
sa_none:
  LDX #2
sa_1:
  LDA s_sh,X
  STA ARGBUF,X
  DEX
  BPL sa_1
  RTS

; Add the value of the special parameter whose character is at LINE,X (ADR
; 0152): carry set and X after it. Carry clear and X as it was when it is none.
vspec:
  STX VNAME
  LDA LINE,X
  JSR decode      ; in quotes ? and * are codes
  CMP #$5F        ; _, unless a longer name starts with it
  BNE vp_stat
  LDA LINE+1,X
  JSR vchar
  BCS vp_no
  LDY #WORDPG
  JSR pgget
  LDA #0
  BEQ vp_one
vp_stat:
  CMP #$3F        ; ?
  BNE vp_job
  LDA status
  JSR vnum
  JMP vp_yes
vp_job:
  CMP #$21        ; !: there are no background jobs
  BEQ vp_yes
  CMP #$2A        ; * and @
  BEQ vp_all
  CMP #$40
  BEQ vp_all
  CMP #$23        ; #
  BNE vp_digit
  JSR sargs
  LDA #$FF        ; copies none, but counts
  JSR vp_words
  LDX VCOUNT
  DEX
  TXA
  JSR vnum
  JMP vp_yes
vp_all:
  JSR sargs
  LDA #$FF
  STA VTO
  LDA #1
  STA VFROM
  JSR vwords
  JMP vp_yes
vp_digit:
  CMP #$30
  BCC vp_no
  CMP #$3A
  BCS vp_no
  AND #$0F
  PHA
  JSR sargs
  PLA
vp_one:
  JSR vp_words
vp_yes:
  LDX VNAME
  INX
  SEC
  RTS
vp_no:
  LDX VNAME
  CLC
  RTS

; Add the words VFROM to VTO of ARGBUF, counted from 0, with a space between.
; VCOUNT = how many ARGBUF has. vp_words adds only word A.
vp_words:
  STA VFROM
  STA VTO
vwords:
  LDX #0
  STX VCOUNT
vw_skip:
  LDA ARGBUF,X
  BEQ vw_rts
  INX
  CMP #$20
  BEQ vw_skip
  DEX
  LDA VCOUNT
  CMP VFROM
  BEQ vw_copy
  BCC vw_pass
  CMP VTO
  BEQ vw_space
  BCS vw_pass
vw_space:
  LDY VNAME       ; "$*" is one word, "$@" is not
  LDA LINE,Y
  CMP #$40
  BNE vw_join
  LDA #$20
  JSR gl_raw
  JMP vw_copy
vw_join:
  LDA #$20
  JSR gl_put
vw_copy:
  LDA ARGBUF,X
  BEQ vw_next
  CMP #$20
  BEQ vw_next
  JSR gl_put
  INX
  BNE vw_copy
vw_pass:
  LDA ARGBUF,X
  BEQ vw_next
  CMP #$20
  BEQ vw_next
  INX
  BNE vw_pass
vw_next:
  INC VCOUNT
  BNE vw_skip
vw_rts:
  RTS

; Add A in decimal.
vnum:
  LDX #2
  STX VTO         ; bit 7: a digit was added, so zeros count
vn_digit:
  LDY #$30
vn_sub:
  CMP s_tens,X
  BCC vn_put
  SBC s_tens,X
  INY
  BNE vn_sub
vn_put:
  PHA
  TYA
  CPX #0
  BEQ vn_yes
  CMP #$30
  BNE vn_yes
  BIT VTO
  BPL vn_no
vn_yes:
  LDY #$80
  STY VTO
  JSR gl_put
vn_no:
  PLA
  DEX
  BPL vn_digit
  RTS
s_tens:
  .byte 1, 10, 100
s_sh:
  .text "sh"
  .byte 0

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

; Next entry of the directory INFD: A = its name's length, 0 and Z at the end.
ls_read:
  LDA INFD
  STA FD
  JSR sys_rdir
  LDA #0
  BCS lr_rts
  LDA COUNT
lr_rts:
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
  STY ENCF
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
  LDA #<t_wild
  LDX #>t_wild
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
  BIT ENCF
  BPL gl_raw
  JSR encode
gl_raw:
  LDY GOUT
  CPY #254
  BCS gl_full
  STA NEWLINE,Y
  INC GOUT
  RTS
gl_full:
  LDA #<t_args
  LDX #>t_args
  JSR plerr
  JMP pr_bad      ; the prompt resets the stack and closes the directory

; Add every match of the word at GSTART. Carry set when there was one.
gl_list:
  LDA GOUT
  PHA
  LDY #0          ; the directory, or .
  LDX GSTART
gl_dir:
  CPX GPAT
  BEQ gl_dot
  LDA LINE,X
  JSR decode
  STA CWDBUF,Y
  INX
  INY
  BNE gl_dir
gl_dot:
  TYA
  BNE gl_open
  LDA #$2E
  STA CWDBUF,Y
  INY
gl_open:
  LDA #0
  STA CWDBUF,Y
  STA PATHPTR
  LDA #>CWDBUF
  STA PATHPTR+1
  JSR openr
  BCS gl_ldone
  BIT DFLAG
  BPL gl_lend
gl_read:
  LDA #0
  STA ENCF
  JSR ls_read
  BEQ gl_lend
  JSR gl_match
  BCC gl_read
  LDA GPAT
  JSR gl_word1
  LDA #$80
  STA ENCF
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
; it does. A name with a control character, and a hidden one unless the pattern
; starts with a dot, never do.
gl_match:
  LDX #0
gm_sp:
  LDA IOBUF,X
  BEQ gm_ok
  CMP #$20
  BCC gm_no
  INX
  BNE gm_sp
gm_ok:
  LDX GPAT
  LDA IOBUF
  CMP #$2E
  BNE gm_go
  CMP LINE,X
  BNE gm_no
; Match it: * is any run of characters, ? is one.
gm_go:
  LDY #0
  STY GSTAR
gm_next:
  CPX GEND
  BEQ gm_pend
  LDA LINE,X
  CMP #$2A
  BEQ gm_star
  LDA IOBUF,Y
  BEQ gm_no       ; the name ended first
  LDA LINE,X
  CMP #$3F
  BEQ gm_both
  JSR decode
  CMP IOBUF,Y
  BNE gm_back
gm_both:
  INX
  INY
  BNE gm_next
gm_star:
  INX
  STX GSTAR
  STY GNAME
  BNE gm_next
gm_pend:
  LDA IOBUF,Y
  BEQ gm_yes
gm_back:
  LDX GSTAR       ; let the last * take one more character
  BEQ gm_no
  LDY GNAME
  INY
  STY GNAME
  BNE gm_next
gm_yes:
  SEC
  RTS
gm_no:
  CLC
  RTS

; The command at PATHPTR cannot start: A = the error, whose text is in IOBUF
; when the number does not say it all (ADR 0154).
d_fail:
  CMP #EBUILD
  BNE df_text
  LDA #1
  JSR part3in
  BCS df_go
  JSR perr
  JMP prompt
df_go:
  JSR echoq
  JMP pr_cmd
df_text:
  PHA
  LDX #126        ; it cannot be loaded
  CMP #ENOENT
  BNE df_name
  INX             ; it does not exist
df_name:
  STX EXITST
  JSR name0
  LDY #0
df_path:
  LDA (PATHPTR),Y ; a name without a slash is a command
  BEQ df_cmd
  INY
  CMP #$2F
  BNE df_path
df_why:
  PLA
  JSR why
  JMP prompt
df_cmd:
  LDA IOBUF
  BNE df_why
  LDA #<t_cnf
  LDX #>t_cnf
  JSR puts
  JMP prompt

; The same for mon.
mo_fail:
  PHA
  LDA #1
  STA EXITST
  JSR name0
  JSR putpath
  JSR sep
  PLA

; Print the text in IOBUF, or the one for error A when it is empty.
why:
  LDX IOBUF
  BNE wh_io
  JMP errmsg
wh_io:
  JMP putio

; Add ": " and the text for error A to the path in IOBUF, and set carry.
ioerr:
  JSR errtext
  STA PRLO
  STX PRHI
  LDX #0
ie_end:
  LDA IOBUF,X
  BEQ ie_sep
  INX
  BNE ie_end
ie_sep:
  LDA #$3A
  STA IOBUF,X
  LDA #$20
  STA IOBUF+1,X
  LDY #0
ie_copy:
  LDA (PRLO),Y
  STA IOBUF+2,X
  BEQ ie_done
  INX
  INY
  BNE ie_copy
ie_done:
  SEC
  RTS

no_arg:
  LDA #EMMISS
opmsg:
  PHA
  JSR name0
  PLA
  JMP fl_msg

; sh file [args]: run its lines (ADR 0145). It is opened again for each one, so
; its path is kept from the root.
b_sh:
  LDA WORDN
  CMP #2
  BCC no_arg
  LDX #1
  JSR setpath
  JSR openr
  BCS sh_fail
  JSR ls_close
  LDA #EISDIR
  BIT DFLAG
  BMI sh_fail
  JSR scget
  LDA SDEP
  CMP #SCRMAX
  LDA #EMFILE
  BCS sh_fail
  JSR sys_getcwd
  LDX #SCRPATH
  LDY #0
  TYA
  STA NEWLINE
  STA NEWLINE+1
  STA NEWLINE+2
  LDA (PATHPTR),Y
  CMP #$2F
  BEQ sh_p1
sh_cwd:
  LDA CWDBUF,Y
  BEQ sh_sl
  STA NEWLINE,X
  INY
  INX
  CPX #126
  BCC sh_cwd
sh_long:
  LDA #ERRIO
sh_fail:
  JMP fail
sh_sl:
  LDA #$2F
  CMP NEWM1,X
  BEQ sh_path
  STA NEWLINE,X
  INX
sh_path:
  LDY #0
sh_p1:
  LDA (PATHPTR),Y
  STA NEWLINE,X
  BEQ sh_put
  INY
  INX
  BPL sh_p1
  BMI sh_long
sh_put:
  INC SDEP
  JSR scput
  JSR rs_level    ; nothing is left of a line
  JSR pgzero
  LDA SDEP        ; its name and arguments, for $0 to $9
  CLC
  ADC #WORDPG
  TAY
  LDA WORDS+1
  LDX #>ARGBUF
  JSR pgput
  LDA #MMSTASH

; Stash or fetch the record of the running script.
screc:
  LDX SDEP
  DEX
  LDY #SCRPG
  JMP rec

; SDEP and BDEP wait in bank 1.
scdrop:
  LDA #0
  STA SDEP
  STA BDEP
scput:
  LDA #MMSTASH
  BEQ sc_go
scget:
  LDA #MMFETCH
sc_go:
  LDX #SDEP
  STX MMMAIN
  LDX #0
  STX MMMAIN+1
  STX PLLEN+1
  INX
  INX
  STX PLLEN
  LDX #SDEPLO
  LDY #QMETAH
  JMP mmrun

; What is left of the line at the prompt or in the script, or the next line of
; the running script: carry set and LINE, SHLEN hold it. Carry
; clear when none is running.
scnext:
  JSR rest
  BCC sn_line
  JMP pr_seg
sn_line:
  LDA SDEP
  BNE sn_go
  JMP ended
sn_go:
  LDA #MMFETCH
  JSR screc
  LDA #SCRPATH
  STA PATHPTR
  LDA #>NEWLINE
  STA PATHPTR+1
  JSR openr
  BCS sn_err
  LDA FD
  STA FILEHND
  LDX #2
sn_pos:
  LDA NEWLINE,X
  STA FILESIZ,X
  DEX
  BPL sn_pos
  LDA #FSEEK
  STA FILECMD
  JSR sys_read
  BCS sn_err
  JSR ls_close
  LDA COUNT
  ORA COUNTH
  BNE sn_some
  JSR ended
  DEC SDEP        ; its end: go on with the one that ran it
  JSR scput
  JMP scnext
sn_some:
  LDY #0
sn_copy:
  CPY COUNT
  BNE sn_ch
  LDA COUNTH      ; 256 bytes have a low byte of 0
  BEQ sn_last
sn_ch:
  LDA IOBUF,Y
  CMP #$0A
  BEQ sn_lf
  CMP #$20
  BCS sn_st
  LDA #$20
sn_st:
  STA LINE,Y
  INY
  CPY #255
  BNE sn_copy
  JSR scdrop
  LDA #1
  STA EXITST
  LDA #<m_long
  LDX #>m_long
  JSR puts
  JSR crout
  JMP sn_end
sn_err:
  PHA
  JSR scdrop
  JSR putpath
  JSR sep
  PLA
  JSR fl_msg
sn_end:
  JSR qexit       ; the prompt follows without its check of the status
  CLC
  RTS
sn_last:
  STY SHLEN
  BNE sn_step
sn_lf:
  STY SHLEN
  INY
sn_step:
  TYA
  CLC
  ADC NEWLINE
  STA NEWLINE
  BCC sn_put
  INC NEWLINE+1
  BNE sn_put
  INC NEWLINE+2
sn_put:
  LDA #MMSTASH
  JSR screc
  SEC
  RTS

; Hand the oldest queued line to the shell as if typed: LINE and COUNT hold
; it and DFLAG is $80, so the shell echoes it and checks it for < > and |.
; With nothing queued COUNT is 0, but at the end of a build it is the command that
; waited for that. DFLAG is $81 for this and for the lines of the build.
qpop:
  LDA #0
  STA COUNT
  STA COUNT+1
  LDA inner
  BEQ qp_flag
  ORA #$80
qp_flag:
  STA DFLAG
  JSR qget
  LDA QCNT
  BNE qp_line
  LDA inner
  BEQ qp_end
  JSR outer
  LDA before
  STA status
  LDA #>LINE
  LDY #SEGPG
  JSR pg_to
  JMP qp_size
qp_line:
  LDA #$80
  ORA DFLAG
  STA DFLAG
  LDA QHEAD
  JSR qoff
  LDA #>LINE
  LDX #QSIZE
  JSR mmset
  LDA #MMFETCH
  LDX QOFFL
  LDY QOFFH
  JSR mmrun
  LDA QHEAD
  CLC
  ADC #1
  AND #QMASK
  STA QHEAD
  DEC QCNT
  JSR qput
qp_size:
  LDY #$FF
qp_len:
  INY
  LDA LINE,Y
  BNE qp_len
  STY COUNT
qp_end:
  RTS

; Take the quotes of LINE away and its first command, or see whether the command
; in LINE runs, or whether a block is open at the end. All of that is in the fourth
; part, which is here for so long only.
quote:
  JSR scget
  LDA #0
  JSR in4
  JMP segment
ended:
  LDA #2
  BNE in4
block:
  LDA #1
in4:
  PHA
  LDA #MMSTASH
  LDY #PARTSV
  JSR part4
  LDA #MMFETCH
  LDY #PART4AT
  JSR part4
  PLA
  JSR part4in
  PHP
  LDA #MMFETCH
  LDY #PARTSV
  JSR part4
  PLP
  RTS

; LINE := its text from Y on, without spaces before it. Y = SHLEN = its length.
strip:
  TYA
  TAX
st_sp:
  LDA LINE,X
  INX
  CMP #$20
  BEQ st_sp
  DEX
  LDY #0
st_1:
  LDA LINE,X
  STA LINE,Y
  BEQ st_end
  INX
  INY
  BNE st_1
st_end:
  STY SHLEN
  RTS

; What is left of the line: carry set when LINE has a command of it to run.
rest:
  JSR scget
  JSR rs_page
  LDA #>NEWLINE
  JSR pg_to
  LDA NEWLINE
  BNE segment
  CLC
  RTS

; Y = the page of bank 1 for it.
rs_page:
  LDA queued
  BEQ rs_level
  LDA #RESTQ
  BNE rs_y
rs_level:
  LDA SDEP
rs_y:
  CLC
  ADC #RESTPG
  TAY
  RTS

; NEWLINE is an operator and the text after it. LINE := the first command that
; the last status lets run, and what follows it is kept. Carry clear when none
; does.
segment:
  LDX #0
  STX TEMPB       ; words so far
  LDY #1
sg_sp:
  LDA NEWLINE,Y
  BEQ sg_all
  CMP #$20
  BNE sg_word
sg_put:
  STA LINE,X
  INX
  INY
  BNE sg_sp
sg_word:
  JSR listop
  BNE sg_op
  INC TEMPB
sg_ch:
  LDA NEWLINE,Y
  BEQ sg_all
  CMP #$20
  BEQ sg_put
  STA LINE,X
  INX
  INY
  BNE sg_ch
sg_all:
sg_op:
  STA PLOPR       ; 0 after the last command
sg_trim:
  CPX #0          ; without the spaces at its end
  BEQ sg_cut
  LDA LINEM1,X
  CMP #$20
  BNE sg_cut
  DEX
  BCS sg_trim
sg_cut:
  LDA #0
  STA LINE,X
  STX SHLEN
  LDA PLOPR
  BEQ sg_if
  LDX TEMPB
  BEQ sg_none
  INY
  CMP #$3B
  BEQ sg_move
  INY
  TYA             ; && and || need a command after them
  TAX
sg_look:
  LDA NEWLINE,X
  BEQ sg_none
  INX
  CMP #$20
  BEQ sg_look
sg_move:
  LDX #1
sg_mv:
  LDA NEWLINE,Y
  STA NEWLINE,X
  BEQ sg_if
  INX
  INY
  BNE sg_mv
sg_if:
  LDX NEWLINE
  LDA PLOPR
  STA NEWLINE
  LDA status
  CPX #$3B
  BEQ sg_run
  CPX #$26
  BEQ sg_and
  CMP #0
  BNE sg_run
  BEQ sg_not
sg_and:
  CMP #0
  BEQ sg_run
sg_not:
  LDA NEWLINE
  BEQ sg_end
  JMP segment
sg_end:
  CLC
  BCC sg_keep
sg_run:
  SEC
sg_keep:
  PHP
  LDA queued
  LSR A
  BCS sg_in       ; a line of a build is one command
  LDX status
  STX before
  TAX
  BEQ sg_page
  LDA NEWLINE
  STA qrest
sg_page:
  JSR rs_page
  LDA #<NEWLINE
  LDX #>NEWLINE
  JSR pgput
sg_in:
  PLP
  RTS
sg_none:
  LDA #0
  STA NEWLINE
  JSR sg_keep
  LDA #<t_mcn
  LDX #>t_mcn
  JSR plerrop
  LDA PLOPR
  CMP #$3B
  BEQ sg_bad
  STA IOBUF+1,Y
  LDA #0
  STA IOBUF+2,Y
sg_bad:
  JMP pr_bad

; A = ; & or | when the word at NEWLINE,Y is ; && or ||, else 0.
listop:
  LDA NEWLINE,Y
  CMP #$3B
  BEQ lo_one
  CMP #$26
  BEQ lo_two
  CMP #$7C
  BNE lo_no
lo_two:
  CMP NEWLINE+1,Y
  BNE lo_no
  LDA NEWLINE+2,Y
  JMP lo_end
lo_one:
  LDA NEWLINE+1,Y
lo_end:
  BEQ lo_yes
  CMP #$20
  BNE lo_no
lo_yes:
  LDA NEWLINE,Y
  RTS
lo_no:
  LDA #0
  RTS

; Keep the last word, then decode LINE. ARGBUF keeps the codes.
unquote:
  JSR lastword
  LDY SHLEN
uq_ch:
  LDA LINE,Y
  JSR decode
  STA LINE,Y
  DEY
  CPY #$FF
  BNE uq_ch
  RTS

stash34:
  LDA #MMSTASH
  LDY #PART4AT
  JSR part4
  LDA #MMSTASH
  LDY #PART3AT
  BNE part3

; Tab (A = 0), or the start of a build (A = 1): put the third part in place of
; what a program left there, and back. Keeps the carry.
tab:
  LDA #0
part3in:
  PHA
  LDA #MMSTASH
  LDY #PARTSV
  JSR part3
  LDA #MMFETCH
  LDY #PART3AT
  JSR part3
  PLA
  JSR part3at
  PHP
  LDA #MMFETCH
  LDY #PARTSV
  JSR part3
  PLP
  RTS
part3:
  PHA
  LDA #>PART3
  LDX #0
  JSR mmset
  LDA #PART3PG
pt_go:
  STA PLLEN+1
  PLA
  JMP pg_run
part4:
  PHA
  LDA #>PART4
  LDX #0
  JSR mmset
  LDA #PART4PG
  BNE pt_go

; Messages that only the shell prints (ADR 0153), all while no program runs.
t_mfa:
  .text "missing file after "
  .byte 0
t_mcn:
  .text "missing command near "
  .byte 0
t_mc:
  .text "missing command"
  .byte 0
t_tmr:
  .text "too many redirects"
  .byte 0
t_mis:
  .text "misplaced redirect"
  .byte 0
t_two:
  .text "too many commands"
  .byte 0
t_lng:
  .text "redirect paths too long"
  .byte 0
t_args:
  .text "too many arguments"
  .byte 0
t_quote:
  .text "missing "
  .byte 0
t_wild:
  .text "misplaced wildcard"
  .byte 0
t_cnf:
  .text "command not found"
  .byte $0D, 0
