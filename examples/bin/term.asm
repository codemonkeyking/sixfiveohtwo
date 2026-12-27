; term.asm - talk over the serial line: term [-e] (ADR 0160).
;
; What comes in is shown and what is typed is sent, Return as LF, until Ctrl+D
; or until the other side hangs up. -e also shows what is typed, for another
; side that does not send it back. Start six with -serial to have a line.

.include "../lib/bin/tool.asm"

SERDATA  = $08F0 ; serial chip: a store sends, a load takes the next byte
SERSTAT  = $08F1
SERRX    = $08   ;   a byte has come in
SERDCD   = $20   ;   nobody is connected
SERDSR   = $40   ;   no line is attached
TMRCTL   = $0890 ; interval timer (ADR 0113)
TMRSTAT  = $0891
TMRPER   = $0892
TMRHALT  = $0896
JIFLO    = $9A   ; 17050 cycles, 1/60 s
JIFHI    = $42
TKEYLAT  = $27
TCURCOL  = $24   ; the cursor's column
HANGUP   = $04   ; Ctrl+D

ECHO     = $C0   ; 1 with -e
TALKED   = $C1   ; 1 once somebody was there
SHOWN    = $C2   ; bytes shown since the last frame

main:
  LDA #0
  STA ECHO
  STA TALKED
  STA SHOWN
  JSR args
  LDX ARGC
  BEQ start
  DEX
  BNE bad
  JSR setpath
  LDY #2
option:
  LDA (PATHPTR),Y
  CMP m_echo,Y
  BNE bad
  DEY
  BPL option
  INC ECHO
start:
  LDA SERSTAT
  AND #SERDSR
  BEQ line
  LDA #<m_none
  LDX #>m_none
  JMP error
bad:
  LDA #<m_usage
  LDX #>m_usage
error:
  LDY #1
  STY EXITST
  JMP putline
line:
  LDA SERSTAT
  AND #SERDCD
  BEQ pace
  LDA #<m_wait
  LDX #>m_wait
  JSR putline
pace:
  LDA #JIFLO
  STA TMRPER
  LDA #JIFHI
  STA TMRPER+1
  LDA #1
  STA TMRCTL

talk:
  LDA SERSTAT
  TAX
  AND #SERRX
  BEQ quiet
  LDA #1
  STA TALKED
  LDA SERDATA
  JSR show
  INC SHOWN       ; a frame now and then, also while much comes in
  BNE talk
  BEQ frame
quiet:
  TXA
  AND #SERDCD
  BNE nobody
  LDA #1
  STA TALKED
  BNE sleep
nobody:
  LDA TALKED
  BNE over
sleep:
  STA TMRHALT     ; until the next 1/60 s
  STA TMRSTAT
frame:
  BRK
  LDA TKEYLAT
  BEQ talk
  LDX #0
  STX TKEYLAT
  AND #$7F
  CMP #HANGUP
  BEQ end
  CMP #$0D
  BNE send
  LDA #$0A
send:
  STA SERDATA
  LDX ECHO
  BEQ talk
  JSR show
  JMP talk

over:
  LDA TCURCOL
  BEQ told
  JSR crout
told:
  LDA #<m_over
  LDX #>m_over
  JSR putline
end:
  RTS

; Print a byte that has a picture, a new line, or a step back.
show:
  CMP #$20
  BCS visible
  CMP #$0A
  BEQ visible
  CMP #$08
  BNE hidden
visible:
  CMP #$7F
  BCS hidden
  JMP out
hidden:
  RTS

tool:
  .text "term"
  .byte 0
m_echo:
  .text "-e"
  .byte 0
m_usage:
  .text "usage: term [-e]"
  .byte 0
m_none:
  .text "term: no serial line; start six with -serial"
  .byte 0
m_wait:
  .text "waiting for a caller; Ctrl+D ends"
  .byte 0
m_over:
  .text "the other side has hung up"
  .byte 0
