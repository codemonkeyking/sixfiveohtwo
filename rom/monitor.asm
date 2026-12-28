; Resident hex monitor at $F000. Yield RTS at $F7F0.
; Line $0200 length $3B. Latch $27. Request $93 (not VIDMOD $28, ADR 0063).
; Addrs $29-$2C.
; Stop $2D (0 returned, 1 BRK, 2 unknown opcode, 3 break, 4 a step, 5 nothing to
; go on with) opcode $2E; a request takes in $2D whether it has an address. Operator shadow $2F-$36.
; Assemble continue $1F; next PC $20/$21.
; Input cursor (RDKCUR in the monitor extension): color pointer $90/$91,
; saved color $92. Only live while get_line waits at RDKEY.

buffer = $0200
KERNOUT = $FDED
RDKEY = $FD0C
YIELD = $F7F0
MONREQ = $93
KSCROLL = $FFEA
CURPTR = $90
CURSAV = $92
; Monitor extension jump table at $D000 (rom/monext.asm, ADR 0063/0064).
DISLIST = $D000
ASMLINE = $D003
CLSCMD = $D006
COLDCLR = $D009
ASMCONT = $D00C
RDKCUR = $D00F
DISROW = $D012
PRBUF = $D015
KTEXT = $FFC0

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
  JSR RDKCUR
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

gl_done:
crout:
  LDA #$0D
  JMP COUT

dispatch:
  LDA #0
  STA $3C
  JSR rest_empty
  BNE ds_go
  LDA #0
  STA $1F
  RTS
ds_go:
  JSR CLSCMD
  BCS ds_notcls
  JMP print_state
ds_notcls:
  JSR is_quit
  BCS ds_notq
  LDA #4
  STA MONREQ
  JMP YIELD
ds_notq:
  JSR is_r
  BCS ds_notr
  JMP print_state
ds_notr:
  JSR is_d
  BCS ds_notdcmd
  JMP cmd_d
ds_notdcmd:
  LDA #$47        ; G alone goes on
  JSR is_cmd
  BCS ds_notgs
  LDX #32
  BNE ds_run
ds_notgs:
  LDA #$53        ; S: a step
  JSR is_cmd
  BCS ds_nots
  LDX #33
  BNE ds_run
ds_nots:
  LDA #$4E        ; N: a step over a call
  JSR is_cmd
  BCS ds_notn
  LDX #34
ds_run:
  JMP cmd_run
ds_notn:
  JSR peek        ; BP: breakpoints
  JSR toupper
  CMP #$42
  BNE ds_notbp
  INC $3C
  LDA #$50
  JSR is_cmd
  BCS ds_not_p
  JMP cmd_bp
ds_not_p:
  DEC $3C
ds_notbp:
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
  JMP ASMCONT
ds_nocont:
  JSR try_range
  BCC do_dump
  JSR try_one
  BCS bad
do_dump:
  JMP dump

bad:
  LDY #S_INVALID
  JSR print_y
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

; Parse an address into $29/$2A, or the end of a range into $2B/$2C. Carry set:
; there is none. try_keep remembers the start of the line in $3F first.
try_keep:
  LDA $3C
  STA $3F
parse_addr:
  JSR parse_num
  BCS pa_rts
  LDA $3D
  STA $29
  LDA $3E
  STA $2A
pa_rts:
  RTS

parse_end:
  JSR parse_num
  BCS pa_rts
  LDA $3D
  STA $2B
  LDA $3E
  STA $2C
  RTS

parse_num:
  JSR rest_empty ; carry is set when it is
  BEQ pa_rts
  LDY $3C
  LDA buffer,Y
  CMP #$40
  BEQ pa_name
  CMP #$24
  BNE pa_go
  INC $3C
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
  BCS pa_rts
  JSR shl4
  INC $3C
  JMP pa_lp
pa_name:         ; @name: the host knows the names of the program
  LDA #36
  JSR ask
pa_end:
  LDA #0
  CMP $39        ; carry set without a digit
  RTS

parse_byte:
  JSR rest_empty
  BEQ pb_bad
  LDY $3C
  LDA buffer,Y
  CMP #$24
  BEQ pb_skip
  CMP #$30
  BNE pb_digs
  INY
  CPY $3B
  BEQ pb_digs
  LDA buffer,Y
  JSR toupper
  CMP #$58
  BNE pb_digs
pb_skip:
  INY
  STY $3C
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

; Carry clear when the word at words+X is the rest of the line.
word_at:
  LDY $3C
wa_lp:
  LDA words,X
  BEQ wa_end
  CPY $3B
  BEQ wa_no
  LDA buffer,Y
  JSR toupper
  CMP words,X
  BNE wa_no
  INX
  INY
  BNE wa_lp
wa_end:
  CPY $3B
  BNE wa_no
  CLC
  RTS
wa_no:
  SEC
  RTS

is_quit:
  LDX #W_X
  JSR word_at
  BCC iq_yes
  LDX #W_Q
  JSR word_at
  BCC iq_yes
  LDX #W_QUIT
  JSR word_at
  BCC iq_yes
  LDX #W_EXIT
  BNE word_at
iq_yes:
  RTS

is_r:
  LDX #W_R
  BNE word_at

; Carry clear and $3C behind it when the letter in A is the next word.
is_d:
  LDA #$44
is_cmd:
  STA $38
  JSR peek
  JSR toupper
  CMP $38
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

s_yes:
  STY $3C
  CLC
  RTS
flag_no:
  SEC
  RTS

; $3F keeps the line length: parse_addr's shl4 uses $38.
try_addr_g:
  LDA $3C
  STA $37
  LDA $3B
  STA $3F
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
  BCS tag_no
  JSR rest_empty
  BNE tag_no
  LDA $3F
  STA $3B
  CLC
  RTS
tag_no:
  LDA $37
  STA $3C
  LDA $3F
  STA $3B
  SEC
  RTS

try_deposit:
  JSR try_keep
  BCS td_no
  JSR peek
  CMP #$3A
  BNE td_no
  INC $3C
  JSR rest_empty
  BEQ td_no
  PHA
td_scan:
  JSR rest_empty
  BEQ td_hex
  JSR parse_byte
  BCC td_scan
  PLA
  JSR ASMLINE
td_ok:
  CLC
  RTS
td_hex:
  PLA
  STA $3C
td_lp:
  JSR rest_empty
  BEQ td_ok
  JSR parse_byte
  BCS td_no
  LDY #0
  STA ($29),Y
  INC $29
  BNE td_lp
  INC $2A
  JMP td_lp
td_no:
  LDA $3F
  STA $3C
  SEC
  RTS

try_range:
  JSR try_keep
  BCS td_no
  JSR peek
  CMP #$2E
  BNE td_no
  INC $3C
  JSR parse_end
  BCS td_no
  JSR rest_empty
  BNE td_no
  CLC
  RTS

try_one:
  JSR try_keep
  BCS td_no
  JSR rest_empty
  BNE td_no
  LDA $29
  STA $2B
  LDA $2A
  STA $2C
  CLC
  RTS

; G, S and N, whose request is in X, with an address or without.
cmd_run:
  TXA
  PHA
  JSR opt_addr
  PLA
  BCS bad_jmp
  CMP #32
  BNE do_ask
  LDX $2D
  BEQ do_ask
do_go:
  LDA #1          ; G with an address
do_ask:
  JSR ask
go_done:
  LDA $2D
  CMP #5
  BEQ bad_jmp
  JSR KTEXT
  JSR print_state
  LDA $2D
  BEQ cg_out
  CMP #4
  BEQ cg_where
  CMP #1
  BEQ cg_brk
  CMP #3
  BEQ cg_int
  LDY #S_UNK
  JSR print_y
  LDA $2E
  JSR print_hex
  JMP crout
cg_brk:
  LDY #S_BRK
  BNE cg_say
cg_int:
  LDY #S_INT
cg_say:
  JSR print_y
  JSR crout
cg_where:         ; the host wrote the registers and the place
  JSR PRBUF
  LDA $32
  STA $29
  LDA $33
  STA $2A
  JMP DISROW
cg_out:
  RTS

; BP lists the breakpoints. With an address it first sets one there, or takes it
; away.
cmd_bp:
  JSR opt_addr
  BCS bad_jmp
  LDA #35
  JSR ask
  JMP PRBUF

ask:
  STA MONREQ
  JMP YIELD

; The rest of the line may be an address: $2D = 1 and the address in $29/$2A. Carry
; set: it is something else.
opt_addr:
  LDA #0
  STA $2D
  JSR rest_empty
  CLC
  BEQ cg_out
  JSR parse_addr
  BCS cg_out
  INC $2D
  JSR rest_empty
  CLC
  BEQ cg_out
  SEC
  RTS

bad_jmp:
  JMP bad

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
  JMP DISLIST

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
  JSR hexhi
  JSR COUT
  PLA
  JSR hexlo
  JMP COUT

print_state:
  LDY #S_A
  JSR print_y
  LDA $2F
  JSR print_hex
  LDY #S_N
  JSR print_y
  LDA $30
  JSR print_dig
  LDY #S_Z
  JSR print_y
  LDA $31
  JSR print_dig
  LDY #S_PC
  JSR print_y
  LDA $33
  JSR print_hex
  LDA $32
  JSR print_hex
  LDY #S_CYC
  JSR print_y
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
  TXA
print_dig:
  ORA #$30
  JMP COUT
pc_pr:
  DEX
  STX $38
  LDA $40,X
  JSR print_dig
  LDX $38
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

; Print the string at strings+Y up to its NUL. COUT keeps Y.
py_out:
  JSR COUT
  INY
print_y:
  LDA strings,Y
  BNE py_out
  RTS

; Words and strings, and where each starts.
W_X      = 0
W_Q      = 2
W_R      = 4
W_QUIT   = 6
W_EXIT   = 11
words:
  .text "X"
  .byte 0
  .text "Q"
  .byte 0
  .text "R"
  .byte 0
  .text "QUIT"
  .byte 0
  .text "EXIT"
  .byte 0
S_INVALID = 0
S_BRK    = 18
S_INT    = 40
S_UNK    = 46
S_A      = 69
S_N      = 73
S_Z      = 77
S_PC     = 81
S_CYC    = 87
strings:
  .text "invalid command: "
  .byte 0
  .text "BRK stopped execution"
  .byte 0
  .text "break"
  .byte 0
  .text "unimplemented opcode $"
  .byte 0
  .text "A=$"
  .byte 0
  .text " N="
  .byte 0
  .text " Z="
  .byte 0
  .text " PC=$"
  .byte 0
  .text " CYC="
  .byte 0

COUT:
  STA $4F
  LDX #9
c_sv:
  LDA $00,X
  STA $50,X
  DEX
  BPL c_sv
  LDA $4F
  JSR KERNOUT
  LDX #9
c_rs:
  LDA $50,X
  STA $00,X
  DEX
  BPL c_rs
  LDA $4F
  RTS

; Shared routines for the monitor extension, the shell and its loader at
; fixed addresses (ADR 0109). They keep X and Y. HEXHI: A = a byte -> A = the
; ASCII of its high nibble. HEXLO: A = a byte -> A = the ASCII of its low
; nibble. HEXVAL: A = a character -> A = its hex value with carry clear, or
; carry set when it is not a hex digit (lower case accepted). TOUPPER: A = a
; character -> A = its upper case.
* = $F7C0
  JMP hexhi
  JMP hexlo
  JMP hexval
  JMP toupper
hexhi:
  LSR A
  LSR A
  LSR A
  LSR A
hexlo:
  AND #$0F
  CMP #10
  BCC hn_dig
  ADC #6
hn_dig:
  ADC #$30
  RTS

* = $F7F0
  RTS
