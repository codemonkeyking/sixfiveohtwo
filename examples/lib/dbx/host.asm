; host.asm - what bin/dbx.c asks of the host and of the shell (ADR 0191).

DBIOBUF = $0400         ; texts go both ways here, up to a NUL
DBREQ   = $93           ; the number of a request to the host
DBMODE  = $A3           ; how to go on, and how a run ended
DBCOUNT = $A4           ; a number, or the line of a stop
DBERR   = $A6           ; what became of the request
DBYIELD = $F7F0         ; hands the request to the host
DBGETLN = $BB0C         ; the shell's line editor: carry set for Ctrl+D
DBLINEN = $B0           ; how many characters it read
DBLINE  = $0200         ; and where

; unsigned char request(unsigned char number): returns what is in DBERR.
F_request:
  LDY #0
  LDA (MCSP),Y
  STA DBREQ
  JSR DBYIELD
  LDA DBERR
  STA MCAC
  LDA #0
  STA MCACH
  RTS

; unsigned char typed(char* to): reads a line from the keyboard. Returns 0 for
; Ctrl+D.
F_typed:
  JSR DBGETLN
  LDA #0
  STA MCACH
  BCS typed_none
  LDY #0
  LDA (MCSP),Y
  STA $D8
  INY
  LDA (MCSP),Y
  STA $D9
  LDY #0
typed_next:
  CPY DBLINEN
  BEQ typed_end
  LDA DBLINE,Y
  STA ($D8),Y
  INY
  BNE typed_next
typed_end:
  LDA #0
  STA ($D8),Y
  LDA #1
  STA MCAC
  RTS
typed_none:
  LDA #0
  STA MCAC
  RTS
