; OS syscall image at $D900 (ADR 0065, ADR 0110). go65 -root dir boots here with
; dir mounted as /. The image holds the syscall jump table (include/os.asm), the
; file-device syscall stubs, the image loader (ADR 0108) and a boot stub that
; loads /bin/sh into $BB00-$C7FF and runs it. The prompt, built-ins, pipelines,
; queue and line editor are the shell, examples/bin/sh.asm.
;
; Syscalls store a request code (13-22, 24, 26-29) at $93 and call YIELD; the host
; works on the mounted root and sets ERRNO, so carry clear means success.
; Zero page: $A0-$AF syscall arguments.
; RAM: IOBUF $0400, CWDBUF $0500.

YIELD    = $F7F0
HEXHI    = $F7C0 ; the monitor's shared hex output (ADR 0109)
HEXLO    = $F7C3
OSREQ    = $93
PATHPTR  = $A0
FD       = $A2
OMODE    = $A3
COUNT    = $A4
ERRNO    = $A6
DFLAG    = $A7
SIZE     = $A8
ENTRY    = $AB
PRLO     = $BD ; print / compare pointer
PRHI     = $BE
IOBUF    = $0400
CWDBUF   = $0500
FILECMD  = $08C0 ; file device (ADR 0099)
FILEERR  = $08C1
FILEHND  = $08C2
FILEMOD  = $08C3
FILEPTH  = $08C4
FILEBUF  = $08C6
FILECNT  = $08C8
FILEDIR  = $08CA
FILESIZ  = $08CB
MMMAIN   = $0880 ; memory manager (ADR 0067): the stage list lives in bank 1
MMOFF    = $0882
MMBANK   = $0884
MMLEN    = $0885
MMCMD    = $0887
MMSTASH  = $00
EIMAGE   = 201 ; the host found an image: its path is in IOBUF, load it with ldimg (ADR 0108)
ENOEXEC  = 8
FOPEN    = 1
FREAD    = 2
FCLOSE   = 4
COUT     = $FDED
MONITOR  = $F000
KSETPAL  = $FFDE
KCLS     = $FFE7
PALPTR   = $0A ; SETPAL source pointer ($0A/$0B)
TEMPA    = $47
CLRCOL   = $F0 ; white on black, the color after clear
CLRNOW   = $4D ; $F0 with CLRCHK $0F: the next prompt is white on black
CLRCHK   = $4E
SHBASE   = $BB00 ; the shell image: its entry table starts here (ADR 0110)
SHABORT  = $BB03
SHWARM   = $BB06
SHQUEUE  = $BB09
SHEND    = $C800 ; the first byte above the shell region
LDRES    = $5B ; nonzero while the boot load may write the shell region

* = $D900
  JMP sys_open
  JMP sys_read
  JMP sys_write
  JMP sys_close
  JMP sys_rdir
  JMP sys_chdir
  JMP sys_mkdir
  JMP sys_getcwd
  JMP sys_exec
  JMP sys_screen
  JMP boot
  JMP shabort
  JMP shwarm
  JMP sys_load
  JMP sys_remove
  JMP sys_rename
  JMP sys_stat
  JMP SHQUEUE
  JMP sys_clear

sys_open:
  LDA #1
  BNE filecall
sys_read:
  LDA #2
  BNE filecall
sys_write:
  LDA #3
  BNE filecall
sys_close:
  LDA FD
  CMP #$FF
  BNE closeone
  LDA #16
  BNE syscall
closeone:
  LDA #4
  BNE filecall
sys_rdir:
  LDA #6
  BNE filecall
sys_chdir:
  LDA #7
  BNE filecall
sys_mkdir:
  LDA #8
  BNE filecall
sys_getcwd:
  LDA #9
  BNE filecall
sys_exec:
  LDA #21
  BNE sl_call
sys_load:
  LDA #24
sl_call:
  JSR syscall
  BCC sl_ret
  CMP #EIMAGE
  BNE sl_fail
  JMP ldrun
sl_fail:
  SEC
sl_ret:
  RTS
sys_remove:
  LDA #10
  BNE filecall
sys_rename:
  LDA #11
  BNE filecall
sys_stat:
  LDA #12
  BNE filecall
sys_screen:
  STA OMODE
  LDA #22
syscall:
  STA OSREQ
  JSR YIELD
  LDA ERRNO
  CMP #1
  RTS

; File calls run on the file device (ADR 0099): A = command. The zero-page
; arguments go to the port, the result comes back, and DFLAG and SIZE are set
; only by a successful open, stat, or readdir that returned a name.
filecall:
  TAX
  LDA PATHPTR
  STA FILEPTH
  LDA PATHPTR+1
  STA FILEPTH+1
  LDA FD
  STA FILEHND
  LDA OMODE
  STA FILEMOD
  LDA COUNT
  STA FILECNT
  LDA COUNT+1
  STA FILECNT+1
  LDA #0
  STA FILEBUF
  LDA #>IOBUF
  CPX #9
  BNE fcbuf
  LDA #>CWDBUF
fcbuf:
  STA FILEBUF+1
  CPX #2
  BNE fcrun
  LDA #0
  STA FILECNT
  LDA #1
  STA FILECNT+1
fcrun:
  STX FILECMD
  LDA FILEHND
  STA FD
  LDA FILECNT
  STA COUNT
  LDA FILECNT+1
  STA COUNT+1
  LDA FILEERR
  STA ERRNO
  BNE fcdone
  CPX #6
  BNE fcinfo
  LDA COUNT
  ORA COUNT+1
  BEQ fcdone
fcinfo:
  CPX #1
  BEQ fccopy
  CPX #6
  BEQ fccopy
  CPX #12
  BNE fcdone
fccopy:
  LDA FILEDIR
  STA DFLAG
  LDA FILESIZ
  STA SIZE
  LDA FILESIZ+1
  STA SIZE+1
  LDA FILESIZ+2
  STA SIZE+2
fcdone:
  LDA ERRNO
  CMP #1
  RTS


; SYSCLEAR: put palette slots 0-15 back to the default text colors and the
; hires slots 16-255 back to the default gray ramp, blank the text page, and
; make the next prompt white on black (CLRNOW and CLRCHK are the shell's, ADR 0098).
sys_clear:
  LDA #<pal_text
  STA PALPTR
  LDA #>pal_text
  STA PALPTR+1
  LDX #0
cl_text:
  STX TEMPA
  JSR KSETPAL
  LDA PALPTR
  CLC
  ADC #4
  STA PALPTR
  BCC cl_nc
  INC PALPTR+1
cl_nc:
  LDX TEMPA
  INX
  CPX #16
  BNE cl_text
  LDA #<IOBUF     ; slots 16-255: gray i,i,i opaque, as the host boots them
  STA PALPTR
  LDA #>IOBUF
  STA PALPTR+1
  LDA #255
  STA IOBUF+3
  LDA #16
  STA TEMPA
cl_ramp:
  STA IOBUF
  STA IOBUF+1
  STA IOBUF+2
  LDX TEMPA
  JSR KSETPAL
  INC TEMPA
  LDA TEMPA
  BNE cl_ramp
  JSR KCLS
  LDA #CLRCOL
  STA CLRNOW
  LDA #$0F
  STA CLRCHK
  RTS


; Default RGBA of the 16 text palette slots (internal/text defaultPalette).
pal_text:
  .byte 0, 0, 0, 255
  .byte 152, 40, 40, 255
  .byte 40, 136, 48, 255
  .byte 152, 80, 40, 255
  .byte 40, 48, 136, 255
  .byte 136, 40, 136, 255
  .byte 40, 136, 136, 255
  .byte 170, 170, 170, 255
  .byte 85, 85, 85, 255
  .byte 255, 85, 85, 255
  .byte 85, 255, 85, 255
  .byte 255, 255, 85, 255
  .byte 85, 85, 255, 255
  .byte 255, 85, 255, 255
  .byte 85, 255, 255, 255
  .byte 255, 255, 255, 255

; Cold entry: load /bin/sh (the image, else the source) with the shell region
; open to the load, and run it. Without one, say why and start the monitor.
boot:
  LDA #1
  STA LDRES
  LDA #<p_sh
  STA PATHPTR
  LDA #>p_sh
  STA PATHPTR+1
  JSR sys_load
  BCC bt_run
  LDA #<p_sha
  STA PATHPTR
  LDA #>p_sha
  STA PATHPTR+1
  JSR sys_load
  BCC bt_run
  LDA #0
  STA LDRES
  LDA #<m_nosh
  LDX #>m_nosh
  JSR bt_puts
  LDA IOBUF
  BEQ bt_cr
  LDA #<m_colon
  LDX #>m_colon
  JSR bt_puts
  LDA #<IOBUF
  LDX #>IOBUF
  JSR bt_puts
bt_cr:
  LDA #$0D
  JSR COUT
  JMP MONITOR
bt_run:
  LDA #0
  STA LDRES
  JMP (ENTRY)

bt_puts:
  STA PRLO
  STX PRHI
  LDY #0
bt_lp:
  LDA (PRLO),Y
  BEQ bt_end
  JSR COUT
  INY
  BNE bt_lp
bt_end:
  RTS

; The host stops a program, or the monitor's X or Q returns: enter the
; resident shell when it is loaded, else the monitor.
shabort:
  LDA SHBASE
  CMP #$4C
  BNE shwarm_no
  JMP SHABORT
shwarm:
  LDA SHBASE
  CMP #$4C
  BNE shwarm_no
  JMP SHWARM
shwarm_no:
  JMP MONITOR

p_sh:
  .text "/bin/sh"
  .byte 0
p_sha:
  .text "/bin/sh.asm"
  .byte 0
m_nosh:
  .text "no /bin/sh"
  .byte 0
m_colon:
  .text ": "
  .byte 0

; Image loader (ADR 0108). The host leaves the path of an image in IOBUF with
; EIMAGE: a file in the root, or /dev/image for one it built. A plain image is
; a load address and bytes. An extended image is $FFFF, the load address, the
; length, the entry, the bytes, a segment count, and per segment its number,
; length and bytes. Pass 0 reads the whole file and checks it; pass 1 reads
; it again and writes, so a refused image changes nothing. Segments go to
; their overlay slot through the memory manager, but 6 to 31 stay in the file,
; where the program reads them (ADR 0130). Zero page $50-$5A and
; $A4/$A5/$A7 are scratch; the block buffer is $0700.
LDBI     = $50 ; next byte in the block
LDBC     = $51 ; bytes in the block
LDPS     = $52 ; pass
LDDL     = $53 ; write pointer ($53/$54)
LDDH     = $54
LDRL     = $55 ; bytes left ($55/$56)
LDRH     = $56
LDNN     = $57 ; chunk size, then message length
LDT0     = $58
LDT1     = $59
LDSC     = $5A ; segments left
LDEH     = $5C ; end of the main bytes ($5C/$5D)
LDEL     = $5D
LDSO     = $A4 ; segment offset ($A4/$A5)
LDSB     = $A7 ; segment bank, 0 while the main bytes are read
LDBF     = $0700
LDSLOTS  = 6 ; segments below this have a bank slot, the others stay in the file (ADR 0130)
LDSEGS   = 32

; Load the image the host named: PATHPTR to IOBUF, then ldimg. On failure the
; machine forgets the program the host started, and the text is in IOBUF.
ldrun:
  LDA PATHPTR
  PHA
  LDA PATHPTR+1
  PHA
  LDA #<IOBUF
  STA PATHPTR
  LDA #>IOBUF
  STA PATHPTR+1
  JSR ldimg
  BCC lr_ok
  LDA #16
  JSR syscall     ; close every handle, end the program
  LDA #ENOEXEC
  SEC
lr_ok:
  TAX             ; give the caller its path pointer back; carry is kept
  PLA
  TAY
  PLA
  STA PATHPTR
  STY PATHPTR+1
  TXA
  RTS

; Load the image at PATHPTR -> ENTRY. Carry set: the text is in IOBUF.
ldimg:
  LDA #0
  STA LDPS
ld_pass:
  JSR ld_open
  BCS ld_ret
  JSR ld_body
  PHP
  JSR ld_close
  PLP
  BCS ld_bad
  INC LDPS
  LDA LDPS
  CMP #2
  BCC ld_pass
  CLC
  RTS
ld_bad:
  LDA #ENOEXEC
  SEC
ld_ret:
  RTS

ld_open:
  LDA PATHPTR
  STA FILEPTH
  LDA PATHPTR+1
  STA FILEPTH+1
  LDA #0
  STA FILEMOD
  LDA #FOPEN
  STA FILECMD
  LDA FILEERR
  BNE ld_oerr
  LDA FILEHND
  STA FD
  LDA #0
  STA LDBI
  STA LDBC
  CLC
  RTS
ld_oerr:
  PHA
  LDA #<m_lop
  LDX #>m_lop
  JSR ld_err
  PLA
  SEC
  RTS

ld_close:
  LDA FD
  STA FILEHND
  LDA #FCLOSE
  STA FILECMD
  RTS

; Refill the block: carry set at the end of the file.
ld_fill:
  LDA #<LDBF
  STA FILEBUF
  LDA #>LDBF
  STA FILEBUF+1
  LDA #255
  STA FILECNT
  LDA #0
  STA FILECNT+1
  LDA FD
  STA FILEHND
  LDA #FREAD
  STA FILECMD
  LDA FILEERR
  BNE ld_eof
  LDA FILECNT
  BEQ ld_eof
  STA LDBC
  LDA #0
  STA LDBI
  CLC
  RTS
ld_eof:
  SEC
  RTS

; The next byte in A; carry set at the end of the file.
ld_byte:
  LDX LDBI
  CPX LDBC
  BCC ld_have
  JSR ld_fill
  BCS ld_bret
  LDX LDBI
ld_have:
  LDA LDBF,X
  INC LDBI
  CLC
ld_bret:
  RTS

; The next two bytes in LDT0/LDT1.
ld_word:
  JSR ld_byte
  BCS ld_wret
  STA LDT0
  JSR ld_byte
  BCS ld_wret
  STA LDT1
  CLC
ld_wret:
  RTS

; Read, check and (in pass 1) place the image. Carry set: text in IOBUF.
ld_body:
  LDA #0
  STA LDSB
  LDA FILESIZ+2
  ORA FILESIZ+1
  BNE ld_szok
  LDA FILESIZ
  CMP #3
  BCS ld_szok
  LDA #<m_lnx
  LDX #>m_lnx
  JMP ld_err
ld_szok:
  JSR ld_word
  BCS ld_tj
  LDA LDT0
  AND LDT1
  CMP #$FF
  BEQ ld_ext
  LDA LDT0
  STA LDDL
  STA ENTRY
  LDA LDT1
  STA LDDH
  STA ENTRY+1
  LDA FILESIZ+2
  BNE ld_huge
  LDA FILESIZ
  SEC
  SBC #2
  STA LDRL
  LDA FILESIZ+1
  SBC #0
  STA LDRH
  JMP ld_main
ld_huge:
  LDA #$FF
  STA LDRL
  STA LDRH
  JMP ld_main
ld_tj:
  JMP ld_trunc
ld_ext:
  JSR ld_word
  BCS ld_tj
  LDA LDT0
  STA LDDL
  LDA LDT1
  STA LDDH
  JSR ld_word
  BCS ld_tj
  LDA LDT0
  STA LDRL
  LDA LDT1
  STA LDRH
  JSR ld_word
  BCS ld_tj
  LDA LDT0
  STA ENTRY
  LDA LDT1
  STA ENTRY+1
  JSR ld_main
  BCS ld_sret
  JSR ld_byte
  BCS ld_tj
  STA LDSC
  JMP ld_sloop
ld_tk:
  JMP ld_trunc
ld_sloop:
  LDA LDSC
  BEQ ld_sdone
  JSR ld_byte
  BCS ld_tk
  STA LDSB
  JSR ld_word
  BCS ld_tk
  LDA LDSB
  CMP #LDSEGS
  BCC ld_slot
  LDA #<m_lsl
  LDX #>m_lsl
  JMP ld_ovl
ld_slot:
  LDA LDT0
  STA LDRL
  LDA LDT1
  STA LDRH
  CMP #$40
  BCC ld_fits
  BNE ld_toobig
  LDA LDRL
  BEQ ld_fits
ld_toobig:
  LDA #<m_lbg
  LDX #>m_lbg
  JMP ld_ovl
ld_fits:
  LDA LDPS
  PHA
  LDX LDSB
  CPX #LDSLOTS
  BCC ld_bank
  LDA #0          ; a segment that stays in the file: skip it in pass 1 too
  STA LDPS
  BEQ ld_seat
ld_bank:
  LDA #0
  STA LDSO
  LDA ld_soff,X
  STA LDSO+1
  LDA ld_sbnk,X
  STA LDSB
ld_seat:
  JSR ld_eat
  PLA
  STA LDPS
  BCS ld_tk
  DEC LDSC
  JMP ld_sloop
ld_sdone:
  CLC
ld_sret:
  RTS

ld_trunc:
  LDA #<m_ltr
  LDX #>m_ltr
  JMP ld_err

; The main bytes: check the range, then eat them.
ld_main:
  LDA LDRL
  ORA LDRH
  BNE ld_mgo
  CLC
  RTS
ld_mgo:
  CLC
  LDA LDDL
  ADC LDRL
  TAX
  LDA LDDH
  ADC LDRH
  BCS ld_fw
  STA LDEH
  STX LDEL
  CMP #$D0
  BCC ld_mos
  BNE ld_fw
  CPX #0
  BNE ld_fw
ld_mos:
  LDA LDDH
  CMP #$0A
  BCS ld_msh
  LDA LDDL
  STA LDT0
  LDA LDDH
  STA LDT1
  LDA #<m_los
  LDX #>m_los
  JMP ld_errh
ld_msh:
  LDA LDRES
  BNE ld_mw
  LDA LDDH
  CMP #>SHEND
  BCS ld_mw
  LDA LDEH
  CMP #>SHBASE
  BCC ld_mw
  BNE ld_mshe
  LDA LDEL
  BEQ ld_mw
ld_mshe:
  LDA #0
  STA LDT0
  LDA #>SHBASE
  STA LDT1
  LDA LDDH
  CMP #>SHBASE
  BCC ld_mshm
  LDA LDDL
  STA LDT0
  LDA LDDH
  STA LDT1
ld_mshm:
  LDA #<m_lsh
  LDX #>m_lsh
  JMP ld_errh
ld_fw:
  LDA #0
  STA LDT0
  LDA #$D0
  STA LDT1
  LDA LDDH
  CMP #$D0
  BCC ld_fwm
  LDA LDDL
  STA LDT0
  LDA LDDH
  STA LDT1
ld_fwm:
  LDA #<m_lfw
  LDX #>m_lfw
  JMP ld_errh
ld_mw:
  JSR ld_eat
  BCC ld_mdone
  JMP ld_trunc
ld_mdone:
  CLC
  RTS

; Eat LDRL/LDRH bytes: skip them in pass 0, store them at LDDL (main) or
; stash them in the bank LDSB at LDSO (a segment) in pass 1.
ld_eat:
  LDA LDRL
  ORA LDRH
  BNE ld_ehas
  CLC
  RTS
ld_ehas:
  LDX LDBI
  CPX LDBC
  BCC ld_eavl
  JSR ld_fill
  BCC ld_eavl
  RTS
ld_eavl:
  LDA LDBC
  SEC
  SBC LDBI
  STA LDNN
  LDA LDRH
  BNE ld_euse
  LDA LDRL
  CMP LDNN
  BCS ld_euse
  STA LDNN
ld_euse:
  LDA LDPS
  BEQ ld_eadv
  LDA LDSB
  BNE ld_estash
  LDX LDBI
  LDY #0
ld_ecp:
  LDA LDBF,X
  STA (LDDL),Y
  INX
  INY
  CPY LDNN
  BCC ld_ecp
  CLC
  LDA LDDL
  ADC LDNN
  STA LDDL
  BCC ld_eadv
  INC LDDH
  JMP ld_eadv
ld_estash:
  LDA LDBI
  STA MMMAIN
  LDA #>LDBF
  STA MMMAIN+1
  LDA LDSO
  STA MMOFF
  LDA LDSO+1
  STA MMOFF+1
  LDA LDSB
  STA MMBANK
  LDA LDNN
  STA MMLEN
  LDA #0
  STA MMLEN+1
  LDA #MMSTASH
  STA MMCMD
  CLC
  LDA LDSO
  ADC LDNN
  STA LDSO
  BCC ld_eadv
  INC LDSO+1
ld_eadv:
  CLC
  LDA LDBI
  ADC LDNN
  STA LDBI
  SEC
  LDA LDRL
  SBC LDNN
  STA LDRL
  BCS ld_eat2
  DEC LDRH
ld_eat2:
  JMP ld_eat

; Error text: A/X = the message. ld_errh adds LDT1/LDT0 as four hex digits,
; ld_ovl adds the segment number LDSB and the tail at ld_ovt.
ld_err:
  LDY #0
  STY LDNN
  JSR ld_msg
  JMP ld_fin
ld_errh:
  LDY #0
  STY LDNN
  JSR ld_msg
  JSR ld_hex
  JMP ld_fin
ld_ovl:
  PHA
  TXA
  PHA
  LDY #0
  STY LDNN
  LDA #<m_lov
  LDX #>m_lov
  JSR ld_msg
  JSR ld_dec
  PLA
  TAX
  PLA
  JSR ld_msg
ld_fin:
  LDX LDNN
  LDA #0
  STA IOBUF,X
  SEC
  RTS

; Append the text at A/X to IOBUF at LDNN.
ld_msg:
  STA PRLO
  STX PRHI
  LDY #0
  LDX LDNN
ld_mc:
  LDA (PRLO),Y
  BEQ ld_mend
  STA IOBUF,X
  INX
  INY
  BNE ld_mc
ld_mend:
  STX LDNN
  RTS

ld_hex:
  LDA LDT1
  JSR ld_hb
  LDA LDT0
ld_hb:
  PHA
  JSR HEXHI
  JSR ld_put
  PLA
  JSR HEXLO
ld_put:
  LDY LDNN
  STA IOBUF,Y
  INC LDNN
  RTS

; Append LDSB in decimal.
ld_dec:
  LDA #0
  STA LDT0
  LDA LDSB
  LDX #100
  JSR ld_dd
  LDX #10
  JSR ld_dd
  CLC
  ADC #$30
  JMP ld_put
ld_dd:
  STX LDT1
  LDX #$2F
ld_dd1:
  INX
  SEC
  SBC LDT1
  BCS ld_dd1
  ADC LDT1
  PHA
  TXA
  CMP #$30
  BNE ld_ddp
  LDX LDT0
  BEQ ld_ddn
ld_ddp:
  STA LDT0
  JSR ld_put
ld_ddn:
  PLA
  RTS

; Overlay slots (ADR 0091, ADR 0110): four 16 KB in bank 3, then two in bank 2 from $8000.
ld_soff:
  .byte $00, $40, $80, $C0, $80, $C0
ld_sbnk:
  .byte 3, 3, 3, 3, 2, 2

m_lnx:
  .text "not an executable"
  .byte 0
m_lfw:
  .text "writes firmware at $"
  .byte 0
m_los:
  .text "writes OS memory at $"
  .byte 0
m_lsh:
  .text "writes shell memory at $"
  .byte 0
m_lov:
  .text "overlay "
  .byte 0
m_lsl:
  .text " has no slot in the store"
  .byte 0
m_lbg:
  .text " is larger than its slot"
  .byte 0
m_ltr:
  .text "truncated image"
  .byte 0
m_lop:
  .text "cannot open image"
  .byte 0

; ---------------------------------------------------------------------------
; Texts and routines of /bin/sh that live in gaps of the ROM (ADR 0128), so
; that the resident shell has room. include/os.asm names the two entries and
; the codes.
; ---------------------------------------------------------------------------
ENOENT   = 2
EACCES   = 13
EBUSY    = 16
EEXIST   = 17
ENOTDIR  = 20
EISDIR   = 21
EMFILE   = 24
EMFA     = 128
EMCN     = 129
EMC      = 130
EMTMR    = 131
EMMIS    = 132
EMTWO    = 133
EMLNG    = 134
EMARGS   = 135
EMWILD   = 136
EMCNF    = 137
EMMISS   = 138
EMMANY   = 139
NUMB     = $42 ; 24-bit number ($42-$44)
DIGF     = $45 ; a digit was printed
DIGC     = $46
NUMT     = $48
NUMX     = $49

; SYSERRT: A = an error code or one of the shell's message codes. Returns the
; address of its text, NUL-terminated, in A (low) and X (high). An unknown
; code is "I/O error". Clobbers Y.
* = $D870
syserrt:
  LDY #0
et_find:
  LDX etcode,Y
  BEQ et_got
  CMP etcode,Y
  BEQ et_got
  INY
  BNE et_find
et_got:
  LDX ethi,Y
  LDA etlo,Y
  RTS
etcode:
  .byte ENOENT, EACCES, EBUSY, EEXIST, ENOTDIR, EISDIR, EMFILE, EMFA
  .byte EMCN, EMC, EMTMR, EMMIS, EMTWO, EMLNG, EMARGS, EMWILD
  .byte EMCNF, EMMISS, EMMANY, 0
etlo:
  .byte <t_noent, <t_acces, <t_busy, <t_exist, <t_notdir, <t_isdir, <t_mfile, <t_mfa
  .byte <t_mcn, <t_mc, <t_tmr, <t_mis, <t_two, <t_lng, <t_args, <t_wild
  .byte <t_cnf, <t_miss, <t_many, <t_io
ethi:
  .byte >t_noent, >t_acces, >t_busy, >t_exist, >t_notdir, >t_isdir, >t_mfile, >t_mfa
  .byte >t_mcn, >t_mc, >t_tmr, >t_mis, >t_two, >t_lng, >t_args, >t_wild
  .byte >t_cnf, >t_miss, >t_many, >t_io
t_busy:
  .text "File is the output"
  .byte 0
t_mfa:
  .text "missing file after "
  .byte 0
t_cnf:
  .text "command not found"
  .byte $0D, 0

* = $DF8E
t_noent:
  .text "No such file or directory"
  .byte 0
t_miss:
  .text "missing operand"
  .byte 0
t_wild:
  .text "misplaced wildcard"
  .byte 0

* = $FEBA
t_notdir:
  .text "Not a directory"
  .byte 0
t_many:
  .text "too many operands"
  .byte 0
t_acces:
  .text "Permission denied"
  .byte 0
t_mc:
  .text "missing command"
  .byte 0

* = $EFC8
t_lng:
  .text "redirect paths too long"
  .byte 0
t_tmr:
  .text "too many redirects"
  .byte 0
t_exist:
  .text "File exists"
  .byte 0

* = $EEEA
t_mfile:
  .text "Too many open files"
  .byte 0

* = $FDCC
t_mcn:
  .text "missing command near |"
  .byte 0
t_io:
  .text "I/O error"
  .byte 0

* = $F7DB
t_args:
  .text "too many arguments"
  .byte 0

* = $FDF0
t_isdir:
  .text "Is a directory"
  .byte 0

* = $FC8E
t_two:
  .text "too many commands"
  .byte 0

MTLINE   = $0200
MTEND    = $B4 ; end of the pattern in the line
MTSTAR   = $B8 ; pattern offset after the last *, 0 before one
MTNAME   = $B9 ; where in the name that * stops

; SYSMATCH: does the NUL-terminated name in IOBUF match the pattern at $0200 + X
; (X above 0) up to $0200 + MTEND? * is any run of characters, ? is one. Carry
; set when it does. Clobbers A, X, Y, MTSTAR and MTNAME.
* = $EA1C
sysmatch:
  LDY #0
  STY MTSTAR
gm_next:
  CPX MTEND
  BEQ gm_pend
  LDA MTLINE,X
  CMP #$2A
  BEQ gm_star
  LDA IOBUF,Y
  BEQ gm_no       ; the name ended first
  CMP MTLINE,X
  BEQ gm_both
  LDA MTLINE,X
  CMP #$3F
  BNE gm_back
gm_both:
  INX
  INY
  BNE gm_next
gm_star:
  INX
  STX MTSTAR
  STY MTNAME
  BNE gm_next
gm_pend:
  LDA IOBUF,Y
  BEQ gm_yes
gm_back:
  LDX MTSTAR       ; let the last * take one more character
  BEQ gm_no
  LDY MTNAME
  INY
  STY MTNAME
  BNE gm_next
gm_yes:
  SEC
  RTS
gm_no:
  CLC
  RTS

t_mis:
  .text "misplaced redirect"
  .byte 0

* = $EF33
; SYSNUM8: print the 24-bit number NUMB as eight right-aligned decimal columns.
; Clobbers A, X, NUMB and $45-$49.
sysnum8:
  LDX #0
  STX DIGF
n_dig:
  LDA #0
  STA DIGC
n_sub:
  SEC
  LDA NUMB
  SBC p10lo,X
  STA TEMPA
  LDA NUMB+1
  SBC p10md,X
  STA NUMT
  LDA NUMB+2
  SBC p10hi,X
  BCC n_put
  STA NUMB+2
  LDA NUMT
  STA NUMB+1
  LDA TEMPA
  STA NUMB
  INC DIGC
  JMP n_sub
n_put:
  LDA DIGC
  ORA DIGF
  BNE n_digit
  CPX #7
  BEQ n_digit
  LDA #$20
  BNE n_out
n_digit:
  LDA #1
  STA DIGF
  LDA DIGC
  ORA #$30
n_out:
  STX NUMX
  JSR COUT
  LDX NUMX
  INX
  CPX #8
  BNE n_dig
  RTS
; Powers of ten 10^7 .. 10^0, 24-bit.
p10lo:
  .byte $80, $40, $A0, $10, $E8, $64, $0A, $01
p10md:
  .byte $96, $42, $86, $27, $03, $00, $00, $00
p10hi:
  .byte $98, $0F, $01, $00, $00, $00, $00, $00
