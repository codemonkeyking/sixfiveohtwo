; Tic-tac-toe: human X, computer O. RANDOM picks who starts. Keys 1-9.
; JMP start $0C00, JMP move_o $0C03, JMP finish $0C06.
; Board cells: EMPTY, MARK_X, MARK_O. Three-letter names cannot EQU.

CHROUT = $FFD2
SETCOL = $FFD8
PLOT = $FFED
RDKEY = $FD0C
RANDOM = $FFE4
SCRCLS = $FFE7

wins_x = $0E
wins_o = $0F
board = $10
tmp_y = $19
slot = $1A
glyph = $1B
strlo = $1C
want = $1C
strhi = $1D
matches = $1D
hole = $1E
num_y = $21
hint = $22
num_x = $23

EMPTY = 0
MARK_X = 1
MARK_O = 2
CELLS = 9
LAST = 8
GOODS = 5
BARS = 6
WBYTES = 24
NONE = $FF
GOOD_MASK = 7
UPPER = $DF

COL_BLACK = 0
COL_GRAY = $70
COL_RED = $10
COL_YELLOW = $B0

GLYPH_X = $58
GLYPH_O = $4F
GLYPH_BAR = $7C
ASCII_0 = $30
KEY_1 = $31
KEY_COLON = $3A
KEY_Y = $59
KEY_N = $4E

TITLE_X = 31
TITLE_Y = 1
HINT_X = 36
HINT_Y = 3
SEP_X = 34
SEP_Y1 = 10
SEP_Y2 = 12
MSG_X = 36
MSG_Y = 16
AGAIN_Y = 18
LABX_X = 66
NUMX_X = 68
LABO_X = 71
NUMO_X = 73
SCORE_Y = 1

.macro ldptr addr
  LDA #<addr
  STA strlo
  LDA #>addr
  STA strhi
.endmacro

* = $0C00
  JMP start
  JMP move_o
  JMP finish

; Clear the board, pick who opens, then play until a line or a full grid.
start:
  LDX #LAST
  LDA #EMPTY
start_clr:
  STA board,X
  DEX
  BPL start_clr
  STA hint
  JSR RANDOM
  LSR A
  BCC o_opens
  LDA #MARK_X
  STA hint
  JMP main_loop
o_opens:
  JSR move_o
main_loop:
  JSR draw
  JSR winner
  BNE ended
  JSR board_full
  BNE is_draw
  JSR RDKEY
  CMP #KEY_1
  BCC main_loop
  CMP #KEY_COLON
  BCS main_loop
  SEC
  SBC #KEY_1
  TAX
  LDA board,X
  BNE main_loop
  LDA #MARK_X
  STA board,X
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

; Host test entry: draw the current board and name the result.
finish:
  JSR draw
  JSR winner
  BNE print_result
  JMP print_draw

; A is MARK_X or MARK_O. Bump that score, print the line, then ask Y/N.
print_result:
  CMP #MARK_X
  BEQ print_x
  INC wins_o
  ldptr msg_o
  JMP print_msg
print_x:
  INC wins_x
  ldptr msg_x
  JMP print_msg

print_draw:
  ldptr msg_draw
print_msg:
  LDX #MSG_X
  LDY #MSG_Y
  JSR puts_xy
  JMP ask

; strlo/strhi is a NUL-terminated string. X,Y is the PLOT origin.
puts_xy:
  JSR PLOT
  LDY #0
puts_ch:
  LDA (strlo),Y
  BEQ puts_done
  INY
  STY tmp_y
  JSR CHROUT
  LDY tmp_y
  JMP puts_ch
puts_done:
  RTS

; A is the glyph. X,Y is the cell.
print_at:
  PHA
  JSR PLOT
  PLA
  JSR CHROUT
  RTS

; CLS, title, scores, optional X STARTS hint, numbered grid, prompt.
draw:
  LDA #COL_BLACK
  JSR SETCOL
  JSR SCRCLS
  LDA #COL_GRAY
  JSR SETCOL
  ldptr title
  LDX #TITLE_X
  LDY #TITLE_Y
  JSR puts_xy
  JSR draw_score
  LDA hint
  BEQ draw_board
  ldptr msg_hint
  LDX #HINT_X
  LDY #HINT_Y
  JSR puts_xy
draw_board:
  LDA #0
  STA slot
draw_cells:
  LDX slot
  LDA board,X
  BNE draw_mark
  LDA #COL_GRAY
  JSR SETCOL
  TXA
  CLC
  ADC #KEY_1
  JMP draw_put
draw_mark:
  CMP #MARK_X
  BNE draw_o
  LDA #COL_RED
  JSR SETCOL
  LDA #GLYPH_X
  JMP draw_put
draw_o:
  LDA #COL_YELLOW
  JSR SETCOL
  LDA #GLYPH_O
draw_put:
  STA glyph
  LDA cell_col,X
  PHA
  LDA cell_row,X
  TAY
  PLA
  TAX
  LDA glyph
  JSR print_at
  LDX slot
  INX
  STX slot
  CPX #CELLS
  BCC draw_cells
  LDA #COL_GRAY
  JSR SETCOL
  ldptr sep
  LDX #SEP_X
  LDY #SEP_Y1
  JSR puts_xy
  LDX #SEP_X
  LDY #SEP_Y2
  JSR puts_xy
  ldptr prompt
  LDX #MSG_X
  LDY #MSG_Y
  JSR puts_xy
  LDA #0
  STA slot
draw_bars:
  LDX slot
  LDA bar_col,X
  PHA
  LDA bar_row,X
  TAY
  PLA
  TAX
  LDA #GLYPH_BAR
  JSR print_at
  LDX slot
  INX
  STX slot
  CPX #BARS
  BCC draw_bars
  RTS

; Upper-right running totals. Two digits, cap at 99.
draw_score:
  LDA #COL_GRAY
  JSR SETCOL
  ldptr lab_x
  LDX #LABX_X
  LDY #SCORE_Y
  JSR puts_xy
  LDA wins_x
  LDX #NUMX_X
  LDY #SCORE_Y
  JSR put_num
  ldptr lab_o
  LDX #LABO_X
  LDY #SCORE_Y
  JSR puts_xy
  LDA wins_o
  LDX #NUMO_X
  LDY #SCORE_Y
  JSR put_num
  RTS

; A is the count. X,Y is the tens digit cell; ones is the next column.
put_num:
  STA glyph
  STX num_x
  STY num_y
  LDA glyph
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
  ADC #ASCII_0
  LDX num_x
  LDY num_y
  JSR print_at
  INC num_x
  PLA
  CLC
  ADC #ASCII_0
  LDX num_x
  LDY num_y
  JSR print_at
  RTS

; A = MARK_X, MARK_O, or EMPTY if no line.
winner:
  LDA #0
  STA slot
win_line:
  LDX slot
  LDA wdat,X
  TAY
  LDA board,Y
  STA glyph
  BEQ win_skip
  INX
  LDA wdat,X
  TAY
  LDA board,Y
  CMP glyph
  BNE win_skip
  INX
  LDA wdat,X
  TAY
  LDA board,Y
  CMP glyph
  BNE win_skip
  LDA glyph
  RTS
win_skip:
  LDA slot
  CLC
  ADC #3
  STA slot
  CMP #WBYTES
  BCC win_line
  LDA #EMPTY
  RTS

board_full:
  LDX #LAST
full_ck:
  LDA board,X
  BEQ full_no
  DEX
  BPL full_ck
  LDA #MARK_X
  RTS
full_no:
  LDA #EMPTY
  RTS

; Win, then block, then a random corner/center, then any empty cell.
move_o:
  LDA #MARK_O
  JSR find_two
  CPX #NONE
  BNE o_place
  LDA #MARK_X
  JSR find_two
  CPX #NONE
  BNE o_place
  JSR RANDOM
  AND #GOOD_MASK
o_gmod:
  CMP #GOODS
  BCC o_gok
  SEC
  SBC #GOODS
  JMP o_gmod
o_gok:
  STA slot
  LDA #GOODS
  STA glyph
o_gloop:
  LDX slot
  LDA goods,X
  TAX
  LDA board,X
  BEQ o_place
  INC slot
  LDA slot
  CMP #GOODS
  BCC o_gn
  LDA #0
  STA slot
o_gn:
  DEC glyph
  BNE o_gloop
o_rnd:
  JSR RANDOM
o_mod:
  CMP #CELLS
  BCC o_cell
  SEC
  SBC #CELLS
  JMP o_mod
o_cell:
  TAX
  LDA board,X
  BNE o_rnd
o_place:
  LDA #MARK_O
  STA board,X
  RTS

; A is the mark to count. X = empty cell of a line with two of that mark, or NONE.
find_two:
  STA want
  LDA #0
  STA slot
ft_line:
  LDA #0
  STA matches
  LDA #NONE
  STA hole
  LDX slot
  JSR acc_one
  INX
  JSR acc_one
  INX
  JSR acc_one
  LDA matches
  CMP #2
  BNE ft_skip
  LDX hole
  CPX #NONE
  BEQ ft_skip
  RTS
ft_skip:
  LDA slot
  CLC
  ADC #3
  STA slot
  CMP #WBYTES
  BCC ft_line
  LDX #NONE
  RTS

acc_one:
  LDA wdat,X
  TAY
  LDA board,Y
  BNE acc_fill
  STY hole
  RTS
acc_fill:
  CMP want
  BNE acc_out
  INC matches
acc_out:
  RTS

; Y restarts; N RTS. Other keys stay here.
ask:
  ldptr msg_again
  LDX #MSG_X
  LDY #AGAIN_Y
  JSR puts_xy
ask_key:
  JSR RDKEY
  AND #UPPER
  CMP #KEY_Y
  BNE ask_n
  JMP start
ask_n:
  CMP #KEY_N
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
