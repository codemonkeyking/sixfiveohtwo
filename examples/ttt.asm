; Tic-tac-toe: human X, computer O. RND picks who starts. Keys 1-9.
; JMP start $0C00, JMP move_o $0C03, JMP finish $0C06.
; Board $10-$18: 0 empty, 1 X, 2 O. Wins $0E X / $0F O. Hint $22.

* = $0C00
  JMP start
  JMP move_o
  JMP finish

start:
  LDX #8
  LDA #0
start_clr:
  STA $10,X
  DEX
  BPL start_clr
  STA $22
  JSR $FFE4
  LSR A
  BCC o_opens
  LDA #1
  STA $22
  JMP main_loop
o_opens:
  JSR move_o
main_loop:
  JSR draw
  JSR winner
  BNE ended
  JSR board_full
  BNE is_draw
  JSR $FD0C
  CMP #$31
  BCC main_loop
  CMP #$3A
  BCS main_loop
  SEC
  SBC #$31
  TAX
  LDA $10,X
  BNE main_loop
  LDA #1
  STA $10,X
  JSR draw
  JSR winner
  BNE ended
  JSR board_full
  BNE is_draw
  JSR move_o
  JMP main_loop

ended:
  PHA
  JSR draw
  PLA
  JMP print_result

is_draw:
  JSR draw
  JMP print_draw

finish:
  JSR draw
  JSR winner
  BNE print_result
  JMP print_draw

print_result:
  CMP #1
  BEQ print_x
  INC $0F
  LDA #<msg_o
  STA $1C
  LDA #>msg_o
  STA $1D
  JMP print_msg
print_x:
  INC $0E
  LDA #<msg_x
  STA $1C
  LDA #>msg_x
  STA $1D
  JMP print_msg

print_draw:
  LDA #<msg_draw
  STA $1C
  LDA #>msg_draw
  STA $1D
print_msg:
  LDX #36
  LDY #16
  JSR puts_xy
  JMP ask

puts_xy:
  JSR $FFED
  LDY #0
puts_ch:
  LDA ($1C),Y
  BEQ puts_done
  INY
  STY $19
  JSR $FFD2
  LDY $19
  JMP puts_ch
puts_done:
  RTS

print_at:
  PHA
  JSR $FFED
  PLA
  JSR $FFD2
  RTS

draw:
  LDA #0
  JSR $FFD8
  JSR $FFE7
  LDA #$70
  JSR $FFD8
  LDA #<title
  STA $1C
  LDA #>title
  STA $1D
  LDX #31
  LDY #1
  JSR puts_xy
  JSR draw_score
  LDA $22
  BEQ draw_board
  LDA #<msg_hint
  STA $1C
  LDA #>msg_hint
  STA $1D
  LDX #36
  LDY #3
  JSR puts_xy
draw_board:
  LDA #0
  STA $1A
draw_cells:
  LDX $1A
  LDA $10,X
  BNE draw_mark
  LDA #$70
  JSR $FFD8
  TXA
  CLC
  ADC #$31
  JMP draw_put
draw_mark:
  CMP #1
  BNE draw_o
  LDA #$10
  JSR $FFD8
  LDA #$58
  JMP draw_put
draw_o:
  LDA #$B0
  JSR $FFD8
  LDA #$4F
draw_put:
  STA $1B
  LDA cell_col,X
  PHA
  LDA cell_row,X
  TAY
  PLA
  TAX
  LDA $1B
  JSR print_at
  LDX $1A
  INX
  STX $1A
  CPX #9
  BCC draw_cells
  LDA #$70
  JSR $FFD8
  LDA #<sep
  STA $1C
  LDA #>sep
  STA $1D
  LDX #34
  LDY #10
  JSR puts_xy
  LDX #34
  LDY #12
  JSR puts_xy
  LDA #<prompt
  STA $1C
  LDA #>prompt
  STA $1D
  LDX #36
  LDY #16
  JSR puts_xy
  LDA #0
  STA $1A
draw_bars:
  LDX $1A
  LDA bar_col,X
  PHA
  LDA bar_row,X
  TAY
  PLA
  TAX
  LDA #$7C
  JSR print_at
  LDX $1A
  INX
  STX $1A
  CPX #6
  BCC draw_bars
  RTS

draw_score:
  LDA #$70
  JSR $FFD8
  LDA #<lab_x
  STA $1C
  LDA #>lab_x
  STA $1D
  LDX #66
  LDY #1
  JSR puts_xy
  LDA $0E
  LDX #68
  LDY #1
  JSR put_num
  LDA #<lab_o
  STA $1C
  LDA #>lab_o
  STA $1D
  LDX #71
  LDY #1
  JSR puts_xy
  LDA $0F
  LDX #73
  LDY #1
  JSR put_num
  RTS

put_num:
  STA $1B
  STX $23
  STY $21
  LDA $1B
  CMP #100
  BCC pn_ok
  LDA #99
pn_ok:
  LDX #0
pn_tens:
  CMP #10
  BCC pn_ones
  SEC
  SBC #10
  INX
  JMP pn_tens
pn_ones:
  PHA
  TXA
  CLC
  ADC #$30
  LDX $23
  LDY $21
  JSR print_at
  INC $23
  PLA
  CLC
  ADC #$30
  LDX $23
  LDY $21
  JSR print_at
  RTS

winner:
  LDA #0
  STA $1A
win_line:
  LDX $1A
  LDA wdat,X
  TAY
  LDA $10,Y
  STA $1B
  BEQ win_skip
  INX
  LDA wdat,X
  TAY
  LDA $10,Y
  CMP $1B
  BNE win_skip
  INX
  LDA wdat,X
  TAY
  LDA $10,Y
  CMP $1B
  BNE win_skip
  LDA $1B
  RTS
win_skip:
  LDA $1A
  CLC
  ADC #3
  STA $1A
  CMP #24
  BCC win_line
  LDA #0
  RTS

board_full:
  LDX #8
full_ck:
  LDA $10,X
  BEQ full_no
  DEX
  BPL full_ck
  LDA #1
  RTS
full_no:
  LDA #0
  RTS

move_o:
  LDA #2
  JSR find_two
  CPX #$FF
  BNE o_place
  LDA #1
  JSR find_two
  CPX #$FF
  BNE o_place
  JSR $FFE4
  AND #7
o_gmod:
  CMP #5
  BCC o_gok
  SEC
  SBC #5
  JMP o_gmod
o_gok:
  STA $1A
  LDA #5
  STA $1B
o_gloop:
  LDX $1A
  LDA goods,X
  TAX
  LDA $10,X
  BEQ o_place
  INC $1A
  LDA $1A
  CMP #5
  BCC o_gn
  LDA #0
  STA $1A
o_gn:
  DEC $1B
  BNE o_gloop
o_rnd:
  JSR $FFE4
o_mod:
  CMP #9
  BCC o_idx
  SEC
  SBC #9
  JMP o_mod
o_idx:
  TAX
  LDA $10,X
  BNE o_rnd
o_place:
  LDA #2
  STA $10,X
  RTS

find_two:
  STA $1C
  LDA #0
  STA $1A
ft_line:
  LDA #0
  STA $1D
  LDA #$FF
  STA $1E
  LDX $1A
  JSR acc_one
  INX
  JSR acc_one
  INX
  JSR acc_one
  LDA $1D
  CMP #2
  BNE ft_skip
  LDX $1E
  CPX #$FF
  BEQ ft_skip
  RTS
ft_skip:
  LDA $1A
  CLC
  ADC #3
  STA $1A
  CMP #24
  BCC ft_line
  LDX #$FF
  RTS

acc_one:
  LDA wdat,X
  TAY
  LDA $10,Y
  BNE acc_fill
  STY $1E
  RTS
acc_fill:
  CMP $1C
  BNE acc_out
  INC $1D
acc_out:
  RTS

ask:
  LDA #<msg_again
  STA $1C
  LDA #>msg_again
  STA $1D
  LDX #36
  LDY #18
  JSR puts_xy
ask_key:
  JSR $FD0C
  AND #$DF
  CMP #$59
  BNE ask_n
  JMP start
ask_n:
  CMP #$4E
  BNE ask_key
  RTS

goods:
  .byte 0, 2, 4, 6, 8
cell_row:
  .byte 9, 9, 9, 11, 11, 11, 13, 13, 13
cell_col:
  .byte 35, 39, 43, 35, 39, 43, 35, 39, 43
bar_row:
  .byte 9, 9, 11, 11, 13, 13
bar_col:
  .byte 37, 41, 37, 41, 37, 41
wdat:
  .byte 0, 1, 2, 3, 4, 5, 6, 7, 8
  .byte 0, 3, 6, 1, 4, 7, 2, 5, 8
  .byte 0, 4, 8, 2, 4, 6
title:
  .text "Example Tic Tac Toe"
  .byte 0
lab_x:
  .text "X:"
  .byte 0
lab_o:
  .text "O:"
  .byte 0
msg_hint:
  .text "X STARTS"
  .byte 0
sep:
  .text "---+---+---"
  .byte 0
prompt:
  .text "1-9"
  .byte 0
msg_x:
  .text "X WINS"
  .byte 0
msg_o:
  .text "O WINS"
  .byte 0
msg_draw:
  .text "DRAW"
  .byte 0
msg_again:
  .text "PLAY AGAIN Y/N"
  .byte 0
