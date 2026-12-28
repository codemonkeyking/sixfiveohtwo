; vi — a small vi-style editor, run from the OS shell as `vi path`
; (ADR 0059, ADR 0065). Loads at $0A00 as /bin/vi. The shell passes the
; argument text at ARGPTR; vi returns to the shell with RTS.
;
; Text lives in aux bank 3 (hires page 2, ADR 0067) through RAMRD/RAMWRT
; with BANKSEL $03: CPU $2000-$9FFF is a gap buffer. Bytes before the
; cursor sit at $2000..GAPS, bytes after it at GAPE..$A000. Lines are split
; by LF; the buffer holds no trailing LF. Main memory $2000-$9FFF is never
; touched, so vi's own code and data stay below $2000 while the window is
; on. Each screen row is built in ROWG/ROWC and stashed into the text bank
; with the memory manager; vi puts BANKSEL back on the way out.
;
; Files open and save through the OS syscalls (include/os.asm) in
; 256-byte blocks through IOBUF. CR before LF is dropped on open, one
; trailing LF is removed, and :w ends the file in LF. SYSSCREEN puts the
; terminal in full screen while vi runs.
; Zero page $60-$8F belongs to vi while it runs. The upper half of aux bank 3
; keeps the text from before the last change, for u (ADR 0146).
; d, c and y take any motion, and . feeds the noted keys of the last change
; back (ADR 0155). A click places the cursor and the wheel scrolls (ADR 0188).

.include "../../include/kernal.asm"
.include "../../include/os.asm"

LINEBUF  = $0200
LINELEN  = $3B
EDCOLOR  = $70 ; light gray on black; the cursor swaps the nibbles
YANK     = $0300
YANKEND  = $02FF ; YANK - 1, for the last byte at YANKEND,X
PATH     = $0700 ; path buffer (OS RAM, ADR 0067)
STROW    = $0B30 ; text bank offset of status row 23
ROWG     = $1F00 ; one row of glyphs, built before the stash
ROWC     = $1F50 ; that row's colors
ROWOFF   = $8E ; text bank glyph offset of the row being built
SAVEB    = $5F ; BANKSEL at entry
COLOFF   = $0780 ; colors sit this far after glyphs
BUFLO    = $20 ; buffer start page
BUFHI    = $A0 ; buffer end page (exclusive)
MAXHI    = $80 ; largest file: $8000 bytes
PATHMAX  = 127
REC      = $0500 ; keys of this command and of the one that . repeats, 254 at
DOT      = $0600 ;   most each, in the shell's buffers for paths and arguments
RECM1    = $04FF ; REC - 1 and DOT - 1
DOTM1    = $05FF
PAT      = $0280 ; text of the last search, 78 characters at most
MMDST    = $0889
MMFETCH  = 1
MMMOVE   = 3
SAVEHI   = $80 ; the copy for u is this many pages up in bank 3
CHCR     = $0D
CHLF     = $0A
CHSP     = $20

GAPS     = $60
GAPE     = $62
PTRA     = $64
PTRB     = $66
LINE     = $68
TOPL     = $6A
LEFTC    = $6C
COLN     = $6D
MODE     = $6E
DIRTY    = $6F
NEWF     = $70
OPC      = $71 ; d, c or y while its motion runs
YLEN     = $72
YSET     = $73
MSGP     = $74
QUITF    = $76
TMPA     = $77
TMPB     = $78
ROWN     = $79
CNTR     = $7A
COLP     = $7C
SAVEI    = $7E
SCOL     = $80
NUMV     = $81
DIGF     = $83
CURX     = $84
CURY     = $85
EDKEY      = $86
JMPV     = $87
WCLS     = $89
VCOUNT   = $8A
REPT     = $8C
LCOUNT   = $8D
HI       = $81 ; end of an operator's text (NUMV is free then)
NONCE    = 11 ; keys: the motions that take their count themselves,
NMOT     = 24 ;   the other motions, which repeat,
NREP     = 27 ;   and more that repeat

* = $0A00
vi:
  LDA BANKSEL
  STA SAVEB
  LDY #0
vi_skip:
  LDA (ARGPTR),Y
  CMP #CHSP
  BNE vi_path
  INY
  BNE vi_skip
vi_path:
  LDX #0
vi_copy:
  LDA (ARGPTR),Y
  BEQ vi_pathz
  CMP #CHSP
  BEQ vi_pathz
  CMP #ARGSP      ; a space in quotes
  BNE vi_char
  LDA #CHSP
vi_char:
  STA PATH,X
  INY
  INX
  CPX #PATHMAX
  BNE vi_copy
vi_pathz:
  LDA #0
  STA PATH,X
  CPX #0
  BNE vi_start
  LDA #<s_usage
  LDX #>s_usage
  JMP cputs
vi_start:
  LDA #3
  STA BANKSEL
  LDA #0
  STA RAMRDO
  STA RAMWRO
  LDX #$2F
ed_zero:
  STA $60,X
  DEX
  BPL ed_zero
  LDA #BUFLO
  STA GAPS+1
  LDA #BUFHI
  STA GAPE+1
  JSR setpath
  LDA #OMREAD
  STA OMODE
  JSR SYSOPEN
  BCC vi_opened
  CMP #ENOENT
  BNE vi_fail
  INC NEWF
  JMP vi_full
vi_opened:
  LDA #EISDIR
  BIT DFLAG
  BMI vi_shut
  LDA SIZE+2
  BNE vi_big
  LDA SIZE+1
  CMP #MAXHI
  BCC vi_load
  BNE vi_big
  LDA SIZE
  BEQ vi_load
vi_big:
  JSR SYSCLOSE
  JSR vi_name
  LDA #<s_big
  LDX #>s_big
  JSR cputs
  JSR putsize
  LDA #<s_bytes
  LDX #>s_bytes
  JMP vi_quit
vi_shut:
  PHA
  JSR SYSCLOSE
  PLA
vi_fail:
  JSR SHERRT
  PHA
  TXA
  PHA
  JSR vi_name
  PLA
  TAX
  PLA
vi_quit:
  JSR cputs
  LDA #CHCR
  JSR KCOUT
  STA RAMRDF
  STA RAMWRF
  LDA SAVEB
  STA BANKSEL
  RTS

; Read the file block by block into $2000.., dropping CR before LF, then
; move it behind the gap so the cursor starts at line 1.
vi_load:
  LDA #BUFLO
  STA PTRA+1
  LDA #0
  STA TMPB
vi_block:
  JSR SYSREAD
  BCS vi_rdfail
  LDA COUNT
  ORA COUNT+1
  BEQ vi_eof
  LDY #0
vi_byte:
  LDA IOBUF,Y
  JSR putbuf
  INY
  BEQ vi_block
  CPY COUNT
  BNE vi_byte
  LDA COUNT+1
  BNE vi_byte
  JMP vi_block
vi_rdfail:
  PHA
  JSR SYSCLOSE
  PLA
  JMP vi_fail
vi_eof:
  JSR SYSCLOSE
  LDA TMPB
  BEQ vi_trim
  LDA #CHCR
  JSR store
vi_trim:
  LDA PTRA
  BNE vi_tr1
  LDA PTRA+1
  CMP #BUFLO
  BEQ vi_gap
vi_tr1:
  LDA PTRA
  BNE vi_tr2
  DEC PTRA+1
vi_tr2:
  DEC PTRA
  LDY #0
  LDA (PTRA),Y
  CMP #CHLF
  BEQ vi_gap
  INC PTRA
  BNE vi_gap
  INC PTRA+1
vi_gap:
  LDA PTRA
  STA GAPS
  LDA PTRA+1
  STA GAPS+1
vi_home:
  JSR left1
  BCC vi_home
vi_full:
  LDA #1
  STA MOUCTL      ; MOUTYPED, until the shell is back
  JSR SYSSCREEN
ed_loop:
  LDA PLAYN
  BNE ed_key      ; a repeat shows only how it ends
  JSR redraw
ed_key:
  LDA MODE
  BNE ed_get
  STA RLEN        ; a new command
ed_get:
  JSR getk
  STA EDKEY
  LDA #0
  STA MSGP
  STA MSGP+1
  LDA EDKEY
  CMP #MOUKEY
  BNE ed_keys
  JSR mouse
  JMP ed_after
ed_keys:
  LDA MODE
  BEQ ed_norm
  JSR ins_key
  JMP ed_after
ed_norm:
  JSR norm_key
ed_after:
  LDA MODE
  BNE ed_chkq
  JSR clamp
  JSR noted
ed_chkq:
  LDA QUITF
  BEQ ed_loop
  JSR KCLS
  LDA #0
  JSR SYSSCREEN
  STA RAMRDF
  STA RAMWRF
  LDA SAVEB
  STA BANKSEL
  RTS

; ---- gap primitives (each leaves A = the byte involved) ----

left1:
  LDA GAPS
  BNE l1_go
  LDA GAPS+1
  CMP #$20
  BNE l1_go
  SEC
  RTS
l1_go:
  LDA GAPS
  BNE l1_a
  DEC GAPS+1
l1_a:
  DEC GAPS
  LDA GAPE
  BNE l1_b
  DEC GAPE+1
l1_b:
  DEC GAPE
  LDY #0
  LDA (GAPS),Y
  STA (GAPE),Y
  CLC
  RTS

right1:
  JSR peekn
  BCS r1_out
  STA (GAPS),Y
  INC GAPS
  BNE r1_a
  INC GAPS+1
r1_a:
  INC GAPE
  BNE r1_b
  INC GAPE+1
r1_b:
  CLC
r1_out:
  RTS

peekn:
  LDA GAPE
  BNE pn_go
  LDA GAPE+1
  CMP #$A0
  BNE pn_go
  SEC
  RTS
pn_go:
  LDY #0
  LDA (GAPE),Y
  CLC
  RTS

peekp:
  LDA GAPS
  BNE pp_go
  LDA GAPS+1
  CMP #$20
  BNE pp_go
  SEC
  RTS
pp_go:
  LDA GAPS
  SEC
  SBC #1
  STA PTRA
  LDA GAPS+1
  SBC #0
  STA PTRA+1
  LDY #0
  LDA (PTRA),Y
  CLC
  RTS

insa:
  LDX GAPS
  CPX GAPE
  BNE ia_go
  LDX GAPS+1
  CPX GAPE+1
  BNE ia_go
  JSR msg_full
  SEC
  RTS
ia_go:
  JSR usave
  LDY #0
  STA (GAPS),Y
  INC GAPS
  BNE ia_a
  INC GAPS+1
ia_a:
  LDX #1
  STX DIRTY
  CLC
  RTS

deln:
  JSR peekn
  BCS dn_out
  JSR usave
  INC GAPE
  BNE dn_a
  INC GAPE+1
dn_a:
  LDX #1
  STX DIRTY
  CLC
dn_out:
  RTS

delp:
  JSR peekp
  BCS dp_out
  JSR usave
  LDX PTRA
  STX GAPS
  LDX PTRA+1
  STX GAPS+1
  LDX #1
  STX DIRTY
  CLC
dp_out:
  RTS

incline:
  INC LINE
  BNE il_out
  INC LINE+1
il_out:
  RTS

decline:
  LDA LINE
  BNE dl_a
  DEC LINE+1
dl_a:
  DEC LINE
  RTS

; ---- lines ----

; COLN = column of the cursor (255 at most); PTRA = start of its line.
colcalc:
  LDA GAPS
  STA PTRA
  LDA GAPS+1
  STA PTRA+1
  LDA #0
  STA CNTR
  STA CNTR+1
cc_lp:
  LDA PTRA
  BNE cc_chk
  LDA PTRA+1
  CMP #$20
  BEQ cc_done
cc_chk:
  LDA PTRA
  BNE cc_d
  DEC PTRA+1
cc_d:
  DEC PTRA
  LDY #0
  LDA (PTRA),Y
  CMP #$0A
  BEQ cc_lf
  INC CNTR
  BNE cc_lp
  INC CNTR+1
  JMP cc_lp
cc_lf:
  INC PTRA
  BNE cc_done
  INC PTRA+1
cc_done:
  LDA CNTR
  LDX CNTR+1
  BEQ cc_s
  LDA #$FF
cc_s:
  STA COLN
  RTS

line_start:
  JSR peekp
  BCS ls_out
  CMP #$0A
  BEQ ls_out
  JSR left1
  JMP line_start
ls_out:
  RTS

line_end:
  JSR peekn
  BCS le_out
  CMP #$0A
  BEQ le_out
  JSR right1
  JMP line_end
le_out:
  RTS

; Move right up to SCOL columns without leaving the line.
adv_col:
  LDA SCOL
  STA TMPA
ac_lp:
  LDA TMPA
  BEQ ac_out
  JSR peekn
  BCS ac_out
  CMP #$0A
  BEQ ac_out
  JSR right1
  DEC TMPA
  JMP ac_lp
ac_out:
  RTS

down:
  JSR colcalc
  LDA COLN
  STA SCOL
downs:
  LDA GAPE
  STA PTRA
  LDA GAPE+1
  STA PTRA+1
dw_lp:
  LDA PTRA
  BNE dw_c
  LDA PTRA+1
  CMP #$A0
  BNE dw_c
  SEC
  RTS
dw_c:
  LDY #0
  LDA (PTRA),Y
  CMP #$0A
  BEQ dw_yes
  INC PTRA
  BNE dw_lp
  INC PTRA+1
  JMP dw_lp
dw_yes:
  JSR line_end
  JSR right1
  JSR incline
  JSR adv_col
  CLC
  RTS

up:
  JSR colcalc
  LDA COLN
  STA SCOL
ups:
  LDA LINE
  ORA LINE+1
  BNE up_go
  SEC
  RTS
up_go:
  JSR line_start
  JSR left1
  JSR line_start
  JSR decline
  JSR adv_col
  CLC
  RTS

; In normal mode the cursor sits on a character, never past the last one.
clamp:
  JSR peekn
  BCS cl_end
  CMP #$0A
  BNE cl_out
cl_end:
  JSR peekp
  BCS cl_out
  CMP #$0A
  BEQ cl_out
  JSR left1
cl_out:
  RTS

to_start:
  JSR left1
  BCC to_start
  LDA #0
  STA LINE
  STA LINE+1
  RTS

to_end:
  JSR right1
  BCS te_out
  CMP #$0A
  BNE to_end
  JSR incline
  JMP to_end
te_out:
  RTS

; Move to column 0 of line NUMV (0-based) from the cursor line. C=1 when
; the first or last line stopped it short.
goto_line:
  LDA #0
  STA SCOL
  JSR line_start
gl_lp:
  LDA LINE+1
  CMP NUMV+1
  BCC gl_dn
  BNE gl_up
  LDA LINE
  CMP NUMV
  BEQ gl_eq
  BCC gl_dn
gl_up:
  JSR ups
  BCC gl_lp
  RTS
gl_dn:
  JSR downs
  BCC gl_lp
  RTS
gl_eq:
  CLC
  RTS

; NUMV = TOPL + A.
top_plus:
  CLC
  ADC TOPL
  STA NUMV
  LDA TOPL+1
  ADC #0
  STA NUMV+1
  RTS

; Ctrl-F: view and cursor forward 21 lines; short of that, the last line.
k_pgdn:
  LDA #21
  JSR top_plus
  JSR goto_line
  BCS pf_out
  LDA LINE
  STA TOPL
  LDA LINE+1
  STA TOPL+1
pf_out:
  RTS

; Ctrl-B: view back 21 lines, cursor on its bottom row; at the top, line 1.
k_pgup:
  LDA TOPL
  ORA TOPL+1
  BEQ pb_top
  LDA TOPL
  SEC
  SBC #21
  TAX
  LDA TOPL+1
  SBC #0
  BCS pb_set
  LDA #0
  TAX
pb_set:
  STX TOPL
  STA TOPL+1
  LDA #22
  BNE k_hl
pb_top:
  STA NUMV
  STA NUMV+1
  JMP goto_line

; H and L: the line on row 0 or the last line shown.
k_bigh:
  LDA #0
  BEQ k_hl
k_bigl:
  LDA #22
k_hl:
  JSR top_plus
  JMP goto_line

; A = class of byte A: 0 blank or control, 1 letter, digit or _, 2 other.
wclass:
  CMP #$21
  BCC wc_0
  CMP #$5F
  BEQ wc_1
  CMP #$30
  BCC wc_2
  CMP #$3A
  BCC wc_1
  ORA #$20
  CMP #$61
  BCC wc_2
  CMP #$7B
  BCC wc_1
wc_2:
  LDA #2
  RTS
wc_1:
  LDA #1
  RTS
wc_0:
  LDA #0
  RTS

; Step right (or left) one byte, counting lines. C=1 at the buffer edge.
wstep:
  JSR right1
  BCS ws_out
  CMP #$0A
  BNE ws_ok
  JSR incline
ws_ok:
  CLC
ws_out:
  RTS

bstep:
  JSR left1
  BCS ws_out
  CMP #$0A
  BNE ws_ok
  JSR decline
  LDA #$0A
  CLC
  RTS

; w: past this word's class run, then past blanks and line ends.
k_w:
  JSR peekn
  BCS kw_out
  JSR wclass
  STA WCLS
  BEQ kw_sp
kw_run:
  JSR wstep
  BCS kw_out
  JSR peekn
  BCS kw_out
  JSR wclass
  CMP WCLS
  BEQ kw_run
kw_sp:
  JSR peekn
  BCS kw_out
  JSR wclass
  BNE kw_out
  JSR wstep
  BCC kw_sp
kw_out:
  RTS

; b: back over blanks and line ends, then to the start of that class run.
k_b:
  JSR bstep
  BCS kw_out
  JSR wclass
  BEQ k_b
  STA WCLS
kb_run:
  JSR peekp
  BCS kw_out
  JSR wclass
  CMP WCLS
  BNE kw_out
  JSR bstep
  JMP kb_run

; ---- normal mode ----

norm_key:
  LDA #0
  STA USAVED      ; the next change is a new one for u
nk_one:
  JSR digit
  BCC nk_out
  LDA VCOUNT
  STA RCNT
  LDA VCOUNT+1
  STA RCNT+1
  JSR find_key
  BCS nk_clr
  JSR do_key
nk_clr:
  LDA #0
  STA VCOUNT
  STA VCOUNT+1
nk_out:
  RTS

; Carry clear when EDKEY was a digit of the count. 0 is one only after another.
digit:
  LDA EDKEY
  CMP #$3A
  BCS nk_out
  CMP #$30
  BCC dg_no
  BNE dg_yes
  LDX VCOUNT
  BNE dg_yes
  LDX VCOUNT+1
  BNE dg_yes
dg_no:
  SEC
  RTS
dg_yes:
  AND #$0F
  LDX #VCOUNT
  JSR mul10
  CLC
  RTS

; X = the place of EDKEY in the table of keys, or carry set.
find_key:
  LDX #0
fk_lp:
  LDA nkeys,X
  BEQ dg_no
  CMP EDKEY
  BEQ fk_hit
  INX
  BNE fk_lp
fk_hit:
  CLC
  RTS

; Run key X of the table, as often as the count says if it repeats. A command
; may run another one, which leaves REPT 0.
do_key:
  LDA nlo,X
  STA JMPV
  LDA nhi,X
  STA JMPV+1
  LDA #1
  CPX #NONCE
  BCC dk_set
  CPX #NREP
  BCS dk_set
  JSR cnt8
dk_set:
  STA REPT
dk_rep:
  JSR dk_call
  LDA REPT
  BEQ nk_out
  DEC REPT
  BNE dk_rep
  RTS
dk_call:
  JMP (JMPV)

; ---- repeat (ADR 0155) ----

; A = the next key: of the command that . repeats, or typed, and then noted.
; Clobbers X.
getk:
  LDX PLAYN
  BEQ gk_typed
  LDA DOTM1,X
  INC PLAYN
  RTS
gk_typed:
  JSR KRDKEY
  CMP #MOUKEY     ; no part of a command
  BEQ gk_out
  LDX RLEN
  INX
  BEQ gk_out      ; too many: RLEN stays 255
  STX RLEN
  STA RECM1,X
gk_out:
  RTS

; After a command: keep its keys and its count if it changed the text, unless
; it is a repeat or began with a colon.
noted:
  LDA USAVED
  BEQ nt_off
  LDX PLAYN
  BNE nt_off
  LDA REC
  CMP #$3A
  BEQ nt_off
  LDA RCNT
  STA DCNT
  LDA RCNT+1
  STA DCNT+1
  LDX RLEN
  CPX #$FF
  BNE nt_set
  LDX #0
nt_set:
  STX DLEN
  TXA
  BEQ nt_off
nt_cp:
  LDA RECM1,X
  STA DOTM1,X
  DEX
  BNE nt_cp
nt_off:
  LDA #0
  STA PLAYN
  RTS

k_dot:
  LDA DLEN
  BNE kd_go
  LDA #<s_norep
  LDX #>s_norep
  JMP set_msg
kd_go:
  LDX DCNT
  LDY DCNT+1
  LDA VCOUNT
  ORA VCOUNT+1
  BEQ kd_old
  LDX VCOUNT      ; a new count stays for the next one
  LDY VCOUNT+1
kd_old:
  STX VCOUNT
  STX DCNT
  STY VCOUNT+1
  STY DCNT+1
  LDA #2
  STA PLAYN
  LDA DOT
  STA EDKEY
  JMP nk_one

; r then a printable key: replace the character under the cursor.
k_rch:
  JSR getk
  JSR no_mouse
  STA EDKEY
  CMP #$20
  BCC rc_out
  CMP #$7F
  BCS rc_out
  JSR peekn
  BCS rc_out
  CMP #$0A
  BEQ rc_out
  JSR deln
  LDA EDKEY
  JSR insa
  JMP left1
rc_out:
  RTS

; A = the count, 1 when none was typed, 255 at most.
cnt8:
  LDA VCOUNT+1
  BNE c8_max
  LDA VCOUNT
  BNE c8_out
  LDA #1
c8_out:
  RTS
c8_max:
  LDA #$FF
  RTS

; Word at zero page X = word * 10 + A.
mul10:
  PHA
  ASL $00,X
  ROL $01,X
  LDA $00,X
  LDY $01,X
  ASL $00,X
  ROL $01,X
  ASL $00,X
  ROL $01,X
  CLC
  ADC $00,X
  STA $00,X
  TYA
  ADC $01,X
  STA $01,X
  PLA
  CLC
  ADC $00,X
  STA $00,X
  BCC m10_out
  INC $01,X
m10_out:
  RTS

; With a count N, go to line N and C=0; with none, C=1.
cnt_goto:
  LDA VCOUNT
  ORA VCOUNT+1
  BEQ gc_none
  LDA VCOUNT
  SEC
  SBC #1
  STA NUMV
  LDA VCOUNT+1
  SBC #0
  STA NUMV+1
  JSR goto_line
  CLC
  RTS
gc_none:
  SEC
  RTS

k_left:
  JSR peekp
  BCS kl_out
  CMP #$0A
  BEQ kl_out
  JMP left1
kl_out:
  RTS

k_right:
  JSR peekn
  BCS kr_out
  CMP #$0A
  BEQ kr_out
  JMP right1
kr_out:
  RTS

k_g:
  JSR getk
  JSR no_mouse
  CMP #$67
  BEQ k_gg
  JMP cm_bad

k_bigg:
  JSR cnt_goto
  BCC kg_out
  JSR to_end
  JMP line_start
k_gg:
  JSR cnt_goto
  BCC kg_out
  JMP to_start
kg_out:
  RTS

k_ins:
  LDA #1
  STA MODE
  RTS

k_bigr:
  LDA #2
  STA MODE
  RTS

k_app:
  JSR k_right
  JMP k_ins

k_bigi:
  JSR line_start
  JMP k_ins

k_biga:
  JSR line_end
  JMP k_ins

k_o:
  JSR line_end
  LDA #$0A
  JSR insa
  BCS ko_out
  JSR incline
  JMP k_ins
ko_out:
  RTS

k_bigo:
  JSR line_start
  LDA #$0A
  JSR insa
  BCS ko_out
  JSR left1
  JMP k_ins

k_x:
  JSR peekn
  BCS kx_out
  CMP #$0A
  BEQ kx_out
  JMP deln
kx_out:
  RTS

; ---- operators (ADR 0155) ----

k_bigy:
  LDA #$79
  TAX
  BNE op_pair
k_bigd:
  LDA #$64
  LDX #$24
  BNE op_pair
k_bigc:
  LDA #$63
  LDX #$24
op_pair:
  STA OPC
  STX EDKEY
  BNE op_go

; d, c or y, then a motion or the same key again. A count before each: their
; product.
k_op:
  LDA EDKEY
  STA OPC
  LDA VCOUNT
  STA OPCNT
  LDA VCOUNT+1
  STA OPCNT+1
  LDA #0
  STA VCOUNT
  STA VCOUNT+1
op_key:
  JSR getk
  JSR no_mouse
  STA EDKEY
  JSR digit
  BCC op_key
  LDX OPCNT
  LDA VCOUNT
  STA TMPA
  ORA VCOUNT+1
  BNE op_both
  STX VCOUNT
  LDA OPCNT+1
  STA VCOUNT+1
  JMP op_go
op_both:
  TXA
  BEQ op_go
op_mul:
  DEX
  BEQ op_go
  LDA VCOUNT
  CLC
  ADC TMPA
  STA VCOUNT
  BCC op_mul
  INC VCOUNT+1
  BNE op_mul

; Run the motion EDKEY for OPC.
op_go:
  LDA GAPS
  STA SAVEI
  LDA GAPS+1
  STA SAVEI+1
  LDY OPC
  JSR op_first
  STX TRIM0
  STX TRIM
  LDA EDKEY
  CMP OPC
  BNE op_find
  JSR cnt8        ; the same key: that many lines
  TAX
  DEX
  TXA
  CLC
  ADC LINE
  STA NUMV
  LDA LINE+1
  ADC #0
  STA NUMV+1
  JSR goto_line
  JSR line_end    ; so that y comes back to where it began
  LDA #$81
  STA KIND
  BNE op_range
op_find:
  JSR find_key
  BCS op_rts
  CPX #NMOT
  BCS op_rts
  LDA nkind,X
  STA KIND
  JSR do_key
  LDA MSGP+1
  BNE op_rts      ; it found nothing
  BIT KIND
  BMI op_range
  LDA GAPS        ; it did not move
  CMP SAVEI
  BNE op_range
  LDA GAPS+1
  CMP SAVEI+1
  BNE op_range
op_rts:
  RTS

; X = 1 for c when the cursor is not on a blank: cw leaves the blanks after a
; word.
op_first:
  LDX #0
  CPY #$63
  BNE op_rts
  JSR peekn
  BCS op_rts
  CMP #$21
  BCC op_rts
  INX
  RTS

; Move the cursor to the end of the text, HI, and then to its start, SAVEI.
op_range:
  LDA GAPS
  CMP SAVEI
  LDA GAPS+1
  SBC SAVEI+1
  BCS op_end
  LDX #1
op_swap:
  LDA SAVEI,X
  STA HI,X
  LDA GAPS,X
  STA SAVEI,X
  DEX
  BPL op_swap
  JSR to_hi
op_end:
  LDA KIND
  LSR A
  BCC op_incl
  JSR line_end
  LDA #0
op_incl:
  LSR A
  BCC op_hi
  JSR right1
op_hi:
  JSR set_hi
  JSR back
  JSR is_lines
  BCC op_len
  JSR line_start
op_len:
  SEC
  LDA HI
  SBC GAPS
  STA CNTR
  TAY
  LDA HI+1
  SBC GAPS+1
  STA CNTR+1
  BEQ op_reg
  LDY #$FF        ; the register keeps 255 bytes
op_reg:
  STY YLEN
  TYA
  BEQ op_kind
op_cp:
  DEY
  LDA (GAPE),Y
  STA YANK,Y
  TYA
  BNE op_cp
op_kind:
  LDX #1
  JSR is_lines
  BCS op_set
  INX             ; a part of a line, or nothing
  LDA YLEN
  BNE op_set
  TAX
op_set:
  STX YSET
  LDA OPC
  CMP #$79
  BNE op_del
  LDA SAVEI       ; y: back to the column
  STA HI
  LDA SAVEI+1
  STA HI+1

; Move right until the cursor is at HI.
to_hi:
  LDA GAPS
  CMP HI
  BNE th_st
  LDA GAPS+1
  CMP HI+1
  BEQ th_out
th_st:
  JSR wstep
  JMP to_hi
th_out:
  RTS

op_del:
  LDA CNTR
  ORA CNTR+1
  BEQ op_done
  JSR usave
  CLC
  LDA GAPE
  ADC CNTR
  STA GAPE
  LDA GAPE+1
  ADC CNTR+1
  STA GAPE+1
  LDA #1
  STA DIRTY
op_done:
  LDA OPC
  CMP #$63
  BNE op_line
  JMP k_ins
op_line:
  JSR is_lines
  BCC bk_out
  JSR deln        ; the line end too, or the one before the last line
  BCC bk_out
  JSR delp
  BCS bk_out
  JSR decline
  JMP line_start

; Carry set when the motion takes whole lines.
is_lines:
  LDA KIND
  LSR A
bk_out:
  RTS

; Move left until the cursor is at SAVEI. For w, HI comes back to the first line
; end, and for cw to the end of the word.
back:
  LDA GAPS
  CMP SAVEI
  BNE bk_st
  LDA GAPS+1
  CMP SAVEI+1
  BEQ bk_out
bk_st:
  JSR bstep
  BIT KIND
  BVC back
  CMP #$0A
  BNE bk_ch
  LDX TRIM0
  STX TRIM
  JMP bk_hi
bk_ch:
  CMP #$21
  BCC bk_bl
  LDX #0
  STX TRIM
bk_bl:
  LDX TRIM
  BEQ back
bk_hi:
  JSR set_hi
  JMP back
set_hi:
  LDA GAPS
  STA HI
  LDA GAPS+1
  STA HI+1
  RTS

; ---- motions within text (ADR 0155) ----

; e: on to the last character of a word.
k_e:
  JSR wstep
ke_sp:
  JSR peekn
  BCS bk_out
  JSR wclass
  STA WCLS
  BNE ke_run
  JSR wstep
  BCC ke_sp
ke_run:
  JSR wstep
  JSR peekn
  BCS ke_end
  JSR wclass
  CMP WCLS
  BEQ ke_run
ke_end:
  JMP left1

; f and t, then a character of the line.
k_f:
  JSR getk
  JSR no_mouse
  STA TMPA
  JSR cnt8
  STA LCOUNT
  JSR at_gap
  JSR lget
  BCS kf_no
  CMP #$0A
  BEQ kf_no
kf_lp:
  JSR ladv
  JSR lget
  BCS kf_no
  CMP #$0A
  BEQ kf_no
  CMP TMPA
  BNE kf_lp
  DEC LCOUNT
  BNE kf_lp
  JSR goto_ptr
  LDA EDKEY
  CMP #$74
  BNE kf_rts
  JMP left1
kf_rts:
  RTS
kf_no:
  JMP not_found

; PTRA = the byte under the cursor.
at_gap:
  LDA GAPE
  STA PTRA
  LDA GAPE+1
  STA PTRA+1
  RTS

; %: from the first bracket of the line, here or after, to its partner.
k_pct:
  JSR at_gap
kc_find:
  JSR lget
  BCS kf_no
  CMP #$0A
  BEQ kf_no
  LDX #5
kc_which:
  CMP brackets,X
  BEQ kc_hit
  DEX
  BPL kc_which
  JSR ladv
  JMP kc_find
kc_hit:
  STA TMPA
  TXA
  EOR #1
  TAY
  LDA brackets,Y
  STA TMPB
  TXA
  AND #1
  STA DIGF        ; 1: a closing one, so go back
  LDX #1
  STX LCOUNT
kc_lp:
  LDA DIGF
  BNE kc_back
  JSR ladv
  JSR lget
  JMP kc_chk
kc_back:
  JSR pback
kc_chk:
  BCS kf_no
  CMP TMPA
  BNE kc_other
  INC LCOUNT
kc_other:
  CMP TMPB
  BNE kc_lp
  DEC LCOUNT
  BNE kc_lp
  JMP goto_ptr

; C=1 (and buffer full message) unless YLEN+1 bytes are free.
room:
  LDA GAPE
  SEC
  SBC GAPS
  STA CNTR
  LDA GAPE+1
  SBC GAPS+1
  BNE rm_ok
  LDA CNTR
  CMP YLEN
  BEQ rm_full
  BCC rm_full
rm_ok:
  CLC
  RTS
rm_full:
  JSR msg_full
  SEC
  RTS

ins_yank:
  LDA #0
  STA TMPA
iy_lp:
  LDA TMPA
  CMP YLEN
  BEQ iy_out
  TAX
  LDA YANK,X
  CMP #$0A
  BNE iy_put
  JSR incline
iy_put:
  JSR insa
  INC TMPA
  JMP iy_lp
iy_out:
  RTS

k_p:
  LDA YSET
  BEQ kp_out
  JSR room
  BCS kp_out
  LDA YSET
  CMP #2
  BEQ kp_char
  JSR line_end
  LDA #$0A
  JSR insa
  JSR incline
  JSR ins_yank
  JMP back_yank
kp_char:
  JSR peekn
  BCS kp_ins
  CMP #$0A
  BEQ kp_ins
  JSR right1
kp_ins:
  JSR ins_yank
  JMP bstep
kp_out:
  RTS

k_bigp:
  LDA YSET
  BEQ kp_out
  JSR room
  BCS kp_out
  LDA YSET
  CMP #2
  BEQ kp_ins
  JSR line_start
  JSR ins_yank
  LDA #$0A
  JSR insa
  JSR left1
; Step left over the YLEN bytes ins_yank just put (TMPA = YLEN).
back_yank:
  LDA TMPA
  BEQ by_out
  JSR bstep
  DEC TMPA
  JMP back_yank
by_out:
  RTS

; J: join lines, two or as many as the count.
k_bigj:
  JSR cnt8
  STA LCOUNT
  DEC LCOUNT
  BNE kj_lp
  INC LCOUNT
kj_lp:
  JSR line_end
  JSR deln        ; the line end
  BCS kj_out
kj_bl:
  JSR peekn
  BCS kj_nx
  CMP #$0A
  BEQ kj_nx
  CMP #$21
  BCS kj_sp
  JSR deln
  JMP kj_bl
kj_sp:
  JSR peekp
  BCS kj_nx
  CMP #$21
  BCC kj_nx
  LDA #CHSP
  JSR insa
  BCS kj_out
  JSR left1
kj_nx:
  DEC LCOUNT
  BNE kj_lp
kj_out:
  RTS

; ---- undo (ADR 0146) ----

; Before the first byte that a command changes: copy the buffer to the upper half
; of bank 3, and the gap and the line. Keeps A.
usave:
  LDX USAVED
  BNE us_out
  INC USAVED
  PHA
  LDA #0
  STA MMOFF
  STA MMOFF+1
  STA MMDST
  STA MMLEN
  LDA #SAVEHI
  STA MMDST+1
  STA MMLEN+1
  STA UVALID
  LDA #3
  STA MMBANK
  LDA #MMMOVE
  STA MMCMD
  LDX #3
us_gap:
  LDA GAPS,X
  STA USTATE,X
  DEX
  BPL us_gap
  LDA LINE
  STA USTATE+4
  LDA LINE+1
  STA USTATE+5
  PLA
us_out:
  RTS

; u: trade places with the copy, so that a second u brings the change back.
k_undo:
  LDA UVALID
  BNE ku_go
  LDA #<s_noundo
  LDX #>s_noundo
  JMP set_msg
ku_go:
  LDX #0
  STX MMMAIN
  STX MMOFF
  STX MMDST
  STX MMLEN
  LDA #>IOBUF
  STA MMMAIN+1
  LDA #1
  STA MMLEN+1
  LDA #3
  STA MMBANK
ku_page:
  STX MMOFF+1
  STX MMDST+1
  LDA #MMFETCH
  STA MMCMD
  TXA
  ORA #SAVEHI
  STA MMOFF+1
  LDA #MMMOVE
  STA MMCMD
  LDA #MMSTASH
  STA MMCMD
  INX
  BPL ku_page
  LDX #3
ku_gap:
  LDA GAPS,X
  LDY USTATE,X
  STY GAPS,X
  STA USTATE,X
  DEX
  BPL ku_gap
  LDX #1
  STX DIRTY
ku_line:
  LDA LINE,X
  LDY USTATE+4,X
  STY LINE,X
  STA USTATE+4,X
  DEX
  BPL ku_line
  RTS

; ---- search and replace (ADR 0146) ----

k_find:
  JSR cm_read
  BCS kf_out
  LDX #0
  LDA CMDCH
  CMP #$2F
  BEQ kf_dir
  INX
kf_dir:
  STX SDIR
  LDX LINELEN
  BEQ k_n         ; no text: the last one
  STX PLEN
kf_cp:
  DEX
  LDA LINEBUF,X
  STA PAT,X
  TXA
  BNE kf_cp
k_n:
  LDA SDIR
  JMP find
k_bign:
  LDA SDIR
  EOR #1
; Search forward (A = 0) or back. PTRA runs through the text, and WRAP counts
; its ends.
find:
  LDX PLEN
  BEQ not_found
  PHA
  JSR at_gap
  LDX #0
  STX WRAP
  PLA
  BNE fb_lp
  JSR lget
  BCS ff_wrap
ff_adv:
  JSR ladv
ff_lp:
  JSR lget
  BCS ff_wrap
  JSR match_at
  BCS goto_ptr
  LDA WRAP
  BEQ ff_adv
  JSR at_cursor
  BNE ff_adv
  BEQ not_found
ff_wrap:
  LDA WRAP
  BNE not_found
  INC WRAP
  LDA #0
  STA PTRA
  LDA #BUFLO
  STA PTRA+1
  BNE ff_lp
not_found:
  LDA #<s_nofind
  LDX #>s_nofind
  JMP set_msg
kf_out:
  RTS

fb_lp:
  JSR pback
  BCS fb_wrap
  JSR match_at
  BCS goto_ptr
  LDA WRAP
  BEQ fb_lp
  JSR at_cursor
  BNE fb_lp
  BEQ not_found
fb_wrap:
  LDA WRAP
  BNE not_found
  INC WRAP
  LDA #0
  STA PTRA
  LDA #BUFHI
  STA PTRA+1
  BNE fb_lp

; Step PTRA back, over the gap: A = the byte, or carry set at the start.
pback:
  JSR at_cursor
  BNE pb_st
  LDA GAPS
  STA PTRA
  LDA GAPS+1
  STA PTRA+1
pb_st:
  LDA PTRA
  BNE pb_dec
  LDA PTRA+1
  CMP #BUFLO
  BEQ pb_out      ; carry is set
  DEC PTRA+1
pb_dec:
  DEC PTRA
  LDY #0
  LDA (PTRA),Y
  CLC
pb_out:
  RTS

; Move the cursor to PTRA. Bytes keep their place until the gap reaches them.
goto_ptr:
  LDA PTRA
  CMP GAPE
  LDA PTRA+1
  SBC GAPE+1
  BCC gp_back
gp_fwd:
  JSR at_cursor
  BEQ kf_out
  JSR wstep
  JMP gp_fwd
gp_back:
  LDA PTRA
  CMP GAPS
  BNE gp_b1
  LDA PTRA+1
  CMP GAPS+1
  BEQ kf_out
gp_b1:
  JSR bstep
  JMP gp_back

; Z set when PTRA is at the byte under the cursor.
at_cursor:
  LDA PTRA
  CMP GAPE
  BNE ac_ne
  LDA PTRA+1
  CMP GAPE+1
ac_ne:
  RTS

; Carry set when the text from PTRA on, whose first byte is in A, is PAT.
; Keeps PTRA.
match_at:
  CMP PAT
  BNE ma_no
  LDA PTRA
  STA PTRB
  LDA PTRA+1
  STA PTRB+1
  LDX #0
ma_lp:
  JSR lget
  BCS ma_end
  CMP PAT,X
  BNE ma_end
  JSR ladv
  INX
  CPX PLEN
  BNE ma_lp
ma_end:
  LDA PTRB
  STA PTRA
  LDA PTRB+1
  STA PTRA+1
  CPX PLEN        ; carry set when all of it was there
  RTS
ma_no:
  CLC
  RTS

; :s/old/new/ and :%s/old/new/, with g or without. X = the place of the s in
; LINEBUF, which is 1 for all lines.
do_sub:
  STX SALL
  LDA #0
  STA SGLOB
  STA SUBN
  INX
  CPX LINELEN
  BEQ sb_bad
  LDA LINEBUF,X
  STA DELIM
  JSR wclass
  CMP #2
  BNE sb_bad
  LDY #0
sb_old:
  INX
  CPX LINELEN
  BEQ sb_cut
  LDA LINEBUF,X
  CMP DELIM
  BEQ sb_new
  STA PAT,Y
  INY
  BNE sb_old
sb_cut:
  STY PLEN
sb_bad:
  JMP cm_bad
sb_new:
  TYA
  BEQ sb_n0       ; no text: the last one
  STY PLEN
sb_n0:
  INX
  STX RPOS
sb_n1:
  STX REND
  CPX LINELEN
  BEQ sb_go
  LDA LINEBUF,X
  INX
  CMP DELIM
  BNE sb_n1
  CPX LINELEN
  BEQ sb_go
  LDA LINEBUF,X
  CMP #$67
  BNE sb_bad
  STA SGLOB
  INX
  CPX LINELEN
  BNE sb_bad
sb_go:
  LDA PLEN
  BNE sb_go1
  JMP not_found
sb_go1:
  JSR colcalc
  LDA COLN
  STA SUBC
  JSR sb_mark
  LDA SALL
  BEQ sb_one
  JSR to_start
sb_one:
  JSR line_start
sb_lp:
  JSR peekn
  BCS sb_end
  CMP #$0A
  BEQ sb_next
  LDX GAPE
  STX PTRA
  LDX GAPE+1
  STX PTRA+1
  JSR match_at
  BCS sb_hit
  JSR right1
  JMP sb_lp
sb_hit:
  LDA PLEN
  STA CNTR
sb_del:
  JSR deln
  DEC CNTR
  BNE sb_del
  LDX RPOS
sb_ins:
  CPX REND
  BEQ sb_did
  STX TMPA
  LDA LINEBUF,X
  JSR insa
  BCS sb_full
  LDX TMPA
  INX
  BNE sb_ins
sb_did:
  INC SUBN
  BNE sb_d1
  INC SUBN        ; it only has to stay above 0
sb_d1:
  JSR sb_mark
  LDA SGLOB
  BNE sb_lp
  JSR line_end
  JMP sb_lp
sb_next:
  LDA SALL
  BEQ sb_end
  JSR right1
  JSR incline
  JMP sb_lp
sb_end:
  LDA SUBL
  STA NUMV
  LDA SUBL+1
  STA NUMV+1
  JSR goto_line
  LDA SUBN
  BNE sb_out
  LDA SUBC
  STA SCOL
  JSR adv_col
  JMP not_found
sb_full:
  JMP ku_go       ; put the copy back; the message stays
sb_mark:
  LDA LINE
  STA SUBL
  LDA LINE+1
  STA SUBL+1
sb_out:
  RTS

; ---- mouse (ADR 0188) ----

; The mouse did something: the wheel scrolls, the left button places the cursor.
mouse:
  LDA MODE
  BEQ mo_look
  LDA #$FF        ; . cannot repeat an insertion at two places
  STA RLEN
mo_look:
  LDX MOUX        ; captures the row and the column
  LDX MOUHIT
  LDA MOUWHL
  STA MOUHIT
  STA MOUWHL
  TAY
  TXA
  PHA
  TYA
  BEQ mo_click
  JSR scroll
mo_click:
  PLA
  AND #MOULEFT
  BEQ mo_out
  LDA MOUROW
  CMP #23         ; the status row
  BEQ mo_out
  JSR top_plus
  JSR goto_line   ; the last one if there are fewer
  LDA LEFTC
  CLC
  ADC MOUCOL
  BCC mo_col
  LDA #$FF
mo_col:
  STA SCOL
  JMP adv_col
mo_out:
  RTS

; Move the view by A lines, up when it is negative, and the cursor when it would
; not be in it. The cursor keeps its column.
scroll:
  STA TMPB
  JSR colcalc
  LDA TMPB
  BMI sc_up
  JSR top_plus    ; NUMV = the new first line
  LDA LINE
  CMP NUMV
  LDA LINE+1
  SBC NUMV+1
  BCS sc_view
  JSR sc_goto
  BCC sc_view
  LDA LINE        ; there are not so many
  LDX LINE+1
  JMP sc_set
sc_up:
  CLC
  ADC TOPL
  TAX
  LDA TOPL+1
  ADC #$FF
  BCS sc_some
  LDA #0
  TAX
sc_some:
  STX TOPL
  STA TOPL+1
  LDA #22
  JSR top_plus    ; the last line in the view
  LDA NUMV
  CMP LINE
  LDA NUMV+1
  SBC LINE+1
  BCS mo_out
sc_goto:
  JSR line_start
  LDA COLN
  STA SCOL
  JMP gl_lp
sc_view:
  LDA NUMV
  LDX NUMV+1
sc_set:
  STA TOPL
  STX TOPL+1
  RTS

; In the middle of a command: forget what the mouse did, so that it is told again.
no_mouse:
  CMP #MOUKEY
  BNE mo_out
  STA MOUHIT
  STA MOUWHL
  RTS

; ---- insert mode ----

ins_key:
  LDA EDKEY
  CMP #$1B
  BNE ik_cr
  LDA #0
  STA MODE
  JMP k_left
ik_cr:
  CMP #$0F
  BNE ik_cr2
  LDA MODE
  EOR #3
  STA MODE
  RTS
ik_cr2:
  CMP #$0D
  BNE ik_bs
  LDA #$0A
  JSR insa
  BCS ik_out
  JMP incline
ik_bs:
  CMP #$7F
  BNE ik_lt
  LDX MODE
  CPX #2
  BEQ ik_lt2
  JSR delp
  BCS ik_out
  CMP #$0A
  BNE ik_out
  JMP decline
ik_lt:
  CMP #$08
  BNE ik_rt
ik_lt2:
  JMP k_left
ik_rt:
  CMP #$15
  BNE ik_dn
  JMP k_right
ik_dn:
  CMP #$0E
  BNE ik_up
  JMP down
ik_up:
  CMP #$10
  BNE ik_ch
  JMP up
ik_ch:
  CMP #$09
  BEQ ik_tab
  CMP #$20
  BCC ik_out
  CMP #$7F
  BCS ik_out
  LDX MODE
  CPX #2
  BNE ik_put
  JSR peekn
  BCS ik_put
  CMP #$0A
  BEQ ik_put
  JSR deln
ik_put:
  LDA EDKEY
  JMP insa
ik_out:
  RTS

; Tab: spaces up to the next multiple-of-4 column (1 to 4); not in replace mode.
ik_tab:
  LDA MODE
  CMP #2
  BEQ ik_out
  JSR colcalc
  LDA COLN
  AND #3
  EOR #3
  CLC
  ADC #1
  STA TMPB
ik_tl:
  LDA #CHSP
  JSR insa
  BCS ik_out
  DEC TMPB
  BNE ik_tl
  RTS

; ---- command line ----

; Read a line on the status row after the key that began it. Carry set when
; Escape or Backspace left it.
cm_read:
  LDA EDKEY
  STA CMDCH
  LDA #0
  STA VCOUNT
  STA VCOUNT+1
  STA LINELEN
cm_lp:
  JSR draw_cmd
  JSR getk
  JSR no_mouse
  CMP #$1B
  BEQ cm_left
  CMP #$0D
  BEQ cm_done
  CMP #$7F
  BNE cm_ch
  LDX LINELEN
  BEQ cm_left
  DEC LINELEN
  JMP cm_lp
cm_ch:
  CMP #$20
  BCC cm_lp
  CMP #$7F
  BCS cm_lp
  LDX LINELEN
  CPX #78
  BEQ cm_lp
  STA LINEBUF,X
  INC LINELEN
  JMP cm_lp
cm_done:
  CLC
  RTS
cm_left:
  SEC
cm_out:
  RTS

k_colon:
  JSR cm_read
  BCS cm_out
  LDX LINELEN
  BEQ cm_out
  LDA LINEBUF
  CMP #$24
  BNE cm_nodl
  CPX #1
  BNE cm_nodl
  JMP k_bigg
cm_nodl:
  LDX #0
  STX NUMV
  STX NUMV+1
cm_num:
  LDA LINEBUF,X
  SEC
  SBC #$30
  CMP #10
  BCS cm_word
  STX TMPB
  LDX #NUMV
  JSR mul10
  LDX TMPB
cm_nx:
  INX
  CPX LINELEN
  BNE cm_num
  LDA NUMV
  BNE cm_dec
  ORA NUMV+1
  BEQ cm_gl
  DEC NUMV+1
cm_dec:
  DEC NUMV
cm_gl:
  JMP goto_line
cm_word:
  LDX #0
  LDA LINEBUF
  CMP #$73
  BEQ cm_sub
  CMP #$25
  BNE cm_wrd2
  INX
  CPX LINELEN
  BEQ cm_wrd2
  LDY LINEBUF+1
  CPY #$73
  BNE cm_wrd2
cm_sub:
  JMP do_sub
cm_wrd2:
  LDX LINELEN
  CMP #$71
  BNE cm_w
  CPX #1
  BEQ cm_q
  CPX #2
  BNE cm_bad
  LDA LINEBUF+1
  CMP #$21
  BNE cm_bad
  STA QUITF
  RTS
cm_q:
  LDA DIRTY
  BNE cm_unsv
  INC QUITF
  RTS
cm_unsv:
  LDA #<s_unsaved
  LDX #>s_unsaved
  JMP set_msg
cm_w:
  CMP #$77
  BNE cm_bad
  CPX #1
  BEQ do_write
  LDA LINEBUF+1
  CPX #2
  BNE cm_wpath
  CMP #$71
  BNE cm_bad
  JSR do_write
  BCS cm_wout
  INC QUITF
cm_wout:
  RTS
cm_wpath:
  CMP #$20
  BNE cm_bad
  LDY #2
  LDX #0
cm_cp:
  LDA LINEBUF,Y
  STA PATH,X
  INX
  INY
  CPY LINELEN
  BNE cm_cp
  LDA #0
  STA PATH,X
  JMP do_write
cm_bad:
  LDA #<s_unknown
  LDX #>s_unknown
  JMP set_msg

; Write the buffer to PATH. C=0 on success.
do_write:
  LDA #0
  STA KIND        ; for back
  LDA GAPS
  STA SAVEI
  LDA GAPS+1
  STA SAVEI+1
wr_mv:
  JSR wstep
  BCC wr_mv
  JSR setpath
  LDA #OMWRITE
  STA OMODE
  JSR SYSOPEN
  BCS wr_fail
  LDA #0
  STA PTRA
  LDA #BUFLO
  STA PTRA+1
wr_blk:
  LDY #0
wr_byte:
  LDA PTRA
  CMP GAPS
  BNE wr_take
  LDA PTRA+1
  CMP GAPS+1
  BEQ wr_last
wr_take:
  LDX #0
  LDA (PTRA,X)
  STA IOBUF,Y
  INC PTRA
  BNE wr_inc
  INC PTRA+1
wr_inc:
  INY
  BNE wr_byte
  LDA #1
  JSR flush
  BCC wr_blk
  BCS wr_close
wr_last:
  LDA #0
  JSR flush
  BCS wr_close
  LDA PTRA+1
  CMP #BUFLO
  BNE wr_lf
  LDA PTRA
  BEQ wr_ok
wr_lf:
  LDA #CHLF
  STA IOBUF
  LDY #1
  LDA #0
  JSR flush
  BCS wr_close
wr_ok:
  JSR SYSCLOSE
  JSR back
  LDA #0
  STA DIRTY
  STA NEWF
  LDA #<s_written
  LDX #>s_written
  JSR set_msg
  CLC
  RTS
wr_close:
  PHA
  JSR SYSCLOSE
  PLA
wr_fail:
  JSR SHERRT
  JSR set_msg
  JSR back
  SEC
  RTS

; Write Y bytes of IOBUF (A = 1 with Y = 0 means 256). C=1, A = errno on
; failure.
flush:
  STA COUNT+1
  STY COUNT
  ORA COUNT
  BEQ fl_none
  JMP SYSWRITE
fl_none:
  CLC
  RTS

setpath:
  LDA #<PATH
  STA PATHPTR
  LDA #>PATH
  STA PATHPTR+1
  RTS

; Store A at PTRA in the buffer unless it is full.
store:
  LDX PTRA+1
  CPX #BUFHI
  BEQ st_full
  LDX #0
  STA (PTRA,X)
  INC PTRA
  BNE st_full
  INC PTRA+1
st_full:
  RTS

; Add one file byte: CR waits in TMPB, dropped when LF follows.
putbuf:
  LDX TMPB
  BEQ pb_cr
  LDX #0
  STX TMPB
  CMP #CHLF
  BEQ store
  PHA
  LDA #CHCR
  JSR store
  PLA
pb_cr:
  CMP #CHCR
  BNE store
  STA TMPB
  RTS

; Print the string at A/X, before full screen.
cputs:
  STA TXTPTR
  STX TXTPTRH
  JMP KPRINT

; Print "vi: PATH: ".
vi_name:
  LDA #<s_vi
  LDX #>s_vi
  JSR cputs
  LDA #<PATH
  LDX #>PATH
  JSR cputs
  LDA #<s_colon
  LDX #>s_colon
  JMP cputs

; Print SIZE (24-bit) in decimal through KCOUT.
putsize:
  LDX #0
  STX DIGF
ps_dig:
  LDA #0
  STA CNTR
ps_sub:
  SEC
  LDA SIZE
  SBC p10lo,X
  STA TMPA
  LDA SIZE+1
  SBC p10md,X
  STA TMPB
  LDA SIZE+2
  SBC p10hi,X
  BCC ps_put
  STA SIZE+2
  LDA TMPB
  STA SIZE+1
  LDA TMPA
  STA SIZE
  INC CNTR
  BNE ps_sub
ps_put:
  LDA CNTR
  ORA DIGF
  BNE ps_out
  CPX #7
  BNE ps_next
ps_out:
  STA DIGF
  LDA CNTR
  ORA #$30
  STX SAVEI
  JSR KCOUT
  LDX SAVEI
ps_next:
  INX
  CPX #8
  BNE ps_dig
  RTS

msg_full:
  LDA #<s_full
  LDX #>s_full
set_msg:
  STA MSGP
  STX MSGP+1
  RTS

; ---- screen ----

; Logical text pointer PTRA: A = byte, C=1 at end. Skips the gap.
lget:
  LDA PTRA
  CMP GAPS
  BNE lg_a
  LDA PTRA+1
  CMP GAPS+1
  BNE lg_a
  LDA GAPE
  STA PTRA
  LDA GAPE+1
  STA PTRA+1
lg_a:
  LDA PTRA
  BNE lg_b
  LDA PTRA+1
  CMP #$A0
  BNE lg_b
  SEC
  RTS
lg_b:
  LDY #0
  LDA (PTRA),Y
  CLC
  RTS

ladv:
  INC PTRA
  BNE la_out
  INC PTRA+1
la_out:
  RTS

; Status-row output: PTRB row, TMPB column.
putc:
  LDY TMPB
  CPY #80
  BCS pc_out
  STA (PTRB),Y
  INC TMPB
pc_out:
  RTS

puts:
  STA PTRA
  STX PTRA+1
pu_lp:
  LDY #0
  LDA (PTRA),Y
  BEQ pu_out
  JSR putc
  INC PTRA
  BNE pu_lp
  INC PTRA+1
  JMP pu_lp
pu_out:
  RTS

; Pad the row with spaces and paint its colors from EDCOLOR at COLP.
pad_row:
  LDA #$20
  JSR putc
  LDA TMPB
  CMP #80
  BNE pad_row
  LDY #79
  LDA #EDCOLOR
pr_lp:
  STA (COLP),Y
  DEY
  BPL pr_lp
; Stash ROWG and ROWC into the text bank at ROWOFF and ROWOFF+COLOFF.
  LDA #<ROWG
  STA MMMAIN
  LDA #>ROWG
  STA MMMAIN+1
  LDA ROWOFF
  STA MMOFF
  LDA ROWOFF+1
  STA MMOFF+1
  LDA #1
  STA MMBANK
  LDA #80
  STA MMLEN
  LDA #0
  STA MMLEN+1
  STA MMCMD
  LDA #<ROWC
  STA MMMAIN
  CLC
  LDA ROWOFF
  ADC #<COLOFF
  STA MMOFF
  LDA ROWOFF+1
  ADC #>COLOFF
  STA MMOFF+1
  LDA #MMSTASH
  STA MMCMD
  RTS

; Highlight column A of row ROWOFF with EDCOLOR's nibbles swapped: stash
; one $07 color byte into the text bank.
hilite:
  CLC
  ADC ROWOFF
  STA MMOFF
  LDA ROWOFF+1
  ADC #0
  STA MMOFF+1
  CLC
  LDA MMOFF
  ADC #<COLOFF
  STA MMOFF
  LDA MMOFF+1
  ADC #>COLOFF
  STA MMOFF+1
  LDA #$07
  STA ROWC
  LDA #<ROWC
  STA MMMAIN
  LDA #>ROWC
  STA MMMAIN+1
  LDA #1
  STA MMBANK
  STA MMLEN
  LDA #0
  STA MMLEN+1
  LDA #MMSTASH
  STA MMCMD
  RTS

; Point PTRB and COLP at the row buffers and start at column 0.
row_buf:
  LDA #<ROWG
  STA PTRB
  LDA #>ROWG
  STA PTRB+1
  LDA #<ROWC
  STA COLP
  LDA #>ROWC
  STA COLP+1
  LDA #0
  STA TMPB
  RTS

status_row:
  LDA #<STROW
  STA ROWOFF
  LDA #>STROW
  STA ROWOFF+1
  JMP row_buf

draw_cmd:
  JSR status_row
  LDA CMDCH
  JSR putc
  LDX #0
dc_lp:
  CPX LINELEN
  BEQ dc_pad
  LDA LINEBUF,X
  JSR putc
  INX
  JMP dc_lp
dc_pad:
  JSR pad_row
  LDA LINELEN
  CLC
  ADC #1
  JMP hilite

redraw:
  JSR colcalc
  LDA LINE+1
  CMP TOPL+1
  BCC rd_top
  BNE rd_bot
  LDA LINE
  CMP TOPL
  BCS rd_bot
rd_top:
  LDA LINE
  STA TOPL
  LDA LINE+1
  STA TOPL+1
  JMP rd_h
rd_bot:
  LDA LINE
  SEC
  SBC TOPL
  STA TMPA
  LDA LINE+1
  SBC TOPL+1
  BNE rd_sbot
  LDA TMPA
  CMP #23
  BCC rd_h
rd_sbot:
  LDA LINE
  SEC
  SBC #22
  STA TOPL
  LDA LINE+1
  SBC #0
  STA TOPL+1
rd_h:
  LDA COLN
  CMP LEFTC
  BCS rd_h2
  STA LEFTC
  JMP rd_pos
rd_h2:
  SEC
  SBC LEFTC
  CMP #80
  BCC rd_pos
  LDA COLN
  SEC
  SBC #79
  STA LEFTC
rd_pos:
  LDA LINE
  SEC
  SBC TOPL
  STA CURY
  STA TMPA
  LDA COLN
  SEC
  SBC LEFTC
  STA CURX
rd_back:
  LDA TMPA
  BEQ rd_draw
  LDA PTRA
  BNE rb_a
  DEC PTRA+1
rb_a:
  DEC PTRA
rb_lp:
  LDA PTRA
  BNE rb_c
  LDA PTRA+1
  CMP #$20
  BEQ rb_next
rb_c:
  LDA PTRA
  SEC
  SBC #1
  STA PTRB
  LDA PTRA+1
  SBC #0
  STA PTRB+1
  LDY #0
  LDA (PTRB),Y
  CMP #$0A
  BEQ rb_next
  LDA PTRB
  STA PTRA
  LDA PTRB+1
  STA PTRA+1
  JMP rb_lp
rb_next:
  DEC TMPA
  JMP rd_back
rd_draw:
  LDA #0
  STA ROWN
rd_row:
  LDX ROWN
  LDA rowlo,X
  STA ROWOFF
  LDA rowhi,X
  STA ROWOFF+1
  JSR row_buf
  LDA LEFTC
  STA TMPA
rr_skip:
  LDA TMPA
  BEQ rr_put
  JSR lget
  BCS rr_put
  CMP #$0A
  BEQ rr_put
  JSR ladv
  DEC TMPA
  JMP rr_skip
rr_put:
  LDA #0
  STA TMPB
rr_lp:
  LDA TMPB
  CMP #80
  BEQ rr_eat
  JSR lget
  BCS rr_pad
  CMP #$0A
  BEQ rr_pad
  JSR ladv
  CMP #$20
  BCC rr_dot
  CMP #$7F
  BCC rr_ch
rr_dot:
  LDA #$2E
rr_ch:
  JSR putc
  JMP rr_lp
rr_eat:
  JSR lget
  BCS rr_pad
  CMP #$0A
  BEQ rr_pad
  JSR ladv
  JMP rr_eat
rr_pad:
  JSR lget
  BCS rr_fill
  JSR ladv
rr_fill:
  JSR pad_row
  INC ROWN
  LDA ROWN
  CMP #23
  BNE rd_row
  JSR status_row
  LDA #<PATH
  LDX #>PATH
  JSR puts
  LDA NEWF
  BEQ st_dirty
  LDA #<s_new
  LDX #>s_new
  JSR puts
st_dirty:
  LDA DIRTY
  BEQ st_line
  LDA #<s_plus
  LDX #>s_plus
  JSR puts
st_line:
  LDA #<s_line
  LDX #>s_line
  JSR puts
  LDA LINE
  CLC
  ADC #1
  STA NUMV
  LDA LINE+1
  ADC #0
  STA NUMV+1
  JSR putdec
  LDA #$20
  JSR putc
  LDA #$20
  JSR putc
  LDA MSGP+1
  BEQ st_mode
  LDA MSGP
  LDX MSGP+1
  JSR puts
  JMP st_pad
st_mode:
  LDY MODE
  BEQ st_pad
  LDA #<s_insert
  LDX #>s_insert
  DEY
  BEQ st_ins
  LDA #<s_replace
  LDX #>s_replace
st_ins:
  JSR puts
st_pad:
  JSR pad_row
  LDX CURY
  LDA rowlo,X
  STA ROWOFF
  LDA rowhi,X
  STA ROWOFF+1
  LDA CURX
  JMP hilite

; Print NUMV in decimal without leading zeros.
putdec:
  LDA #0
  STA DIGF
  LDX #0
pd_lp:
  LDA #0
  STA TMPA
pd_sub:
  LDA NUMV
  SEC
  SBC declo,X
  STA CNTR
  LDA NUMV+1
  SBC dechi,X
  BCC pd_dig
  STA NUMV+1
  LDA CNTR
  STA NUMV
  INC TMPA
  JMP pd_sub
pd_dig:
  LDA TMPA
  ORA DIGF
  BEQ pd_nx
  STA DIGF
  LDA TMPA
  ORA #$30
  JSR putc
pd_nx:
  INX
  CPX #4
  BNE pd_lp
  LDA NUMV
  ORA #$30
  JMP putc

; ---- tables ----

; The keys of normal mode: first the motions, NONCE of which take their count
; themselves, up to NREP the keys that repeat.
nkeys:
  .byte $30, $24, $47, $67, $48, $4C, $2F, $3F, $66, $74, $25
  .byte $68, $08, $6C, $15, $6A, $0E, $6B, $10, $77, $62, $6E, $4E, $65
  .byte $78, $70, $50
  .byte $69, $61, $49, $41, $6F, $4F, $64, $79, $63, $3A
  .byte $06, $02, $52, $72, $0F, $59, $75, $43, $44, $4A, $2E, 0
nlo:
  .byte <line_start, <line_end, <k_bigg, <k_g, <k_bigh, <k_bigl, <k_find, <k_find, <k_f, <k_f, <k_pct
  .byte <k_left, <k_left, <k_right, <k_right, <down, <down, <up, <up, <k_w, <k_b, <k_n, <k_bign, <k_e
  .byte <k_x, <k_p, <k_bigp
  .byte <k_ins, <k_app, <k_bigi, <k_biga, <k_o, <k_bigo, <k_op, <k_op, <k_op, <k_colon
  .byte <k_pgdn, <k_pgup, <k_bigr, <k_rch, <k_ins, <k_bigy, <k_undo, <k_bigc, <k_bigd, <k_bigj, <k_dot
nhi:
  .byte >line_start, >line_end, >k_bigg, >k_g, >k_bigh, >k_bigl, >k_find, >k_find, >k_f, >k_f, >k_pct
  .byte >k_left, >k_left, >k_right, >k_right, >down, >down, >up, >up, >k_w, >k_b, >k_n, >k_bign, >k_e
  .byte >k_x, >k_p, >k_bigp
  .byte >k_ins, >k_app, >k_bigi, >k_biga, >k_o, >k_bigo, >k_op, >k_op, >k_op, >k_colon
  .byte >k_pgdn, >k_pgup, >k_bigr, >k_rch, >k_ins, >k_bigy, >k_undo, >k_bigc, >k_bigd, >k_bigj, >k_dot
; What an operator takes with each motion: 1 whole lines, 2 also the character
; it leads to, $40 no more than this line (w), $80 also when it does not move.
nkind:
  .byte 0, $80, $81, $81, $81, $81, 0, 0, 2, $82, 2
  .byte 0, 0, 0, 0, 1, 1, 1, 1, $C0, 0, 0, 0, 2
brackets:
  .byte $28, $29, $5B, $5D, $7B, $7D

rowlo:
  .byte $00, $50, $A0, $F0, $40, $90, $E0, $30, $80, $D0, $20, $70
  .byte $C0, $10, $60, $B0, $00, $50, $A0, $F0, $40, $90, $E0, $30
rowhi:
  .byte $04, $04, $04, $04, $05, $05, $05, $06, $06, $06, $07, $07
  .byte $07, $08, $08, $08, $09, $09, $09, $09, $0A, $0A, $0A, $0B

declo:
  .byte $10, $E8, $64, $0A
dechi:
  .byte $27, $03, $00, $00

s_new:
  .text " [new]"
  .byte 0
s_plus:
  .text " [+]"
  .byte 0
s_line:
  .text "  line "
  .byte 0
s_insert:
  .text "-- INSERT --"
  .byte 0
s_replace:
  .text "-- REPLACE --"
  .byte 0
s_full:
  .text "buffer full"
  .byte 0
s_unsaved:
  .text "unsaved changes"
  .byte 0
s_unknown:
  .text "unknown command"
  .byte 0
s_nofind:
  .text "not found"
  .byte 0
s_noundo:
  .text "nothing to undo"
  .byte 0
s_norep:
  .text "nothing to repeat"
  .byte 0
s_written:
  .text "written"
  .byte 0
s_usage:
  .text "vi: missing operand"
  .byte $0D, 0
s_vi:
  .text "vi: "
  .byte 0
s_colon:
  .text ": "
  .byte 0
s_big:
  .text "file too large: "
  .byte 0
s_bytes:
  .text " bytes (limit 32768)"
  .byte 0

p10lo:
  .byte $80, $40, $A0, $10, $E8, $64, $0A, $01
p10md:
  .byte $96, $42, $86, $27, $03, $00, $00, $00
p10hi:
  .byte $98, $0F, $01, $00, $00, $00, $00, $00

; What does not fit in zero page.
CMDCH:
  .byte 0 ; the key that began the command line
PLEN:
  .byte 0 ; length of PAT, 0 for none
SDIR:
  .byte 0 ; direction of the last search: 0 forward, 1 back
WRAP:
  .byte 0
USAVED:
  .byte 0 ; 1 once this command has made the copy for u
UVALID:
  .byte 0 ; not 0 when there is one
USTATE:
  .byte 0, 0, 0, 0, 0, 0 ; its GAPS, GAPE and LINE
SALL:
  .byte 0 ; :%s
SGLOB:
  .byte 0 ; g
DELIM:
  .byte 0
RPOS:
  .byte 0 ; the new text in LINEBUF, from RPOS up to REND
REND:
  .byte 0
SUBN:
  .byte 0 ; not 0 once a line has changed
SUBL:
  .byte 0, 0 ; the last such line
SUBC:
  .byte 0 ; the column before the command
KIND:
  .byte 0 ; of the motion, from nkind
OPCNT:
  .byte 0, 0 ; the count before the operator
TRIM0:
  .byte 0 ; 1 for cw on a word
TRIM:
  .byte 0 ; 1 while only blanks came after the word
RLEN:
  .byte 0 ; keys in REC, 255 for too many
RCNT:
  .byte 0, 0 ; the count of this command
DLEN:
  .byte 0 ; keys in DOT, 0 for none
DCNT:
  .byte 0, 0
PLAYN:
  .byte 0 ; the next key of DOT, from 1, and 0 when keys are typed
