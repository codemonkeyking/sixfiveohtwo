; ls.asm - list directories: ls [-al] [path...] (ADR 0151).
;
; Names go in columns on the screen (ADR 0127), and one a line into a file or a
; pipe. -l adds the type and the size, -a the names that start with a dot. One
; path, or none, is listed as it is. With more, the files come first, then each
; directory under its name.

.include "../lib/bin/tool.asm"

NUMB     = $42 ; SYSNUM8 prints $42-$44
COLN     = $50 ; SYSCOLS: names in the slots, and the longest
COLW     = $51
COLMAX   = 38  ; longest name that leaves room for two columns
MMCMD    = $0887 ; memory manager (ADR 0067)
MMSTASH  = 0
LONGF    = $C0 ; $40 -l, $80 output is not the screen; 0 means columns
LSCNT    = $C1 ; paths
LSLAST   = $C2 ; the last of them
LSLIN    = $C3 ; nonzero when the files do not fit columns
LSALL    = $C4 ; nonzero with -a
NAMEP    = $C6 ; the name of a line ($C6/$C7)

main:
  JSR args
  LDA STDSTAT
  AND #$80
  STA LONGF
  LDA #0
  STA LSCNT
  STA LSLIN
  STA LSALL
  LDX #0
ls_args:
  CPX ARGC
  BCS ls_go
  JSR ls_opt
  BNE ls_arg
ls_flag:
  INY
  LDA (PATHPTR),Y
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
  STX LSLAST
ls_next:
  INX
  BNE ls_args
ls_go:
  LDA LSCNT
  BNE ls_some
  LDA #<s_dot
  STA PATHPTR
  LDA #>s_dot
  STA PATHPTRH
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
  STA NAMEP
  LDA PATHPTRH
  STA NAMEP+1
  JMP entry

ls_some:
  CMP #1
  BNE ls_files
  LDX LSLAST      ; the only one
  JSR setpath
  JMP ls_path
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
  LDA PATHPTR
  LDX PATHPTRH
  JSR puts
  LDA #$3A
  JSR out
  JSR crout
  JSR ls_path
  JSR closer
ls_dskip:
  JSR ls_step
  BCC ls_dnext
  RTS

; PATHPTR = argument X; Z set when it is an option, and Y = 0.
ls_opt:
  JSR setpath
  LDY #0
  LDA (PATHPTR),Y
  CMP #$2D
  RTS

; Go to the first path, or from argument ARGX to the next. Carry set past the end.
; Also empties the columns.
ls_first:
  JSR ls_empty
  LDX #0
  BEQ ls_look
ls_step:
  INC ARGX
  LDX ARGX
ls_look:
  STX ARGX
  CPX ARGC
  BCS ls_srts
  JSR ls_opt
  BEQ ls_step
  CLC
ls_srts:
  RTS

; Describe the path at argument ARGX.
ls_stat:
  LDX ARGX
  JSR setpath
  JMP SYSSTAT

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
  JSR closer
  JSR openr
  BCC ls_line
  JMP fail
ls_line:
  JSR ls_get
  BEQ ls_end
  LDA #<IOBUF
  STA NAMEP
  LDA #>IOBUF
  STA NAMEP+1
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
  JSR SYSRDIR
  LDA #0
  BCS ls_end
  LDA COUNT
ls_end:
  RTS

; Print one listing line for the name at NAMEP with DFLAG and SIZE.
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
  LDA NAMEP
  LDX NAMEP+1
  JSR puts
  BIT DFLAG
  BPL en_cr
  LDA #$2F
  JSR out
en_cr:
  JMP crout

tool:
  .text "ls"
  .byte 0
s_dot:
  .text "."
  .byte 0
