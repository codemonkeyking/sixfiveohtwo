; test.asm - a small framework for tests in assembly that run in the machine
; (ADR 0183).
;
; The first include of such a program. It sets the origin and calls `tests`,
; which the program has to define:
;
;   .include "../lib/test/test.asm"
;   .include "../lib/bin/num8.asm"
;   tests:
;     test "adds two and two"
;     LDA #2
;     CLC
;     ADC #2
;     want_a 4
;     RTS
;
; `tdd` runs the files whose names end in _test.asm. What they print is TAP: a
; line for each test, and before that of one that fails a line for each check
; that was wrong. A check keeps A, X, Y and the flags, so several can follow a
; call. The framework uses $FC-$FF and, when it prints, $0E-$0F, and its labels
; start with t_. A text has no comma.

T_TEXT   = $0E   ; kernal TXTPTR
T_AT     = $FC   ; behind the JSR: what was wanted
T_FROM   = $FE   ; the string that a check looks at
T_EXIT   = $AD   ; the exit status
T_COUT   = $FDED
T_PRINT  = $E400
T_LF     = $0A
T_QUOTE  = $22
T_HASH   = $23

; Begin a test, and end the one before.
.macro test title
  JSR t_begin
  .text title
  .byte 0
.endmacro

; A register is a number.
.macro want_a number
  JSR t_want_a
  .byte number
.endmacro
.macro want_x number
  JSR t_want_x
  .byte number
.endmacro
.macro want_y number
  JSR t_want_y
  .byte number
.endmacro

; A flag is 0 or 1: carry, zero, negative.
.macro want_c number
  JSR t_want_c
  .byte number
.endmacro
.macro want_z number
  JSR t_want_z
  .byte number
.endmacro
.macro want_n number
  JSR t_want_n
  .byte number
.endmacro

; The byte, the word or the string with a NUL at an address.
.macro want_m address, number
  JSR t_want_m
  .byte <address, >address, number
.endmacro
.macro want_w address, number
  JSR t_want_w
  .byte <address, >address, <number, >number
.endmacro
.macro want_s address, string
  JSR t_want_s
  .byte <address, >address
  .text string
  .byte 0
.endmacro

* = $0A00
  LDA #0
  STA t_count
  STA t_failed
  JSR tests
  JSR t_finish
  LDA #<t_plan
  LDX #>t_plan
  JSR t_say
  LDA t_count
  JSR t_decimal
  LDA #T_LF
  JSR T_COUT
  LDA t_failed
  BEQ t_passed
  LDA #1
t_passed:
  STA T_EXIT
  RTS

; Print the string at A (low) and X.
t_say:
  STA T_TEXT
  STX T_TEXT+1
  JMP T_PRINT

; Print A in decimal, without zeros in front.
t_decimal:
  LDX #0
  STX t_digits
  LDX #100
  JSR t_digit
  LDX #10
  JSR t_digit
  ORA #$30
  JMP T_COUT
; Print how often X goes into A, unless nothing was printed and it is 0. A is
; what is left.
t_digit:
  STX t_unit
  LDX #0
t_times:
  CMP t_unit
  BCC t_many
  SBC t_unit
  INX
  BNE t_times
t_many:
  PHA
  TXA
  ORA t_digits
  BEQ t_none
  LDA #$30
  STA t_digits
  TXA
  ORA #$30
  JSR T_COUT
t_none:
  PLA
  RTS

; Print A in hexadecimal.
t_hex:
  PHA
  LSR A
  LSR A
  LSR A
  LSR A
  JSR t_nibble
  PLA
  AND #$0F
t_nibble:
  CMP #10
  BCC t_low
  ADC #6
t_low:
  ADC #$30
  JMP T_COUT

; End the test that runs, if there is one.
t_finish:
  LDA t_count
  BEQ t_first
  LDA t_wrong
  BEQ t_good
  INC t_failed
  LDA #<t_not
  LDX #>t_not
  JSR t_say
t_good:
  LDA #<t_ok
  LDX #>t_ok
  JSR t_say
  LDA t_count
  JSR t_decimal
  LDA #<t_dash
  LDX #>t_dash
  JSR t_say
  LDA t_title
  LDX t_title+1
  JSR t_say
  LDA #T_LF
  JSR T_COUT
t_first:
  RTS

t_begin:
  JSR t_finish
  PLA
  STA T_AT
  PLA
  STA T_AT+1
  JSR t_next
  LDX T_AT
  STX t_title
  LDX T_AT+1
  STX t_title+1
t_skip:
  CMP #0
  BEQ t_begun
  JSR t_next
  JMP t_skip
t_begun:
  STA t_wrong
  STA t_check
  INC t_count
  LDA T_AT+1
  PHA
  LDA T_AT
  PHA
  RTS

; The next byte behind the JSR in A.
t_next:
  INC T_AT
  BNE t_same
  INC T_AT+1
t_same:
  LDY #0
  LDA (T_AT),Y
  RTS

; Keep the registers of the program, and take the address behind the JSR to the
; check, which called this first.
t_keep:
  PHP
  STA t_a
  STX t_x
  STY t_y
  PLA
  STA t_p
  CLD
  PLA
  STA t_back
  PLA
  STA t_back+1
  PLA
  STA T_AT
  PLA
  STA T_AT+1
  LDA t_back+1
  PHA
  LDA t_back
  PHA
  LDA #0
  STA t_got+1
  STA t_want+1
  INC t_check
  RTS

; The checks put into t_got what is there.
t_want_a:
  JSR t_keep
  LDA t_a
  JMP t_byte
t_want_x:
  JSR t_keep
  LDA t_x
  JMP t_byte
t_want_y:
  JSR t_keep
  LDA t_y
  JMP t_byte
t_want_c:
  JSR t_keep
  LDA t_p
  AND #1
  JMP t_byte
t_want_z:
  JSR t_keep
  LDA t_p
  LSR A
  AND #1
  JMP t_byte
t_want_n:
  JSR t_keep
  LDA t_p
  ASL A
  LDA #0
  ROL A
  JMP t_byte
t_want_m:
  JSR t_keep
  JSR t_address
  LDA (T_FROM),Y
t_byte:
  STA t_got
  JSR t_next
  STA t_want
  JMP t_compare
t_want_w:
  JSR t_keep
  JSR t_address
  LDA (T_FROM),Y
  STA t_got
  INY
  LDA (T_FROM),Y
  STA t_got+1
  JSR t_next
  STA t_want
  JSR t_next
  STA t_want+1
t_compare:
  LDA t_got
  CMP t_want
  BNE t_differs
  LDA t_got+1
  CMP t_want+1
  BEQ t_return
t_differs:
  JSR t_bad
  LDA #$24
  JSR T_COUT
  LDA t_got+1
  JSR t_hex
  LDA t_got
  JSR t_hex
  LDA #<t_but
  LDX #>t_but
  JSR t_say
  LDA #$24
  JSR T_COUT
  LDA t_want+1
  JSR t_hex
  LDA t_want
  JSR t_hex
t_line:
  LDA #T_LF
  JSR T_COUT
; Back behind what was wanted, with the registers of the program.
t_return:
  LDA T_AT+1
  PHA
  LDA T_AT
  PHA
  LDA t_p
  PHA
  LDA t_a
  LDX t_x
  LDY t_y
  PLP
  RTS

; T_FROM is the address that comes next. Y is 0 after it.
t_address:
  JSR t_next
  STA T_FROM
  JSR t_next
  STA T_FROM+1
  RTS

t_want_s:
  JSR t_keep
  JSR t_address
  LDA T_FROM
  STA t_got
  LDA T_FROM+1
  STA t_got+1
  LDA T_AT
  CLC
  ADC #1
  STA t_want
  LDA T_AT+1
  ADC #0
  STA t_want+1
  LDA #0
  STA t_unlike
t_string:
  JSR t_next
  LDX t_unlike          ; look on for the end of the text only
  BNE t_letter
  CMP (T_FROM),Y
  BEQ t_letter
  INC t_unlike
t_letter:
  INC T_FROM
  BNE t_more
  INC T_FROM+1
t_more:
  CMP #0
  BNE t_string
  LDA t_unlike
  BEQ t_return
  JSR t_bad
  LDA t_got
  LDX t_got+1
  JSR t_quoted
  LDA #<t_but
  LDX #>t_but
  JSR t_say
  LDA t_want
  LDX t_want+1
  JSR t_quoted
  JMP t_line

t_quoted:
  PHA
  LDA #T_QUOTE
  JSR T_COUT
  PLA
  JSR t_say
  LDA #T_QUOTE
  JMP T_COUT

; A check was wrong: say which.
t_bad:
  LDA #1
  STA t_wrong
  LDA #T_HASH
  JSR T_COUT
  LDA #<t_which
  LDX #>t_which
  JSR t_say
  LDA t_check
  JSR t_decimal
  LDA #<t_colon
  LDX #>t_colon
  JMP t_say

t_plan:
  .text "1.."
  .byte 0
t_not:
  .text "not "
  .byte 0
t_ok:
  .text "ok "
  .byte 0
t_dash:
  .text " - "
  .byte 0
t_which:
  .text " check "
  .byte 0
t_colon:
  .text ": "
  .byte 0
t_but:
  .byte $2C
  .text " not "
  .byte 0

t_count:
  .byte 0         ; tests so far, and how many of them failed
t_failed:
  .byte 0
t_wrong:
  .byte 0         ; a check of this one was
t_check:
  .byte 0         ; the number of the check
t_title:
  .byte 0, 0
t_a:
  .byte 0         ; the registers of the program
t_x:
  .byte 0
t_y:
  .byte 0
t_p:
  .byte 0
t_back:
  .byte 0, 0
t_got:
  .byte 0, 0
t_want:
  .byte 0, 0
t_unlike:
  .byte 0
t_digits:
  .byte 0
t_unit:
  .byte 0
