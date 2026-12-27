; play.asm — play a .wav or MP3 file: play file (ADR 0122, 0126).
;
; Runs from the OS shell as /bin/play. KWAVPLAY starts the file and the sound
; device plays it by itself. A sound ends with its program, so play then waits
; for the end, showing a frame 60 times a second to look for a key, which
; stops it. The rest of the line is the name, so it may hold spaces.

.include "../../include/kernal.asm"
.include "../../include/os.asm"

CHARCR   = $0D ; new line for KCOUT
CHARSP   = $20
JIFLO    = $9A ; 17050 cycles, 1/60 s at 1,023,000 Hz
JIFHI    = $42
ERRCODE  = $40

* = $0A00
play:
  LDY #0
  LDA (ARGPTR),Y
  BEQ pl_usage
pl_char:
  CMP #ARGSP     ; a space in quotes
  BNE pl_next
  LDA #CHARSP
  STA (ARGPTR),Y
pl_next:
  INY
  LDA (ARGPTR),Y
  BNE pl_char
  JSR name
  JSR KWAVPLAY
  BCS pl_error
  LDA #JIFLO
  STA TMRPER
  LDA #JIFHI
  STA TMRPERH
  LDA #TMRRUN
  STA TMRCTL
pl_tick:
  STA TMRHALT
  STA TMRSTAT
  BRK            ; show the page and latch a key
  LDA KEYLAT
  BMI pl_stop
  LDA SMPCTL
  BMI pl_tick    ; SMPBUSY
  RTS
pl_stop:
  JSR KWAVSTOP
  LDA #0
  STA KEYLAT     ; the key is not for the shell
  RTS

pl_usage:
  LDX #<usage
  LDY #>usage
  JMP pl_last

; Print "play: name: " and what is wrong.
pl_error:
  STA ERRCODE
  LDX #<prefix
  LDY #>prefix
  JSR print
  JSR name
  JSR KPRINT
  LDX #<colon
  LDY #>colon
  JSR print
  LDA ERRCODE
  LDX #<nofile
  LDY #>nofile
  CMP #ENOENT
  BEQ pl_last
  LDX #<isdir
  LDY #>isdir
  CMP #EISDIR
  BEQ pl_last
  LDX #<notsnd
  LDY #>notsnd
  CMP #EINVAL
  BEQ pl_last
  LDX #<cannot
  LDY #>cannot
; Print the text at X (low) and Y (high) as the last line of a failure.
pl_last:
  JSR print
  LDA #1
  STA EXITST
  LDA #CHARCR
  JMP KCOUT

print:
  STX TXTPTR
  STY TXTPTRH
  JMP KPRINT

; Point TXTPTR at the name.
name:
  LDA ARGPTR
  STA TXTPTR
  LDA ARGPTRH
  STA TXTPTRH
  RTS

usage:
  .text "usage: play file"
  .byte 0
prefix:
  .text "play: "
  .byte 0
colon:
  .text ": "
  .byte 0
nofile:
  .text "No such file or directory"
  .byte 0
isdir:
  .text "Is a directory"
  .byte 0
notsnd:
  .text "Not a WAV or MP3 file that can be played"
  .byte 0
cannot:
  .text "Cannot be read"
  .byte 0
