; stdio.asm - console and file output for mini-C (ADR 0086, 0090).
;
; Included by the program mcc writes when the source includes <stdio.h>. A
; is the bytes of arguments on entry (see crt.asm); the last argument is at
; MCSP. printf, fprintf and sprintf share one format engine whose output goes
; through a sink: the console (COUT, so > redirection works), a stream, a
; string, or the small buffer that pads a number to its field width.
;
; The streams are four 16-byte records at MCFTAB and four 256-byte buffers at
; MCFBUF, both defined by mcc after the program (and zeroed with the globals).
; A record holds: +0 handle, +1 mode (0 free, 1 read, 2 write, 3 append),
; +2/+3 bytes buffered (read: bytes read in; write: bytes waiting), +4/+5 read
; position, +6 whether a return is read as a new line, +8/+9 the buffer. FILE* is a pointer to a record. stdout and stderr
; are records of 2 bytes with the modes 4 and 5: they have no handle and no
; buffer, and write to the screen.

; ---- the sink
MCSINK:
  JMP MCPUTC

MCSETCON:
  LDA #<MCPUTC
  STA MCSINK+1
  LDA #>MCPUTC
  STA MCSINK+2
  RTS
MCSETFIL:
  LDA #<MCSNKF
  STA MCSINK+1
  LDA #>MCSNKF
  STA MCSINK+2
  RTS
MCSETSTR:
  LDA #<MCSNKS
  STA MCSINK+1
  LDA #>MCSNKS
  STA MCSINK+2
  RTS

; The buffer sink collects a converted number so it can be padded.
MCSNKB:
  LDX MCBLEN
  CPX #$0F
  BCS MCSNKB1
  STA MCFMTB,X
  INC MCBLEN
MCSNKB1:
  RTS

; The string sink stores at MCZC, which sprintf points at its buffer.
MCSNKS:
  LDY #$00
  STA (MCZC),Y
  INC MCZC
  BNE MCSNKS1
  INC MCZC+1
MCSNKS1:
  RTS

; The stream sink writes to the FILE* kept in MCFSTRM.
MCSNKF:
  STA MCFCHR
  LDA MCFSTRM
  STA MCZB
  LDA MCFSTRM+1
  STA MCZB+1
  LDA MCFCHR
  JMP MCFPUTC

; MCBUFON redirects the sink into the buffer; MCBUFOFF puts it back and writes
; the buffer padded on the left to the field width, with zeros after the 0
; flag (a minus sign stays in front).
MCBUFON:
  LDA MCSINK+1
  STA MCSNKR
  LDA MCSINK+2
  STA MCSNKR+1
  LDA #<MCSNKB
  STA MCSINK+1
  LDA #>MCSNKB
  STA MCSINK+2
  LDA #$00
  STA MCBLEN
  RTS
MCBUFOFF:
  LDA MCSNKR
  STA MCSINK+1
  LDA MCSNKR+1
  STA MCSINK+2
  LDA MCWID
  SEC
  SBC MCBLEN
  BCS MCBO1
  LDA #$00
MCBO1:
  STA MCPADN
  LDA #$00
  STA MCPIDX
  LDA #$20
  STA MCFILL
  LDA MCZFL
  BEQ MCBO3
  LDA #$30
  STA MCFILL
  LDA MCBLEN
  BEQ MCBO3
  LDA MCFMTB
  CMP #$2D
  BNE MCBO3
  JSR MCSINK
  LDA #$01
  STA MCPIDX
MCBO3:
  LDA MCPADN
  BEQ MCBO4
  LDA MCFILL
  JSR MCSINK
  DEC MCPADN
  JMP MCBO3
MCBO4:
  LDA MCPIDX
  CMP MCBLEN
  BCS MCBO5
  TAX
  LDA MCFMTB,X
  JSR MCSINK
  INC MCPIDX
  JMP MCBO4
MCBO5:
  RTS

; MCPAD writes MCPADN spaces to the sink.
MCPAD:
  LDA MCPADN
  BEQ MCPAD2
  LDA #$20
  JSR MCSINK
  DEC MCPADN
  JMP MCPAD
MCPAD2:
  RTS

; int putchar(int c)
F_putchar:
  LDY #$00
  LDA (MCSP),Y
  STA MCAC
  LDY #$00
  STY MCACH
  JMP MCPUTC

; int puts(char* s): the string, then a new line.
F_puts:
  LDY #$00
  LDA (MCSP),Y
  STA MCTXT
  INY
  LDA (MCSP),Y
  STA MCTXT+1
  JSR MCPRINT
  LDA #$0D
  JSR MCOUT
  LDA #$00
  STA MCAC
  STA MCACH
  RTS

; MCPSTR sends the NUL-terminated string at MCT1 to the sink.
MCPSTR:
  LDY #$00
  LDA (MCT1),Y
  BEQ MCPSTD
  JSR MCSINK
  INC MCT1
  BNE MCPSTR
  INC MCT1+1
  JMP MCPSTR
MCPSTD:
  RTS

; MCNXT loads the next printf argument, MCT6 bytes (2 or 4), into MCAC and
; MCHI, or 0 when none is left. MCT2 is the offset of the last item taken.
MCNXT:
  LDA MCT2
  CMP MCT6
  BCS MCNXT1
  LDA #$00
  STA MCAC
  STA MCACH
  STA MCHI
  STA MCHI+1
  RTS
MCNXT1:
  SEC
  SBC MCT6
  STA MCT2
  TAY
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  LDA #$00
  STA MCHI
  STA MCHI+1
  LDA MCT6
  CMP #$04
  BNE MCNXT2
  INY
  LDA (MCSP),Y
  STA MCHI
  INY
  LDA (MCSP),Y
  STA MCHI+1
MCNXT2:
  RTS

; MCPDEC prints MCAC as a signed decimal number.
MCPDEC:
  LDA MCACH
  BPL MCPDE1
  LDA #$2D
  JSR MCSINK
  JSR MCNEG
MCPDE1:
  LDA #$00
  STA MCT3
  STA MCT4
MCPDE2:
  LDX MCT3
  LDA #$00
  STA MCT5
MCPDE3:
  SEC
  LDA MCAC
  SBC MCPOW,X
  TAY
  LDA MCACH
  SBC MCPOW+1,X
  BCC MCPDE4
  STA MCACH
  STY MCAC
  INC MCT5
  JMP MCPDE3
MCPDE4:
  LDA MCT5
  BNE MCPDE5
  LDA MCT4
  BNE MCPDE5
  LDA MCT3
  CMP #$08
  BNE MCPDE6
MCPDE5:
  LDA #$01
  STA MCT4
  LDA MCT5
  CLC
  ADC #$30
  JSR MCSINK
MCPDE6:
  INC MCT3
  INC MCT3
  LDA MCT3
  CMP #$0A
  BNE MCPDE2
  RTS
MCPOW:
  .byte $10, $27, $E8, $03, $64, $00, $0A, $00, $01, $00

; MCPLD prints MCAC:MCHI as a signed decimal number, MCPLU as an unsigned one.
MCPLD:
  LDA MCHI+1
  BPL MCPLU
  LDA #$2D
  JSR MCSINK
  JSR MCLNEG
MCPLU:
  LDA MCAC
  STA MCLA
  LDA MCACH
  STA MCLA+1
  LDA MCHI
  STA MCLA+2
  LDA MCHI+1
  STA MCLA+3
  LDA #$00
  STA MCT5
MCPLU1:
  LDA #$0A
  STA MCAC
  LDA #$00
  STA MCACH
  STA MCHI
  STA MCHI+1
  JSR MCLUDV
  LDA MCLC
  CLC
  ADC #$30
  PHA
  INC MCT5
  LDA MCLA
  ORA MCLA+1
  ORA MCLA+2
  ORA MCLA+3
  BNE MCPLU1
MCPLU2:
  PLA
  JSR MCSINK
  DEC MCT5
  BNE MCPLU2
  RTS

; MCPHEX prints MCAC:MCHI in lower-case hexadecimal, without leading zeros.
MCPHEX:
  LDA #$00
  STA MCT5
  LDA #$08
  STA MCT4
MCPHX1:
  LDY #$04
  LDA #$00
MCPHX2:
  ASL MCAC
  ROL MCACH
  ROL MCHI
  ROL MCHI+1
  ROL A
  DEY
  BNE MCPHX2
  CMP #$00
  BNE MCPHX3
  LDY MCT5
  BNE MCPHX3
  LDY MCT4
  CPY #$01
  BNE MCPHX5
MCPHX3:
  LDY #$01
  STY MCT5
  CMP #$0A
  BCC MCPHX4
  ADC MCHEXA
MCPHX4:
  CLC
  ADC #$30
  JSR MCSINK
MCPHX5:
  DEC MCT4
  BNE MCPHX1
  RTS


; ---- the format engine: %d %u %x %X %s %c %% and %ld %lu %lx %lX, each with an
; optional 0 flag and field width. MCT0 is the format, MCT2 the offset of the
; format on the soft stack; the arguments come below it. The sink is set.
MCPF1:
  LDY #$00
  LDA (MCT0),Y
  BEQ MCPFEND
  JSR MCPFADV
  CMP #$25
  BEQ MCPFCV
  JSR MCSINK
  JMP MCPF1
MCPFEND:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCPFADV:
  INC MCT0
  BNE MCPFAD1
  INC MCT0+1
MCPFAD1:
  RTS
MCPFCV:
  LDA #$00
  STA MCWID
  STA MCZFL
  LDY #$00
  LDA (MCT0),Y
  CMP #$30
  BNE MCPFW
  LDA #$01
  STA MCZFL
  JSR MCPFADV
MCPFW:
  LDY #$00
  LDA (MCT0),Y
  CMP #$30
  BCC MCPFWD
  CMP #$3A
  BCS MCPFWD
  SEC
  SBC #$30
  STA MCDIG
  LDA MCWID
  ASL A
  STA MCWTMP
  ASL A
  ASL A
  CLC
  ADC MCWTMP
  CLC
  ADC MCDIG
  STA MCWID
  JSR MCPFADV
  JMP MCPFW
MCPFWD:
  LDY #$00
  LDA (MCT0),Y
  BEQ MCPFEND
  JSR MCPFADV
  LDX #$02
  CMP #$6C
  BNE MCPFCV1
  LDX #$04
  LDY #$00
  LDA (MCT0),Y
  BEQ MCPFEND
  JSR MCPFADV
MCPFCV1:
  STX MCT6
  CMP #$64
  BNE MCPFK0
  JMP MCPFD
MCPFK0:
  CMP #$75
  BNE MCPFK1
  JMP MCPFU
MCPFK1:
  CMP #$78
  BNE MCPFK2
  JMP MCPFX
MCPFK2:
  CMP #$58
  BNE MCPFK3
  JMP MCPFXU
MCPFK3:
  CMP #$73
  BNE MCPFK4
  JMP MCPFS
MCPFK4:
  CMP #$63
  BNE MCPFK5
  JMP MCPFC
MCPFK5:
  CMP #$25
  BNE MCPFK6
  JMP MCPFPC
MCPFK6:
  PHA
  LDA #$25
  JSR MCSINK
  PLA
MCPFPC:
  JSR MCSINK
  JMP MCPF1
MCPFD:
  JSR MCNXT
  JSR MCBUFON
  LDA MCT6
  CMP #$04
  BEQ MCPFD4
  JSR MCPDEC
  JMP MCPFOUT
MCPFD4:
  JSR MCPLD
  JMP MCPFOUT
MCPFU:
  JSR MCNXT
  JSR MCBUFON
  LDA MCT6
  CMP #$04
  BEQ MCPFU4
  JSR MCPDE1
  JMP MCPFOUT
MCPFU4:
  JSR MCPLU
  JMP MCPFOUT
MCPFX:
  LDA #$26
  BNE MCPFH
MCPFXU:
  LDA #$06
MCPFH:
  STA MCHEXA
  JSR MCNXT
  JSR MCBUFON
  JSR MCPHEX
MCPFOUT:
  JSR MCBUFOFF
  JMP MCPF1
MCPFS:
  JSR MCNXT
  LDA MCAC
  STA MCT1
  LDA MCACH
  STA MCT1+1
  LDA #$00
  STA MCPADN
  LDA MCWID
  BEQ MCPFS3
  LDY #$00
MCPFS1:
  LDA (MCT1),Y
  BEQ MCPFS2
  INY
  BNE MCPFS1
MCPFS2:
  STY MCPADN
  LDA MCWID
  SEC
  SBC MCPADN
  BCS MCPFS4
  LDA #$00
MCPFS4:
  STA MCPADN
  JSR MCPAD
MCPFS3:
  JSR MCPSTR
  JMP MCPF1
MCPFC:
  JSR MCNXT
  LDA MCWID
  BEQ MCPFC1
  SEC
  SBC #$01
  BCS MCPFC2
  LDA #$00
MCPFC2:
  STA MCPADN
  JSR MCPAD
MCPFC1:
  LDA MCAC
  JSR MCSINK
  JMP MCPF1

; int printf(char* fmt, ...)
F_printf:
  SEC
  SBC #$02
  STA MCT2
  TAY
  LDA (MCSP),Y
  STA MCT0
  INY
  LDA (MCSP),Y
  STA MCT0+1
  JSR MCSETCON
  JMP MCPF1

; int fprintf(FILE* f, char* fmt, ...)
F_fprintf:
  SEC
  SBC #$04
  STA MCT2
  TAY
  LDA (MCSP),Y
  STA MCT0
  INY
  LDA (MCSP),Y
  STA MCT0+1
  INY
  LDA (MCSP),Y
  STA MCFSTRM
  INY
  LDA (MCSP),Y
  STA MCFSTRM+1
  JSR MCSETFIL
  JMP MCPF1

; int sprintf(char* buf, char* fmt, ...): the characters written, not the NUL.
F_sprintf:
  SEC
  SBC #$04
  STA MCT2
  TAY
  LDA (MCSP),Y
  STA MCT0
  INY
  LDA (MCSP),Y
  STA MCT0+1
  INY
  LDA (MCSP),Y
  STA MCZC
  STA MCSPT0
  INY
  LDA (MCSP),Y
  STA MCZC+1
  STA MCSPT0+1
  JSR MCSETSTR
  JSR MCPF1
  LDY #$00
  LDA #$00
  STA (MCZC),Y
  SEC
  LDA MCZC
  SBC MCSPT0
  STA MCAC
  LDA MCZC+1
  SBC MCSPT0+1
  STA MCACH
  RTS

; ---- streams

; MCFPUTC stores A in the buffer of the stream at MCZB; a full buffer is
; written out. A stream not open for writing ignores the byte.
MCFPUTC:
  STA MCFCHR2
  LDY #$01
  LDA (MCZB),Y
  CMP #$02
  BCC MCFPD
  CMP #$04
  BCS MCFPS
  LDY #$08
  LDA (MCZB),Y
  STA MCZC
  INY
  LDA (MCZB),Y
  STA MCZC+1
  LDY #$02
  LDA (MCZB),Y
  TAY
  LDA MCFCHR2
  STA (MCZC),Y
  INY
  TYA
  LDY #$02
  STA (MCZB),Y
  CMP #$00
  BNE MCFPD
  LDA #$00
  STA MCFLEN
  LDA #$01
  STA MCFLEN+1
  JMP MCFFLUSH
MCFPD:
  RTS
MCFPS:
  AND #$01        ; stderr goes past a redirect (ADR 0077)
  STA MCSTDHO
  LDA MCFCHR2
  JSR MCPUTC
  LDA #$00
  STA MCSTDHO
  RTS

; FILE* mcstdout(void), mcstderr(void): what stdout and stderr stand for.
F_mcstdout:
  LDA #<MCSTDO
  LDX #>MCSTDO
MCSTDR:
  STA MCAC
  STX MCACH
  RTS
F_mcstderr:
  LDA #<MCSTDE
  LDX #>MCSTDE
  BNE MCSTDR
MCSTDO:
  .byte $00, $04
MCSTDE:
  .byte $00, $05

; FILE* mcstdin(void): what stdin stands for. The first call opens it.
F_mcstdin:
  LDA MCSTDI
  LDX MCSTDI+1
  BNE MCSTD1
  LDA #<MCSTDN    ; fopen("/dev/stdin", "r")
  STA MCAC
  LDA #>MCSTDN
  STA MCACH
  JSR MCPUSH
  LDA #<MCSTDM
  STA MCAC
  LDA #>MCSTDM
  STA MCACH
  JSR MCPUSH
  LDA #$04
  JSR F_fopen
  LDA #$04
  JSR MCDROP
  LDA MCAC
  LDX MCACH
  STA MCSTDI
  STX MCSTDI+1
  STA MCZB
  STX MCZB+1
  CPX #$00        ; 0 when it cannot be opened
  BEQ MCSTD1
  LDY #$06        ; what comes from the keyboard or a pipe ends lines with $0D
  TYA
  STA (MCZB),Y
  LDX MCACH
  LDA MCAC
MCSTD1:
  STA MCAC
  STX MCACH
  RTS
MCSTDI:
  .byte $00, $00
MCSTDN:
  .text "/dev/stdin"
  .byte $00
MCSTDM:
  .text "r"
  .byte $00

; MCFFLUSH writes MCFLEN bytes from the buffer of the stream at MCZB (MCZC is
; its address) and empties it.
MCFFLUSH:
  LDY #$00
MCFFL1:
  LDA (MCZC),Y
  STA MCIOBUF,Y
  INY
  BNE MCFFL1
  LDY #$00
  LDA (MCZB),Y
  STA MCFDNO
  LDA MCFLEN
  STA MCCOUNT
  LDA MCFLEN+1
  STA MCCOUNH
  JSR MCSYSWR
  LDA #$00
  LDY #$02
  STA (MCZB),Y
  INY
  STA (MCZB),Y
  RTS

; MCFFILL reads the next block of the stream at MCZB; carry is set at the end.
MCFFILL:
  LDY #$01
  LDA (MCZB),Y
  CMP #$01
  BNE MCFFEOF
  LDY #$00
  LDA (MCZB),Y
  STA MCFDNO
  JSR MCSYSRD
  BCS MCFFEOF
  LDA MCCOUNT
  ORA MCCOUNH
  BEQ MCFFEOF
  LDY #$08
  LDA (MCZB),Y
  STA MCZC
  INY
  LDA (MCZB),Y
  STA MCZC+1
  LDY #$00
MCFFI1:
  LDA MCIOBUF,Y
  STA (MCZC),Y
  INY
  BNE MCFFI1
  LDY #$02
  LDA MCCOUNT
  STA (MCZB),Y
  INY
  LDA MCCOUNH
  STA (MCZB),Y
  LDA #$00
  LDY #$04
  STA (MCZB),Y
  INY
  STA (MCZB),Y
  CLC
  RTS
MCFFEOF:
  SEC
  RTS

; MCFGETC returns the next byte of the stream at MCZB in A, or sets carry at
; the end.
MCFGETC:
  LDY #$04
  LDA (MCZB),Y
  LDY #$02
  CMP (MCZB),Y
  LDY #$05
  LDA (MCZB),Y
  LDY #$03
  SBC (MCZB),Y
  BCC MCFG1
  JSR MCFFILL
  BCS MCFGE
MCFG1:
  LDY #$08
  LDA (MCZB),Y
  STA MCZC
  INY
  LDA (MCZB),Y
  STA MCZC+1
  LDY #$04
  LDA (MCZB),Y
  TAY
  LDA (MCZC),Y
  PHA
  LDY #$04
  LDA (MCZB),Y
  CLC
  ADC #$01
  STA (MCZB),Y
  INY
  LDA (MCZB),Y
  ADC #$00
  STA (MCZB),Y
  PLA
  CLC
  RTS
MCFGE:
  SEC
  RTS

; MCFCLOSE closes the stream at MCZB, writing out what it holds.
MCFCLOSE:
  LDY #$01
  LDA (MCZB),Y
  BEQ MCFCD
  CMP #$04
  BCS MCFCD
  CMP #$02
  BCC MCFC1
  LDY #$02
  LDA (MCZB),Y
  BEQ MCFC1
  STA MCFLEN
  LDA #$00
  STA MCFLEN+1
  LDY #$08
  LDA (MCZB),Y
  STA MCZC
  INY
  LDA (MCZB),Y
  STA MCZC+1
  JSR MCFFLUSH
MCFC1:
  LDY #$00
  LDA (MCZB),Y
  STA MCFDNO
  JSR MCSYSCL
  LDA #$00
  LDY #$01
  STA (MCZB),Y
MCFCD:
  RTS

; MCFCLOSEALL closes every stream; main's return and exit both run it.
MCFCLOSEALL:
  LDA #<MCFTAB
  STA MCZB
  LDA #>MCFTAB
  STA MCZB+1
  LDA #$04
  STA MCFIDX
MCFCA1:
  JSR MCFCLOSE
  CLC
  LDA MCZB
  ADC #$10
  STA MCZB
  BCC MCFCA2
  INC MCZB+1
MCFCA2:
  DEC MCFIDX
  BNE MCFCA1
  RTS

; MCFRET0 returns 0; MCFRETM1 returns -1.
MCFRET0:
  LDA #$00
  STA MCAC
  STA MCACH
  RTS
MCFRETM1:
  LDA #$FF
  STA MCAC
  STA MCACH
  RTS

; FILE* fopen(char* path, char* mode): "r", "w" or "a" (anything after the first
; letter is ignored), or 0 when it cannot open or four streams are open.
F_fopen:
  LDY #$00
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  LDY #$00
  LDA (MCZA),Y
  LDX #$00
  CMP #$72
  BEQ MCFO1
  INX
  CMP #$77
  BEQ MCFO1
  INX
  CMP #$61
  BNE MCFOBAD
MCFO1:
  STX MCOMODE
  LDY #$02
  LDA (MCSP),Y
  STA MCPATH
  INY
  LDA (MCSP),Y
  STA MCPATH+1
  LDA #<MCFTAB
  STA MCZB
  LDA #>MCFTAB
  STA MCZB+1
  LDA #$00
  STA MCFIDX
MCFO2:
  LDY #$01
  LDA (MCZB),Y
  BEQ MCFO3
  CLC
  LDA MCZB
  ADC #$10
  STA MCZB
  BCC MCFO4
  INC MCZB+1
MCFO4:
  INC MCFIDX
  LDA MCFIDX
  CMP #$04
  BCC MCFO2
MCFOBAD:
  JMP MCFRET0
MCFO3:
  JSR MCSYSOP
  BCS MCFOBAD
  LDY #$00
  LDA MCFDNO
  STA (MCZB),Y
  INY
  LDA MCOMODE
  CLC
  ADC #$01
  STA (MCZB),Y
  LDA #$00
  LDY #$02
  STA (MCZB),Y
  INY
  STA (MCZB),Y
  INY
  STA (MCZB),Y
  INY
  STA (MCZB),Y
  INY
  STA (MCZB),Y
  LDY #$08
  LDA #<MCFBUF
  STA (MCZB),Y
  INY
  LDA #>MCFBUF
  CLC
  ADC MCFIDX
  STA (MCZB),Y
  LDA MCZB
  STA MCAC
  LDA MCZB+1
  STA MCACH
  RTS

; int fclose(FILE* f)
F_fclose:
  LDY #$00
  LDA (MCSP),Y
  STA MCZB
  INY
  LDA (MCSP),Y
  STA MCZB+1
  JSR MCFCLOSE
  JMP MCFRET0

; MCFLOADF loads the FILE* at MCSP into MCZB.
MCFLOADF:
  LDY #$00
  LDA (MCSP),Y
  STA MCZB
  INY
  LDA (MCSP),Y
  STA MCZB+1
  RTS

; int fputc(int c, FILE* f)
F_fputc:
  JSR MCFLOADF
  LDY #$02
  LDA (MCSP),Y
  JSR MCFPUTC
  LDY #$02
  LDA (MCSP),Y
  STA MCAC
  LDY #$00
  STY MCACH
  RTS

; int fgetc(FILE* f): the next byte, or -1 at the end.
F_fgetc:
  JSR MCFLOADF
  JSR MCFGETT
  BCS MCFGCE
  STA MCAC
  LDA #$00
  STA MCACH
  RTS
MCFGCE:
  JMP MCFRETM1

; MCFGETT is MCFGETC for text: in stdin a return is a new line.
MCFGETT:
  JSR MCFGETC
  BCS MCFGTR
  CMP #$0D
  BNE MCFGTC
  LDY #$06
  LDA (MCZB),Y
  CMP #$01
  LDA #$0D
  BCC MCFGTC
  LDA #$0A
MCFGTC:
  CLC
MCFGTR:
  RTS

; char* fgets(char* s, int n, FILE* f): up to n - 1 characters, through the end of
; the line. Returns s, or 0 when there is nothing more.
F_fgets:
  JSR MCFLOADF
  LDY #$04
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  LDY #$02
  SEC             ; one for the NUL
  LDA (MCSP),Y
  SBC #$01
  STA MCFCNT
  INY
  LDA (MCSP),Y
  SBC #$00
  STA MCFCNT+1
  BMI MCFGS4
MCFGS1:
  LDA MCFCNT
  ORA MCFCNT+1
  BEQ MCFGS3
  JSR MCFGETT
  BCS MCFGS2
  LDY #$00
  STA (MCZA),Y
  INC MCZA
  BNE MCFGS5
  INC MCZA+1
MCFGS5:
  LDX MCFCNT
  BNE MCFGS6
  DEC MCFCNT+1
MCFGS6:
  DEC MCFCNT
  CMP #$0A
  BNE MCFGS1
MCFGS3:
  LDY #$00
  TYA
  STA (MCZA),Y
  LDY #$04
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  RTS
MCFGS2:           ; the end: nothing read when MCZA is still s
  LDY #$04
  LDA (MCSP),Y
  CMP MCZA
  BNE MCFGS3
  INY
  LDA (MCSP),Y
  CMP MCZA+1
  BNE MCFGS3
MCFGS4:
  JMP MCFRET0

; int fputs(char* s, FILE* f)
F_fputs:
  JSR MCFLOADF
  LDY #$02
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
MCFS1:
  LDY #$00
  LDA (MCZA),Y
  BEQ MCFS2
  JSR MCFPUTC
  INC MCZA
  BNE MCFS1
  INC MCZA+1
  JMP MCFS1
MCFS2:
  JMP MCFRET0

; MCFTOT leaves size * n (the two arguments before the FILE*) in MCFCNT.
MCFTOT:           ; adds n, size times: size is most often 1
  LDA #$00
  STA MCFCNT
  STA MCFCNT+1
  LDY #$02
  LDA (MCSP),Y
  STA MCT1
  INY
  LDA (MCSP),Y
  STA MCT1+1
  LDY #$04
  LDA (MCSP),Y
  STA MCT0
  INY
  LDA (MCSP),Y
  STA MCT0+1
MCFT1:
  LDA MCT0
  ORA MCT0+1
  BEQ MCFT2
  CLC
  LDA MCFCNT
  ADC MCT1
  STA MCFCNT
  LDA MCFCNT+1
  ADC MCT1+1
  STA MCFCNT+1
  LDA MCT0
  BNE MCFT3
  DEC MCT0+1
MCFT3:
  DEC MCT0
  JMP MCFT1
MCFT2:
  RTS

; int fwrite(void* buf, int size, int n, FILE* f): returns n.
F_fwrite:
  JSR MCFTOT
  JSR MCFLOADF
  LDY #$06
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
MCFW1:
  LDA MCFCNT
  ORA MCFCNT+1
  BEQ MCFW2
  LDY #$00
  LDA (MCZA),Y
  JSR MCFPUTC
  INC MCZA
  BNE MCFW3
  INC MCZA+1
MCFW3:
  LDA MCFCNT
  BNE MCFW4
  DEC MCFCNT+1
MCFW4:
  DEC MCFCNT
  JMP MCFW1
MCFW2:
  LDY #$02
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  RTS

; int fread(void* buf, int size, int n, FILE* f): the whole items read.
F_fread:
  JSR MCFTOT
  JSR MCFLOADF
  LDY #$06
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  LDA #$00
  STA MCFGOT
  STA MCFGOT+1
  BEQ MCFR1
MCFR0:
  JMP MCFR9
MCFR1:
  LDA MCFCNT
  ORA MCFCNT+1
  BEQ MCFR0
  JSR MCFGETT
  BCS MCFR0
  LDY #$00
  STA (MCZA),Y
  INC MCZA
  BNE MCFR2
  INC MCZA+1
MCFR2:
  INC MCFGOT
  BNE MCFR3
  INC MCFGOT+1
MCFR3:
  LDA MCFCNT
  BNE MCFR4
  DEC MCFCNT+1
MCFR4:
  DEC MCFCNT
  LDY #$06
  LDA (MCZB),Y
  BNE MCFR1       ; stdin: each byte may be a return
; That byte had the block read in. The rest of the block goes at once: from its
; position in MCT2 to the end in MCT3, or as far as is asked for.
  LDY #$04
  LDA (MCZB),Y
  STA MCT2
  LDY #$02
  LDA (MCZB),Y
  STA MCT3        ; 0 for a whole block
  SEC
  SBC MCT2
  TAX             ; bytes left in the block
  BEQ MCFR1
  LDA MCFCNT+1
  BNE MCFR5
  CPX MCFCNT
  BCC MCFR5
  LDX MCFCNT
  BEQ MCFR1
  TXA
  CLC
  ADC MCT2
  STA MCT3
MCFR5:
  STX MCT4
  SEC             ; so that one index does for both
  LDA MCZA
  SBC MCT2
  STA MCZA
  BCS MCFR6
  DEC MCZA+1
MCFR6:
  LDY MCT2
MCFR7:
  LDA (MCZC),Y
  STA (MCZA),Y
  INY
  CPY MCT3
  BNE MCFR7
  LDX #$00
  CPY #$00
  BNE MCFR8
  INX
  INC MCZA+1
MCFR8:
  TYA
  LDY #$04
  STA (MCZB),Y
  INY
  PHA
  TXA
  STA (MCZB),Y
  PLA
  CLC
  ADC MCZA
  STA MCZA
  BCC MCFR12
  INC MCZA+1
MCFR12:
  CLC
  LDA MCFGOT
  ADC MCT4
  STA MCFGOT
  BCC MCFR13
  INC MCFGOT+1
MCFR13:
  SEC
  LDA MCFCNT
  SBC MCT4
  STA MCFCNT
  BCS MCFR14
  DEC MCFCNT+1
MCFR14:
  JMP MCFR1
MCFR9:
  LDY #$04
  LDA (MCSP),Y
  STA MCAC
  INY
  LDA (MCSP),Y
  STA MCACH
  LDA MCAC
  ORA MCACH
  BNE MCFR10
  JMP MCFRET0
MCFR10:
  LDA MCAC
  CMP #$01
  BNE MCFR11
  LDA MCACH
  BNE MCFR11
  LDA MCFGOT
  STA MCAC
  LDA MCFGOT+1
  STA MCACH
  RTS
MCFR11:
  LDA MCFGOT
  STA MCT0
  LDA MCFGOT+1
  STA MCT0+1
  JSR MCDM3
  LDA MCT0
  STA MCAC
  LDA MCT0+1
  STA MCACH
  RTS

; int remove(char* path): 0, or -1 when it cannot.
F_remove:
  LDY #$00
  LDA (MCSP),Y
  STA MCPATH
  INY
  LDA (MCSP),Y
  STA MCPATH+1
  JSR MCSYSRM
  BCS MCFRMBAD
  JMP MCFRET0
MCFRMBAD:
  JMP MCFRETM1

; int rename(char* old, char* new): 0, or -1 when it cannot.
F_rename:
  LDY #$00
  LDA (MCSP),Y
  STA MCZA
  INY
  LDA (MCSP),Y
  STA MCZA+1
  LDY #$00
MCFRN1:
  LDA (MCZA),Y
  STA MCIOBUF,Y
  BEQ MCFRN2
  INY
  BNE MCFRN1
  JMP MCFRETM1
MCFRN2:
  LDY #$02
  LDA (MCSP),Y
  STA MCPATH
  INY
  LDA (MCSP),Y
  STA MCPATH+1
  JSR MCSYSRN
  BCS MCFRMBAD
  JMP MCFRET0

; ---- variables
MCWID:
  .byte $00
MCZFL:
  .byte $00
MCDIG:
  .byte $00
MCWTMP:
  .byte $00
MCBLEN:
  .byte $00
MCPADN:
  .byte $00
MCPIDX:
  .byte $00
MCFILL:
  .byte $00
MCHEXA:
  .byte $26
MCFCHR:
  .byte $00
MCFCHR2:
  .byte $00
MCFIDX:
  .byte $00
MCSNKR:
  .byte $00, $00
MCFSTRM:
  .byte $00, $00
MCSPT0:
  .byte $00, $00
MCFLEN:
  .byte $00, $00
MCFCNT:
  .byte $00, $00
MCFGOT:
  .byte $00, $00
MCFMTB:
  .byte $00, $00, $00, $00, $00, $00, $00, $00
  .byte $00, $00, $00, $00, $00, $00, $00, $00
