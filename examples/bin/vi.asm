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
; Zero page $60-$8F belongs to vi while it runs.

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
PEND     = $71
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
NREP     = 13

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
  JSR errtext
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
  JSR SYSSCREEN
ed_loop:
  JSR redraw
  JSR KRDKEY
  STA EDKEY
  LDA #0
  STA MSGP
  STA MSGP+1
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
  LDA PEND
  BEQ nk_one
  LDX #0
  STX PEND
  JSR nk_pair
  JMP nk_clr
nk_one:
  LDA EDKEY
  CMP #$3A
  BCS nk_find0
  CMP #$31
  BCS nk_dig
  CMP #$30
  BNE nk_find0
  LDX VCOUNT
  BNE nk_dig
  LDX VCOUNT+1
  BEQ nk_find0
nk_dig:
  AND #$0F
  LDX #VCOUNT
  JMP mul10
nk_find0:
  LDX #0
nk_find:
  LDA nkeys,X
  BEQ nk_clr
  CMP EDKEY
  BEQ nk_hit
  INX
  BNE nk_find
nk_hit:
  LDA nlo,X
  STA JMPV
  LDA nhi,X
  STA JMPV+1
  LDA #1
  CPX #NREP
  BCS nk_once
  JSR cnt8
nk_once:
  STA REPT
nk_rep:
  JSR nk_call
  DEC REPT
  BNE nk_rep
  LDA PEND
  BNE nk_out
nk_clr:
  LDA #0
  STA VCOUNT
  STA VCOUNT+1
nk_out:
  RTS
nk_call:
  JMP (JMPV)

; Second key of a pair: A = the first key.
nk_pair:
  CMP #$72
  BEQ k_rch
  CMP #$79
  BNE np_same
  LDX EDKEY
  CPX #$77
  BNE np_dol
  JMP do_yw
np_dol:
  CPX #$24
  BNE np_same
  JMP do_ydol
np_same:
  CMP EDKEY
  BNE nk_out
  CMP #$67
  BNE np_d
  JMP k_gg
np_d:
  CMP #$64
  BNE np_y
  JMP do_dd
np_y:
  JMP do_yy

; r then a printable key: replace the character under the cursor.
k_rch:
  LDA EDKEY
  CMP #$20
  BCC nk_out
  CMP #$7F
  BCS nk_out
  JSR peekn
  BCS nk_out
  CMP #$0A
  BEQ nk_out
  JSR deln
  LDA EDKEY
  JSR insa
  JMP left1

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

k_pend:
  LDA EDKEY
  STA PEND
  RTS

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

do_dd:
  JSR line_start
  JSR cnt8
  STA LCOUNT
  LDA #0
  STA YLEN
  LDA #1
  STA YSET
dd_lp:
  JSR deln
  BCS dd_eof
  CMP #$0A
  BNE dd_st
  DEC LCOUNT
  BEQ dd_out
dd_st:
  LDX YLEN
  CPX #$FF
  BEQ dd_lp
  STA YANK,X
  INC YLEN
  JMP dd_lp
dd_eof:
  LDX YLEN
  BEQ dd_eof2
  LDA YANKEND,X
  CMP #$0A
  BNE dd_eof2
  DEC YLEN
dd_eof2:
  JSR delp
  BCS dd_out
  JSR decline
  JMP line_start
dd_out:
  RTS

; yy, Y: copy VCOUNT lines (at least 1) into the register as lines.
do_yy:
  JSR colcalc
  LDA COLN
  STA SCOL
  JSR line_start
  LDA #1
  STA YSET
  JSR cnt8
  JSR yank_scan
  JMP adv_col

; y$: copy to the end of the line as characters.
do_ydol:
  LDA #1
  JSR yank_scan
  JMP char_kind

; Copy bytes after the cursor into the register until the A-th LF (not
; copied), the buffer end, or 255 bytes.
yank_scan:
  STA LCOUNT
  LDA #0
  STA YLEN
  LDA GAPE
  STA PTRA
  LDA GAPE+1
  STA PTRA+1
ys_lp:
  LDA PTRA
  BNE ys_c
  LDA PTRA+1
  CMP #$A0
  BEQ ys_out
ys_c:
  LDY #0
  LDA (PTRA),Y
  CMP #$0A
  BNE ys_st
  DEC LCOUNT
  BEQ ys_out
ys_st:
  LDX YLEN
  CPX #$FF
  BEQ ys_out
  STA YANK,X
  INC YLEN
  JSR ladv
  JMP ys_lp
ys_out:
  RTS

; yw: copy up to where w (VCOUNT times) lands, not past the line end.
do_yw:
  LDA GAPS
  STA SAVEI
  LDA GAPS+1
  STA SAVEI+1
  LDA LINE
  PHA
  LDA LINE+1
  PHA
  JSR cnt8
  STA LCOUNT
yw_w:
  JSR k_w
  DEC LCOUNT
  BNE yw_w
  LDA #0
  STA YLEN
  LDA SAVEI
  STA PTRA
  LDA SAVEI+1
  STA PTRA+1
yw_cp:
  LDA PTRA
  CMP GAPS
  BNE yw_c
  LDA PTRA+1
  CMP GAPS+1
  BEQ yw_back
yw_c:
  LDY #0
  LDA (PTRA),Y
  CMP #$0A
  BEQ yw_back
  LDX YLEN
  CPX #$FF
  BEQ yw_back
  STA YANK,X
  INC YLEN
  JSR ladv
  JMP yw_cp
yw_back:
  JSR back_save
  PLA
  STA LINE+1
  PLA
  STA LINE
; A character yank that copied nothing empties the register.
char_kind:
  LDX #2
  LDA YLEN
  BNE ck_set
  LDX #0
ck_set:
  STX YSET
  RTS

; Move left until the gap start is SAVEI again.
back_save:
  LDA GAPS
  CMP SAVEI
  BNE bs_l
  LDA GAPS+1
  CMP SAVEI+1
  BEQ bs_out
bs_l:
  JSR left1
  JMP back_save
bs_out:
  RTS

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
  JMP left1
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
  JSR left1
  DEC TMPA
  JMP back_yank
by_out:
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

k_colon:
  LDA #0
  STA VCOUNT
  STA VCOUNT+1
  STA LINELEN
cm_lp:
  JSR draw_cmd
  JSR KRDKEY
  CMP #$1B
  BEQ cm_out
  CMP #$0D
  BEQ cm_exec
  CMP #$7F
  BNE cm_ch
  LDX LINELEN
  BEQ cm_out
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
cm_out:
  RTS
cm_exec:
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
  LDA LINEBUF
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
  LDA GAPS
  STA SAVEI
  LDA GAPS+1
  STA SAVEI+1
wr_mv:
  JSR right1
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
  JSR back_save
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
  JSR errtext
  JSR set_msg
  JSR back_save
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

; Print the string at A/X through KCOUT, before full screen.
cputs:
  STA PTRB
  STX PTRB+1
  LDY #0
cp_lp:
  LDA (PTRB),Y
  BEQ cp_out
  STY CNTR
  JSR KCOUT
  LDY CNTR
  INY
  BNE cp_lp
cp_out:
  RTS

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

; A/X := the message for errno A.
errtext:
  LDX #0
et_find:
  LDY ecodes,X
  BEQ et_put
  CMP ecodes,X
  BEQ et_put
  INX
  BNE et_find
et_put:
  LDA emsglo,X
  PHA
  LDA emsghi,X
  TAX
  PLA
  RTS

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
  LDA #$3A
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

nkeys:
  .byte $68, $08, $6C, $15, $6A, $0E, $6B, $10, $77, $62, $78, $70, $50
  .byte $30, $24, $67, $47, $69, $61, $49, $41, $6F, $4F, $64, $79, $3A
  .byte $06, $02, $48, $4C, $52, $72, $0F, $59, 0
nlo:
  .byte <k_left, <k_left, <k_right, <k_right, <down, <down, <up, <up
  .byte <k_w, <k_b, <k_x, <k_p, <k_bigp
  .byte <line_start, <line_end, <k_pend, <k_bigg, <k_ins, <k_app, <k_bigi, <k_biga
  .byte <k_o, <k_bigo, <k_pend, <k_pend, <k_colon
  .byte <k_pgdn, <k_pgup, <k_bigh, <k_bigl, <k_bigr, <k_pend, <k_ins, <do_yy
nhi:
  .byte >k_left, >k_left, >k_right, >k_right, >down, >down, >up, >up
  .byte >k_w, >k_b, >k_x, >k_p, >k_bigp
  .byte >line_start, >line_end, >k_pend, >k_bigg, >k_ins, >k_app, >k_bigi, >k_biga
  .byte >k_o, >k_bigo, >k_pend, >k_pend, >k_colon
  .byte >k_pgdn, >k_pgup, >k_bigh, >k_bigl, >k_bigr, >k_pend, >k_ins, >do_yy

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

ecodes:
  .byte EACCES, ENOTDIR, EISDIR, EMFILE, 0
emsglo:
  .byte <m_acces, <m_notdir, <m_isdir, <m_mfile, <m_io
emsghi:
  .byte >m_acces, >m_notdir, >m_isdir, >m_mfile, >m_io
m_acces:
  .text "Permission denied"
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
