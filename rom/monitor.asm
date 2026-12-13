; Resident hex monitor at $F000. Yield RTS at $F7F0.
; Line $0200 length $3B. Latch $27. Request $28. Addrs $29-$2C.
; E path jumps to the resident editor at $E400 (ADR 0059).
; A path (request 11) assembles a host .asm file; RUN path (request 12)
; assembles and runs it, then reports like GO. $2D = $FF: nothing ran.
; After a program ran, RUN resets PACKCOL to MONCOL and starts a new line
; when CURCOL is not 0 (run_reset).
; Stop $2D opcode $2E. Operator shadow $2F-$36.
; Assemble continue $1F; next PC $20/$21.
; Input cursor (rdkey_cur, below $F000): color pointer $90/$91, saved
; color $92. Only live while get_line waits at RDKEY.

buffer = $0200
KERNOUT = $FDED
RDKEY = $FD0C
YIELD = $F7F0
KSCROLL = $FFEA
CURPTR = $90
CURSAV = $92
EDITOR = $E400
MONCOL = $70

* = $F000
monitor:
  LDA $1F
  BNE mon_line
  JSR prompt
mon_line:
  JSR get_line
  JSR dispatch
  JMP monitor

prompt:
  LDA #$2A
  JSR COUT
  LDA #$20
  JMP COUT

get_line:
  LDA #0
  STA $3B
gl_rd:
  JSR rdkey_cur
  CMP #$0D
  BEQ gl_done
  CMP #$08
  BEQ gl_bs
  CMP #$7F
  BEQ gl_bs
  LDY $3B
  CPY #$FF
  BEQ gl_rd
  STA buffer,Y
  INC $3B
  JSR COUT
  JMP gl_rd
gl_bs:
  LDA $3B
  BEQ gl_rd
  DEC $3B
  LDA #$08
  JSR COUT
  LDA #$20
  JSR COUT
  LDA #$08
  JSR COUT
  JMP gl_rd

; After RUN: restore the monitor text color, then CR unless at column 0.
run_reset:
  LDA #MONCOL
  STA $26
  LDA $24
  BNE crout
  RTS

gl_done:
crout:
  LDA #$0D
  JMP COUT

dispatch:
  LDA #0
  STA $3C
  JSR skipsp
  LDA $3C
  CMP $3B
  BNE ds_go
  LDA #0
  STA $1F
  RTS
ds_go:
  JSR is_quit
  BCS ds_notq
  LDA #4
  STA $28
  JMP YIELD
ds_notq:
  JSR is_run
  BCS ds_notrun
  JMP cmd_run
ds_notrun:
  JSR is_a
  BCS ds_nota
  JMP cmd_a
ds_nota:
  JSR is_r
  BCS ds_notr
  JMP print_state
ds_notr:
  JSR is_s
  BCS ds_nots
  JMP cmd_s
ds_nots:
  JSR is_lcmd
  BCS ds_notl
  JMP cmd_l
ds_notl:
  JSR is_e
  BCS ds_note
  JMP cmd_e
ds_note:
  JSR is_d
  BCS ds_notdcmd
  JMP cmd_d
ds_notdcmd:
  JSR is_g_only
  BCS ds_notge
  JMP bad
ds_notge:
  JSR is_g_space
  BCS ds_notgs
  JMP cmd_g
ds_notgs:
  JSR try_addr_g
  BCS ds_notag
  JMP do_go
ds_notag:
  JSR try_deposit
  BCS ds_notd
  RTS
ds_notd:
  LDA $1F
  BEQ ds_nocont
  LDA $20
  STA $29
  LDA $21
  STA $2A
  LDA #6
  STA $28
  JMP YIELD
ds_nocont:
  JSR try_range
  BCS ds_notrng
  JMP dump
ds_notrng:
  JSR try_one
  BCC do_dump
  JMP bad
do_dump:
  JMP dump

bad:
  LDA #<s_invalid
  LDX #>s_invalid
  JSR print_ax
  LDY #0
bd_line:
  CPY $3B
  BEQ bd_cr
  LDA buffer,Y
  STY $37
  JSR COUT
  LDY $37
  INY
  JMP bd_line
bd_cr:
  JMP crout

skipsp:
  LDY $3C
sk_lp:
  CPY $3B
  BEQ sk_out
  LDA buffer,Y
  CMP #$20
  BNE sk_out
  INY
  JMP sk_lp
sk_out:
  STY $3C
  RTS

peek:
  LDY $3C
  CPY $3B
  BCC pk_ok
  LDA #0
  RTS
pk_ok:
  LDA buffer,Y
  RTS

toupper:
  CMP #$61
  BCC tu_out
  CMP #$7B
  BCS tu_out
  EOR #$20
tu_out:
  RTS

hexval:
  JSR toupper
  CMP #$30
  BCC hv_no
  CMP #$3A
  BCC hv_dec
  CMP #$41
  BCC hv_no
  CMP #$47
  BCS hv_no
  SEC
  SBC #$37
  CLC
  RTS
hv_dec:
  SEC
  SBC #$30
  CLC
  RTS
hv_no:
  SEC
  RTS

shl4:
  STA $38
  LDX #4
sh_lp:
  ASL $3D
  ROL $3E
  DEX
  BNE sh_lp
  LDA $3D
  ORA $38
  STA $3D
  RTS

parse_addr:
  JSR skipsp
  LDY $3C
  CPY $3B
  BEQ pa_fail
  LDA buffer,Y
  CMP #$24
  BNE pa_go
  INY
  STY $3C
pa_go:
  LDA #0
  STA $3D
  STA $3E
  STA $39
pa_lp:
  LDY $3C
  CPY $3B
  BEQ pa_end
  LDA buffer,Y
  JSR hexval
  BCS pa_end
  INC $39
  LDX $39
  CPX #5
  BCS pa_fail
  JSR shl4
  INC $3C
  JMP pa_lp
pa_end:
  LDA $39
  BEQ pa_fail
  LDA $3D
  STA $29
  LDA $3E
  STA $2A
  CLC
  RTS
pa_fail:
  SEC
  RTS

parse_end:
  JSR skipsp
  LDY $3C
  CPY $3B
  BEQ pe_fail
  LDA buffer,Y
  CMP #$24
  BNE pe_go
  INY
  STY $3C
pe_go:
  LDA #0
  STA $3D
  STA $3E
  STA $39
pe_lp:
  LDY $3C
  CPY $3B
  BEQ pe_end
  LDA buffer,Y
  JSR hexval
  BCS pe_end
  INC $39
  LDX $39
  CPX #5
  BCS pe_fail
  JSR shl4
  INC $3C
  JMP pe_lp
pe_end:
  LDA $39
  BEQ pe_fail
  LDA $3D
  STA $2B
  LDA $3E
  STA $2C
  CLC
  RTS
pe_fail:
  SEC
  RTS

parse_byte:
  JSR skipsp
  LDY $3C
  CPY $3B
  BNE pb_have
  SEC
  RTS
pb_have:
  LDA buffer,Y
  CMP #$24
  BNE pb_0x
  INY
  STY $3C
  JMP pb_digs
pb_0x:
  CMP #$30
  BNE pb_digs
  INY
  CPY $3B
  BEQ pb_nx
  LDA buffer,Y
  JSR toupper
  CMP #$58
  BNE pb_nx
  INY
  STY $3C
  JMP pb_digs
pb_nx:
  LDY $3C
pb_digs:
  LDA #0
  STA $3D
  STA $39
pb_lp:
  LDY $3C
  CPY $3B
  BEQ pb_end
  LDA buffer,Y
  CMP #$2C
  BEQ pb_end
  CMP #$20
  BEQ pb_end
  JSR hexval
  BCS pb_bad
  STA $38
  INC $39
  LDA $39
  CMP #3
  BCS pb_bad
  LDA $3D
  ASL A
  ASL A
  ASL A
  ASL A
  ORA $38
  STA $3D
  INC $3C
  JMP pb_lp
pb_end:
  LDA $39
  BEQ pb_bad
  LDY $3C
  CPY $3B
  BEQ pb_ok
  LDA buffer,Y
  CMP #$2C
  BNE pb_ok
  INC $3C
pb_ok:
  LDA $3D
  CLC
  RTS
pb_bad:
  SEC
  RTS

rest_empty:
  JSR skipsp
  LDA $3C
  CMP $3B
  RTS

word_at:
  STA $22
  STX $23
  LDY $3C
wa_lp:
  LDX #0
  LDA ($22,X)
  BEQ wa_end
  STA $38
  CPY $3B
  BEQ wa_no
  LDA buffer,Y
  JSR toupper
  CMP $38
  BNE wa_no
  INY
  INC $22
  BNE wa_lp
  INC $23
  JMP wa_lp
wa_end:
  CPY $3B
  BNE wa_no
  CLC
  RTS
wa_no:
  SEC
  RTS

is_quit:
  LDA #<w_x
  LDX #>w_x
  JSR word_at
  BCC iq_yes
  LDA #<w_q
  LDX #>w_q
  JSR word_at
  BCC iq_yes
  LDA #<w_quit
  LDX #>w_quit
  JSR word_at
  BCC iq_yes
  LDA #<w_exit
  LDX #>w_exit
  JMP word_at
iq_yes:
  RTS

is_r:
  LDA #<w_r
  LDX #>w_r
  JMP word_at

is_g_only:
  LDA #<w_g
  LDX #>w_g
  JMP word_at

; A followed by a space; a bare A still examines $000A.
is_a:
  JSR peek
  JSR toupper
  CMP #$41
  BNE flag_no
  LDY $3C
  INY
  CPY $3B
  BEQ flag_no
  LDA buffer,Y
  CMP #$20
  BNE flag_no
  STY $3C
  CLC
  RTS

; RUN alone or followed by a space.
is_run:
  LDY $3C
  LDX #0
ir_lp:
  CPY $3B
  BEQ flag_no
  LDA buffer,Y
  JSR toupper
  CMP w_run,X
  BNE flag_no
  INY
  INX
  CPX #3
  BNE ir_lp
  CPY $3B
  BEQ s_yes
  LDA buffer,Y
  CMP #$20
  BNE flag_no
  JMP s_yes

is_s:
  JSR peek
  JSR toupper
  CMP #$53
  BNE flag_no
  LDY $3C
  INY
  CPY $3B
  BEQ s_yes
  LDA buffer,Y
  CMP #$20
  BNE flag_no
s_yes:
  STY $3C
  CLC
  RTS
flag_no:
  SEC
  RTS

is_lcmd:
  JSR peek
  JSR toupper
  CMP #$4C
  BNE flag_no
  LDY $3C
  INY
  CPY $3B
  BEQ s_yes
  LDA buffer,Y
  CMP #$20
  BNE flag_no
  STY $3C
  CLC
  RTS

is_e:
  JSR peek
  JSR toupper
  CMP #$45
  BNE flag_no
  LDY $3C
  INY
  CPY $3B
  BEQ s_yes
  LDA buffer,Y
  CMP #$20
  BNE flag_no
  STY $3C
  CLC
  RTS

is_d:
  JSR peek
  JSR toupper
  CMP #$44
  BNE flag_no
  LDY $3C
  INY
  CPY $3B
  BEQ s_yes
  LDA buffer,Y
  CMP #$20
  BNE flag_no
  STY $3C
  CLC
  RTS

is_g_space:
  JSR peek
  JSR toupper
  CMP #$47
  BNE flag_no
  LDY $3C
  INY
  CPY $3B
  BEQ flag_no
  LDA buffer,Y
  CMP #$20
  BNE flag_no
  STY $3C
  CLC
  RTS

try_addr_g:
  LDA $3C
  STA $37
  LDA $3B
  STA $38
  BEQ tag_no
  CMP #1
  BEQ tag_no
  TAY
  DEY
  LDA buffer,Y
  JSR toupper
  CMP #$47
  BNE tag_no
  STY $3B
  JSR parse_addr
  BCS tag_fail
  JSR rest_empty
  BNE tag_fail
  LDA $38
  STA $3B
  CLC
  RTS
tag_fail:
  LDA $38
  STA $3B
tag_no:
  LDA $37
  STA $3C
  LDA $38
  STA $3B
  SEC
  RTS

try_deposit:
  LDA $3C
  STA $3F
  JSR parse_addr
  BCS td_no
  JSR peek
  CMP #$3A
  BNE td_no
  INC $3C
  JSR skipsp
  LDA $3C
  CMP $3B
  BEQ td_no
  LDA $3C
  PHA
td_scan:
  JSR skipsp
  LDA $3C
  CMP $3B
  BEQ td_hex
  JSR parse_byte
  BCS td_asm
  JMP td_scan
td_hex:
  PLA
  STA $3C
td_lp:
  JSR skipsp
  LDA $3C
  CMP $3B
  BEQ td_ok
  JSR parse_byte
  BCS td_no
  LDY #0
  STA ($29),Y
  INC $29
  BNE td_lp
  INC $2A
  JMP td_lp
td_ok:
  CLC
  RTS
td_asm:
  PLA
  LDA #6
  STA $28
  JSR YIELD
  CLC
  RTS
td_no:
  LDA $3F
  STA $3C
  SEC
  RTS

try_range:
  LDA $3C
  STA $3F
  JSR parse_addr
  BCS tr_no
  JSR peek
  CMP #$2E
  BNE tr_no
  INC $3C
  JSR parse_end
  BCS tr_no
  JSR rest_empty
  BNE tr_no
  CLC
  RTS
tr_no:
  LDA $3F
  STA $3C
  SEC
  RTS

try_one:
  LDA $3C
  STA $3F
  JSR parse_addr
  BCS to_no
  JSR rest_empty
  BNE to_no
  LDA $29
  STA $2B
  LDA $2A
  STA $2C
  CLC
  RTS
to_no:
  LDA $3F
  STA $3C
  SEC
  RTS

cmd_g:
  JSR parse_addr
  BCS bad_jmp
  JSR rest_empty
  BNE bad_jmp
do_go:
  LDA #1
  STA $28
  JSR YIELD
go_done:
  JSR print_state
  LDA $2D
  BEQ cg_out
  CMP #1
  BEQ cg_brk
  CMP #3
  BEQ cg_int
  JMP cg_unk
cg_brk:
  LDA #<s_brk
  LDX #>s_brk
  JSR print_ax
  JMP crout
cg_int:
  LDA #<s_int
  LDX #>s_int
  JSR print_ax
  JMP crout
cg_unk:
  LDA #<s_unk
  LDX #>s_unk
  JSR print_ax
  LDA $2E
  JSR print_hex
  JMP crout
cg_out:
  RTS

bad_jmp:
  JMP bad

cmd_s:
  JSR parse_addr
  BCS bad_jmp
  JSR peek
  CMP #$2E
  BNE bad_jmp
  INC $3C
  JSR parse_end
  BCS bad_jmp
  JSR skipsp
  LDA $3C
  CMP $3B
  BEQ bad_jmp
  LDA #2
  STA $28
  JMP YIELD

cmd_l:
  JSR parse_addr
  BCS bad_jmp
  JSR skipsp
  LDA $3C
  CMP $3B
  BEQ bad_jmp
  LDA #3
  STA $28
  JMP YIELD

cmd_e:
  JSR skipsp
  LDA $3C
  CMP $3B
  BEQ bad_jmp
  JMP EDITOR

cmd_d:
  JSR parse_addr
  BCS bad_jmp
  JSR peek
  CMP #$2E
  BNE d_one
  INC $3C
  JSR parse_end
  BCS bad_jmp
  JSR rest_empty
  BNE bad_jmp
  JMP d_go
d_one:
  JSR rest_empty
  BNE bad_jmp
  LDA $29
  STA $2B
  LDA $2A
  STA $2C
d_go:
  LDA #5
  STA $28
  JMP YIELD

dump:
  JSR range_len
dump_row:
  LDA $3D
  ORA $3E
  ORA $3F
  BEQ dump_out
  LDA $29
  STA $22
  LDA $2A
  STA $23
  LDX #0
dr_copy:
  LDA $3D
  ORA $3E
  ORA $3F
  BEQ dr_copied
  CPX #8
  BEQ dr_copied
  LDY #0
  LDA ($29),Y
  STA $40,X
  JSR dec_rem
  INC $29
  BNE dr_c1
  INC $2A
dr_c1:
  INX
  JMP dr_copy
dr_copied:
  STX $39
  LDA #$24
  JSR COUT
  LDA $23
  JSR print_hex
  LDA $22
  JSR print_hex
  LDA #$3A
  JSR COUT
  LDA #$20
  JSR COUT
  LDX #0
dr_pr:
  CPX $39
  BEQ dr_cr
  LDA $40,X
  STX $37
  JSR print_hex
  LDX $37
  INX
  CPX $39
  BEQ dr_cr
  LDA #$20
  STX $37
  JSR COUT
  LDX $37
  JMP dr_pr
dr_cr:
  JSR crout
  JMP dump_row
dump_out:
  RTS

dec_rem:
  LDA $3D
  BNE dc1
  LDA $3E
  BNE dc2
  DEC $3F
dc2:
  DEC $3E
dc1:
  DEC $3D
  RTS

range_len:
  LDA #0
  STA $3F
  LDA $2B
  CMP $29
  LDA $2C
  SBC $2A
  BCC rl_wrap
  LDA $2B
  SEC
  SBC $29
  STA $3D
  LDA $2C
  SBC $2A
  STA $3E
  INC $3D
  BNE rl_out
  INC $3E
  BNE rl_out
  INC $3F
rl_out:
  RTS
rl_wrap:
  LDA #0
  SEC
  SBC $29
  STA $3D
  LDA #0
  SBC $2A
  STA $3E
  CLC
  LDA $3D
  ADC $2B
  STA $3D
  LDA $3E
  ADC $2C
  STA $3E
  LDA #0
  ADC #0
  STA $3F
  INC $3D
  BNE rl_out
  INC $3E
  BNE rl_out
  INC $3F
  RTS

print_hex:
  PHA
  LSR A
  LSR A
  LSR A
  LSR A
  JSR ph_nib
  PLA
ph_nib:
  AND #$0F
  CLC
  ADC #$30
  CMP #$3A
  BCC ph_out
  ADC #6
ph_out:
  JMP COUT

print_state:
  LDA #$41
  JSR COUT
  LDA #$3D
  JSR COUT
  LDA #$24
  JSR COUT
  LDA $2F
  JSR print_hex
  LDA #$20
  JSR COUT
  LDA #$4E
  JSR COUT
  LDA #$3D
  JSR COUT
  LDA $30
  CLC
  ADC #$30
  JSR COUT
  LDA #$20
  JSR COUT
  LDA #$5A
  JSR COUT
  LDA #$3D
  JSR COUT
  LDA $31
  CLC
  ADC #$30
  JSR COUT
  LDA #$20
  JSR COUT
  LDA #$50
  JSR COUT
  LDA #$43
  JSR COUT
  LDA #$3D
  JSR COUT
  LDA #$24
  JSR COUT
  LDA $33
  JSR print_hex
  LDA $32
  JSR print_hex
  LDA #$20
  JSR COUT
  LDA #$43
  JSR COUT
  LDA #$59
  JSR COUT
  LDA #$43
  JSR COUT
  LDA #$3D
  JSR COUT
  JSR print_cyc
  JMP crout

print_cyc:
  LDA $34
  STA $3D
  LDA $35
  STA $3E
  LDA $36
  STA $3F
  LDX #0
pc_div:
  LDA $3D
  ORA $3E
  ORA $3F
  BEQ pc_done
  CPX #8
  BCS pc_done
  JSR div10
  STA $40,X
  INX
  JMP pc_div
pc_done:
  CPX #0
  BNE pc_pr
  LDA #$30
  JMP COUT
pc_pr:
  DEX
  STX $38
  LDA $40,X
  CLC
  ADC #$30
  JSR COUT
  LDX $38
  CPX #0
  BNE pc_pr
  RTS

div10:
  LDA #0
  STA $37
  LDY #24
d10:
  ASL $3D
  ROL $3E
  ROL $3F
  ROL $37
  LDA $37
  CMP #10
  BCC d10s
  SBC #10
  STA $37
  INC $3D
d10s:
  DEY
  BNE d10
  LDA $37
  RTS

; C=1 when no path follows the command word.
file_arg:
  JSR skipsp
  LDA $3C
  CMP $3B
  RTS

cmd_a:
  JSR file_arg
  BCS fa_bad
  LDA #11
  STA $28
  JMP YIELD

cmd_run:
  JSR file_arg
  BCS fa_bad
  LDA #12
  STA $28
  JSR YIELD
  LDA $2D
  CMP #$FF
  BEQ run_out
  JSR run_reset
  JMP go_done
run_out:
  RTS
fa_bad:
  JMP bad

print_ax:
  STA $22
  STX $23
ps_lp:
  LDX #0
  LDA ($22,X)
  BEQ ps_out
  JSR COUT
  INC $22
  BNE ps_lp
  INC $23
  JMP ps_lp
ps_out:
  RTS

w_x:
  .text "X"
  .byte 0
w_q:
  .text "Q"
  .byte 0
w_r:
  .text "R"
  .byte 0
w_g:
  .text "G"
  .byte 0
w_run:
  .text "RUN"
  .byte 0
w_quit:
  .text "QUIT"
  .byte 0
w_exit:
  .text "EXIT"
  .byte 0
s_invalid:
  .text "invalid command: "
  .byte 0
s_brk:
  .text "BRK stopped execution"
  .byte 0
s_int:
  .text "break"
  .byte 0
s_unk:
  .text "unimplemented opcode $"
  .byte 0

COUT:
  STA $4F
  LDX #0
c_sv:
  LDA $00,X
  STA $50,X
  INX
  CPX #10
  BNE c_sv
  LDA $4F
  JSR KERNOUT
  LDX #0
c_rs:
  LDA $50,X
  STA $00,X
  INX
  CPX #10
  BNE c_rs
  LDA $4F
  RTS

* = $F7F0
  RTS

; RDKEY with a cursor. The main segment is full, so this sits in the free
; space between the editor image and $F000. Save the color at CURCOL,
; CURROW, store PACKCOL with its nibbles swapped, wait in RDKEY, then put
; the color back and return the key in A. Row 24 (after a wrap) scrolls
; first, as CHROUT would on its next write.
* = $EFAD
rdkey_cur:
  LDA $25
  CMP #24
  BCC rc_row
  JSR KSCROLL
  LDA #23
  STA $25
rc_row:
  ASL A
  ASL A
  CLC
  ADC $25
  STA CURPTR
  LDA #0
  STA CURPTR+1
  ASL CURPTR
  ROL CURPTR+1
  ASL CURPTR
  ROL CURPTR+1
  ASL CURPTR
  ROL CURPTR+1
  ASL CURPTR
  ROL CURPTR+1
  CLC
  LDA CURPTR
  ADC $24
  STA CURPTR
  LDA CURPTR+1
  ADC #$D8
  STA CURPTR+1
  LDY #0
  LDA (CURPTR),Y
  STA CURSAV
  LDA $26
  ASL A
  ADC #$80
  ROL A
  ASL A
  ADC #$80
  ROL A
  STA (CURPTR),Y
  JSR RDKEY
  PHA
  LDY #0
  LDA CURSAV
  STA (CURPTR),Y
  PLA
  RTS
