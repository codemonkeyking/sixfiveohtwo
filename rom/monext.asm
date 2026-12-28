; Monitor extension at $D000 (ADR 0063, 0064). The $F000 monitor is full, so the
; work it used to hand to the host lives here: the D listing, one-line
; assembly and line-entry deposits, and the screen clear for CLS and the
; cold entry. The monitor calls the jump table below. The only thing here that
; yields is a listing, to ask for names.
;
; In:  line $0200 length $3B, scan position $3C, address $29/$2A, end
;      $2B/$2C, line-entry flag $1F and next address $20/$21.
; Zero page: $40-$47 scratch, $94-$9F (the monitor owns $93-$9F).
; Kernal output clobbers $00-$09, so mout saves them in $50-$59 as the
; monitor's COUT does, and the operator's zero page survives.

KCOUT  = $FDED
KTEXT  = $FFC0
KCLS   = $FFE7
KSCROLL = $FFEA
RDKEY = $FD0C
YIELD  = $F7F0
MONREQ = $93
MMMAIN = $0880
MMOFF  = $0882
MMBANK = $0884
MMLEN  = $0885
MMCMD  = $0887
BANKN    = $94 ; bank 0-3
BADR    = $95 ; current offset, also the bank 0 pointer
BREM    = $97 ; end offset, then bytes left minus one
BLAST    = $99 ; bytes in this row minus one
TVLO   = $9A
TVHI   = $9B
BKROW  = $40 ; row buffer $40-$47
SLASH  = $2F
CURPTR = $90
CURSAV = $92
buffer = $0200
HEXHI  = $F7C0 ; the monitor's shared hex routines (ADR 0109)
HEXLO  = $F7C3
HEXVAL = $F7C6
TOUPPER = $F7C9
LINLN  = $3B
LINPS  = $3C
ADRLO  = $29
ADRHI  = $2A
ENDLO  = $2B
ENDHI  = $2C
CONT   = $1F
NXTLO  = $20
NXTHI  = $21
PACK   = $26
MONCOL = $70
ZSAVE  = $50
MNEM0  = $40 ; three upper-case mnemonic letters $40-$42
OPST   = $43 ; where the operand starts
PTRLO  = $44 ; write / read pointer
PTRHI  = $45
ORGLO  = $46 ; D origin
ORGHI  = $47
OPCOD    = $94
MNIDX    = $95
MODE   = $96
NBYT   = $97
B1     = $98
B2     = $99
VALLO  = $9A
VALHI  = $9B
NDIG   = $9C
IX     = $9D
IXPRV    = $9E
WPASS  = $9F
OUTA   = $4F
OUTX   = $4E
OUTY   = $4D
NMNEM  = 56

* = $D000
  JMP dislist
  JMP asmline
  JMP clscmd
  JMP coldclr
  JMP asmcont
  JMP rdkey_cur
  JMP disline
  JMP prbuf

; ---------------------------------------------------------------- output

; Swap $00-$09 with $50-$59: once before a kernal call that clobbers
; them, once after, so the operator's bytes come back.
kswap:
  LDX #9
kw_lp:
  LDA $00,X
  LDY ZSAVE,X
  STA ZSAVE,X
  STY $00,X
  DEX
  BPL kw_lp
  RTS

; COUT that keeps A, X, Y and the operator's $00-$09.
mout:
  STA OUTA
  STX OUTX
  STY OUTY
  JSR kswap
  LDA OUTA
  JSR KCOUT
  JSR kswap
  LDX OUTX
  LDY OUTY
  LDA OUTA
  RTS

mhex:
  PHA
  JSR HEXHI
  JSR mout
  PLA
  JSR HEXLO
  JMP mout

mcr:
  LDA #$0D
  BNE mout

msp:
  LDA #$20
  BNE mout

; Print the string at strtab+X up to its NUL.
pstr:
  LDA strtab,X
  BEQ ps_out
  JSR mout
  INX
  BNE pstr
ps_out:
  RTS

; "$hhll: " for the word in A (hi) and X (lo).
paddr:
  PHA
  LDA #$24
  JSR mout
  PLA
  JSR mhex
  TXA
  JSR mhex
  LDA #$3A
  JSR mout
  JMP msp

; ---------------------------------------------------------------- clear

; Blank the page in the monitor color and home the cursor.
coldclr:
  LDA #MONCOL
  STA PACK
  JSR kswap
  JSR KCLS
  JMP kswap

; C=0 and the screen cleared when the line from $3C is CLS with optional
; trailing spaces; C=1 and nothing changed otherwise.
; A digit then "/" starts a bank line (1/400.44F): drop this call's return,
; serve the line here, and return to the monitor's caller, so the monitor
; spends no bytes on it (ADR 0107).
clscmd:
  LDY LINPS
  LDA buffer,Y
  CMP #$30
  BCC cc_word
  CMP #$3A
  BCS cc_word
  INY
  CPY LINLN
  BEQ cc_word
  LDA buffer,Y
  CMP #SLASH
  BNE cc_word
  PLA
  PLA
  JMP bankent
cc_word:
  LDY LINPS
  LDX #0
cc_lp:
  CPY LINLN
  BEQ cc_no
  LDA buffer,Y
  JSR upper
  CMP w_cls,X
  BNE cc_no
  INY
  INX
  CPX #3
  BNE cc_lp
cc_sp:
  CPY LINLN
  BEQ cc_yes
  LDA buffer,Y
  CMP #$20
  BNE cc_no
  INY
  BNE cc_sp
cc_no:
  SEC
  RTS
cc_yes:
  JSR KTEXT
  JSR coldclr
  LDA #0
  STA CONT
  CLC
  RTS

; ---------------------------------------------------------------- listing

; D: list from $29/$2A through $2B/$2C, wrapping at 16 bits, stopping
; when the listing comes back to its origin.
dislist:
  LDA ADRLO
  STA ORGLO
  LDA ADRHI
  STA ORGHI
dl_lp:
  JSR inrange
  BCS dl_out
  LDA ADRLO
  LDX ADRHI
  JSR getname
  BEQ dl_row
  JSR prbuf
  LDA #$3A
  JSR mout
  JSR mcr
dl_row:
  JSR disline
  LDA ADRLO
  CMP ORGLO
  BNE dl_lp
  LDA ADRHI
  CMP ORGHI
  BNE dl_lp
dl_out:
  RTS

; C=0 when $29/$2A lies in origin..end (wrapping), else C=1.
inrange:
  LDA ENDLO
  CMP ORGLO
  LDA ENDHI
  SBC ORGHI
  BCC ir_wrap
  JSR cur_ge_org
  BCC ir_no
  JSR end_ge_cur
  BCC ir_no
ir_yes:
  CLC
  RTS
ir_wrap:
  JSR cur_ge_org
  BCS ir_yes
  JSR end_ge_cur
  BCS ir_yes
ir_no:
  SEC
  RTS

cur_ge_org:
  LDA ADRLO
  CMP ORGLO
  LDA ADRHI
  SBC ORGHI
  RTS

end_ge_cur:
  LDA ENDLO
  CMP ADRLO
  LDA ENDHI
  SBC ADRHI
  RTS

; Print one listing row for $29/$2A and advance it past the instruction.
disline:
  LDY #0
  LDA (ADRLO),Y
  STA OPCOD
  TAX
  LDA opmnem,X
  STA MNIDX
  BPL dn_known
  LDA #1
  STA NBYT
  BNE dn_bytes
dn_known:
  JSR getmode
  STA MODE
  TAX
  LDA modelen,X
  STA NBYT
dn_bytes:
  LDY #1
  LDA (ADRLO),Y
  STA B1
  INY
  LDA (ADRLO),Y
  STA B2
  LDA ADRHI
  LDX ADRLO
  JSR paddr
  LDA OPCOD
  JSR mhex
  LDA NBYT
  CMP #1
  BEQ dn_pad
  JSR msp
  LDA B1
  JSR mhex
  LDA NBYT
  CMP #2
  BEQ dn_pad
  JSR msp
  LDA B2
  JSR mhex
dn_pad:
  LDX NBYT
  LDA padlen,X
  TAX
dn_pl:
  JSR msp
  DEX
  BNE dn_pl
  LDA MNIDX
  BPL dn_mnem
  LDX #s_byte
  JSR pstr
  LDA OPCOD
  JSR mhex
  JMP dn_end
dn_mnem:
  ASL A
  ADC MNIDX
  TAX
  LDA mnames,X
  JSR mout
  LDA mnames+1,X
  JSR mout
  LDA mnames+2,X
  JSR mout
  LDX MODE
  LDA mpre,X
  TAX
  JSR pstr
  LDX MODE
  LDA mval,X
  BEQ dn_suf
  CMP #1
  BEQ dn_b
  CMP #2
  BEQ dn_w
  ; relative: target = address + 2 + signed B1
  LDA B1
  ASL A
  LDA #0
  ADC #$FF
  EOR #$FF
  STA VALHI
  SEC
  LDA ADRLO
  ADC B1
  STA B1
  LDA ADRHI
  ADC VALHI
  STA B2
  INC B1
  BNE dn_w
  INC B2
dn_w:
  LDA B2
  JSR mhex
dn_b:
  LDA B1
  JSR mhex
dn_suf:
  LDX MODE
  LDA msuf,X
  TAX
  JSR pstr
  LDX MODE
  LDA mval,X
  CMP #2          ; a word, or 3 for the target of a branch
  BCC dn_end
  LDA B1
  LDX B2
  JSR getname
  BEQ dn_end
  JSR msp
  LDA #$3B
  JSR mout
  JSR msp
  JSR prbuf
dn_end:
  JSR mcr
  CLC
  LDA ADRLO
  ADC NBYT
  STA ADRLO
  BCC dn_out
  INC ADRHI
dn_out:
  RTS

; Ask the host for the name of the address in A (lo) and X (hi): it writes it
; to the line buffer. Z=1: there is none.
getname:
  STA VALLO
  STX VALHI
  LDA #0
  STA buffer
  LDA #37
  STA MONREQ
  JSR YIELD
  LDA buffer
  RTS

; Print the text in the line buffer up to its NUL.
prbuf:
  LDX #0
pb_lp:
  LDA buffer,X
  BEQ pb_out
  JSR mout
  INX
  BNE pb_lp
pb_out:
  RTS

; ---------------------------------------------------------------- assembly

; Line-entry continuation: deposit at the next address $20/$21.
asmcont:
  LDA NXTLO
  STA ADRLO
  LDA NXTHI
  STA ADRHI

; Deposit the payload (after the first ':' or the whole line) at $29/$2A:
; one instruction when its first word has three letters, else hex bytes.
; Echo the bytes and open line-entry, or report the line and close it.
asmline:
  LDY #0
al_colon:
  CPY LINLN
  BEQ al_nocolon
  LDA buffer,Y
  INY
  CMP #$3A
  BNE al_colon
  BEQ al_have
al_nocolon:
  LDY #0
al_have:
  STY IX
  JSR skipsp
  LDY IX
  LDX #0
al_tok:
  CPY LINLN
  BEQ al_tokend
  LDA buffer,Y
  CMP #$20
  BEQ al_tokend
  CMP #$09
  BEQ al_tokend
  INY
  INX
  BNE al_tok
al_tokend:
  CPX #3
  BEQ al_mnem
  JMP al_hex

al_mnem:
  LDY IX
  LDX #0
am_cp:
  LDA buffer,Y
  JSR upper
  STA MNEM0,X
  INY
  INX
  CPX #3
  BNE am_cp
  STY IX
  LDA #0
  STA MNIDX
  TAX
am_s:
  LDA mnames,X
  CMP MNEM0
  BNE am_n
  LDA mnames+1,X
  CMP MNEM0+1
  BNE am_n
  LDA mnames+2,X
  CMP MNEM0+2
  BEQ am_found
am_n:
  INX
  INX
  INX
  INC MNIDX
  LDA MNIDX
  CMP #NMNEM
  BNE am_s
  JMP al_err
am_found:
  LDA IX
  STA OPST
  JSR getc
  BNE am_opnd
  LDA #0
  JMP am_one
am_opnd:
  CMP #$23
  BNE am_nimm
  JSR getnum
  BCS am_bad
  JSR getc
  BNE am_bad
  LDA #2
  JMP am_one
am_nimm:
  CMP #$28
  BNE am_nind
  JSR getnum
  BCS am_bad
  JSR getc
  CMP #$2C
  BEQ am_ix
  CMP #$29
  BNE am_bad
  JSR getc
  BNE am_iy
  LDA #11
  JMP am_one
am_iy:
  CMP #$2C
  BNE am_bad
  JSR getc
  CMP #$59
  BNE am_bad
  JSR getc
  BNE am_bad
  LDA #10
  BNE am_one
am_ix:
  JSR getc
  CMP #$58
  BNE am_bad
  JSR getc
  CMP #$29
  BNE am_bad
  JSR getc
  BNE am_bad
  LDA #9
  BNE am_one
am_bad:
  JMP al_err
am_nind:
  CMP #$41
  BNE am_num
  JSR getc
  BNE am_num
  LDA #1
  BNE am_one
am_num:
  LDA OPST
  STA IX
  JSR getnum
  BCS am_bad
  JSR getc
  BEQ am_plain
  CMP #$2C
  BNE am_bad
  JSR getc
  CMP #$58
  BEQ am_x
  CMP #$59
  BNE am_bad
  JSR getc
  BNE am_bad
  LDA #5
  LDX #8
  BNE am_two
am_x:
  JSR getc
  BNE am_bad
  LDA #4
  LDX #7
  BNE am_two
am_plain:
  LDA #12
  JSR find
  BCS am_np
  JMP am_rel
am_np:
  LDA #3
  LDX #6
am_two:
  ; zero-page mode in A, absolute mode in X: zero page when it fits.
  LDY VALHI
  BNE am_abs
  STX B2
  JSR find
  BCC am_enc
  LDX B2
am_abs:
  TXA
am_one:
  JSR find
  BCS am_bad
am_enc:
  LDX MODE
  LDA modelen,X
  STA NBYT
  LDA VALLO
  STA B1
  LDA VALHI
  STA B2
  JMP al_write
am_rel:
  ; offset = target - (address + 2), in -128..127
  CLC
  LDA ADRLO
  ADC #2
  STA B1
  LDA ADRHI
  ADC #0
  STA B2
  SEC
  LDA VALLO
  SBC B1
  STA B1
  LDA VALHI
  SBC B2
  ; in range when the high byte is the sign of the low byte
  TAX
  LDA B1
  ASL A
  TXA
  ADC #0
  BEQ ar_ok
  JMP al_err
ar_ok:
  LDA #2
  STA NBYT
al_write:
  JSR setptr
  LDA OPCOD
  JSR putb
  LDA NBYT
  CMP #1
  BEQ aw_done
  LDA B1
  JSR putb
  LDA NBYT
  CMP #2
  BEQ aw_done
  LDA B2
  JSR putb
aw_done:
  JMP al_echo

; Find the opcode with mnemonic MNIDX and mode A: C=0 with OPCOD and MODE set,
; or C=1.
find:
  STA MODE
  LDX #0
fd_lp:
  LDA opmnem,X
  CMP MNIDX
  BNE fd_n
  JSR getmode
  CMP MODE
  BEQ fd_yes
fd_n:
  INX
  BNE fd_lp
  SEC
  RTS
fd_yes:
  STX OPCOD
  CLC
  RTS

; Hex deposit: bytes split by spaces, commas, or tabs, each 1-2 digits
; with an optional $ or 0x. A first pass checks the line, a second writes.
al_hex:
  LDA IX
  STA IXPRV
  LDA #0
  STA WPASS
ah_pass:
  LDA IXPRV
  STA IX
  LDA #0
  STA NBYT
  JSR setptr
ah_lp:
  LDY IX
ah_sep:
  CPY LINLN
  BEQ ah_done
  LDA buffer,Y
  JSR issep
  BNE ah_tok
  INY
  BNE ah_sep
ah_tok:
  CMP #$24
  BNE ah_0x
  INY
  BNE ah_digs
ah_0x:
  CMP #$30
  BNE ah_digs
  INY
  CPY LINLN
  BEQ ah_un
  LDA buffer,Y
  JSR upper
  CMP #$58
  BNE ah_un
  INY
  BNE ah_digs
ah_un:
  DEY
ah_digs:
  LDA #0
  STA VALLO
  STA NDIG
ah_dl:
  CPY LINLN
  BEQ ah_tend
  LDA buffer,Y
  JSR issep
  BEQ ah_tend
  JSR hexv
  BCS ah_bad
  STA B1
  LDA VALLO
  ASL A
  ASL A
  ASL A
  ASL A
  ORA B1
  STA VALLO
  INC NDIG
  INY
  BNE ah_dl
ah_tend:
  STY IX
  LDA NDIG
  BEQ ah_bad
  CMP #3
  BCS ah_bad
  INC NBYT
  LDA WPASS
  BEQ ah_lp
  LDA VALLO
  JSR putb
  JMP ah_lp
ah_done:
  LDA NBYT
  BEQ ah_bad
  LDA WPASS
  BEQ ah_again
  JMP al_echo
ah_again:
  INC WPASS
  JMP ah_pass
ah_bad:
  JMP al_err

; Echo "$addr: bytes", CR, "$next: ", then wait for the next line there.
al_echo:
  LDA ADRHI
  LDX ADRLO
  JSR paddr
  JSR setptr
  LDA #0
  STA NDIG
ae_lp:
  LDA NDIG
  BEQ ae_first
  JSR msp
ae_first:
  LDY #0
  LDA (PTRLO),Y
  JSR mhex
  JSR incptr
  INC NDIG
  LDA NDIG
  CMP NBYT
  BNE ae_lp
  JSR mcr
  CLC
  LDA ADRLO
  ADC NBYT
  STA NXTLO
  LDA ADRHI
  ADC #0
  STA NXTHI
  LDX NXTLO
  JSR paddr
  LDA #1
  STA CONT
  RTS

al_err:
  LDA #0
  STA CONT
  LDX #s_inv
  JSR pstr
  LDY #0
ae_line:
  CPY LINLN
  BEQ ae_cr
  LDA buffer,Y
  JSR mout
  INY
  BNE ae_line
ae_cr:
  JMP mcr

; ---------------------------------------------------------------- parsing

setptr:
  LDA ADRLO
  STA PTRLO
  LDA ADRHI
  STA PTRHI
  RTS

incptr:
  INC PTRLO
  BNE ip_out
  INC PTRHI
ip_out:
  RTS

putb:
  LDY #0
  STA (PTRLO),Y
  JMP incptr

skipsp:
  LDY IX
ss_lp:
  CPY LINLN
  BEQ ss_out
  LDA buffer,Y
  CMP #$20
  BNE ss_out
  INY
  BNE ss_lp
ss_out:
  STY IX
  RTS

; Z=1 for space, comma, or tab.
issep:
  CMP #$20
  BEQ is_out
  CMP #$2C
  BEQ is_out
  CMP #$09
is_out:
  RTS

; A = mode of opcode X (Y clobbered).
getmode:
  TXA
  LSR A
  TAY
  LDA opmode,Y
  BCC gm_lo
  LSR A
  LSR A
  LSR A
  LSR A
gm_lo:
  AND #$0F
  RTS

upper:
  JMP TOUPPER

; Next operand character, upper case, spaces skipped; A=0 (Z=1) at the end.
; IXPRV keeps where it started so a caller can put it back.
getc:
  LDA IX
  STA IXPRV
  JSR skipsp
  LDY IX
  CPY LINLN
  BNE gc_have
  LDA #0
  RTS
gc_have:
  LDA buffer,Y
  INY
  STY IX
  JSR upper
  CMP #0
  RTS

; 1-4 hex digits with an optional $ into VALLO/VALHI; C=1 when none.
getnum:
  LDA #0
  STA VALLO
  STA VALHI
  STA NDIG
  JSR getc
  CMP #$24
  BNE gn_dig
  JSR getc
gn_dig:
  JSR hexv
  BCS gn_end
  LDX #4
gn_sh:
  ASL VALLO
  ROL VALHI
  DEX
  BNE gn_sh
  ORA VALLO
  STA VALLO
  INC NDIG
  LDA NDIG
  CMP #5
  BCS gn_bad
  JSR getc
  JMP gn_dig
gn_end:
  LDA IXPRV
  STA IX
  LDA NDIG
  BEQ gn_bad
  CLC
  RTS
gn_bad:
  SEC
  RTS

hexv:
  JMP HEXVAL

; ---------------------------------------------------------------- tables

w_cls:
  .text "CLS"

; Bytes per mode: imp acc imm zp zpx zpy abs absx absy indx indy ind rel.

; RDKEY with a cursor (monitor RDKCUR $D00F). Save the color at the cursor
; cell, store PACKCOL with its nibbles swapped, wait in RDKEY, then put the
; color back and return the key in A. Row 24 (after a wrap) scrolls first,
; as CHROUT would on its next write. Colors are text bank $0B80 (ADR 0067),
; reached through the memory manager: fetch the byte, stash the swapped one,
; and stash the saved byte back after the key.
rdkey_cur:
  LDA $25
  CMP #24
  BCC rc_row
  JSR KSCROLL
  LDA #23
  STA $25
rc_row:
  ASL A
  ASL A
  CLC
  ADC $25
  STA CURPTR
  LDA #0
  STA CURPTR+1
  ASL CURPTR
  ROL CURPTR+1
  ASL CURPTR
  ROL CURPTR+1
  ASL CURPTR
  ROL CURPTR+1
  ASL CURPTR
  ROL CURPTR+1
  CLC
  LDA CURPTR
  ADC $24
  STA CURPTR
  LDA CURPTR+1
  ADC #0
  STA CURPTR+1
  CLC
  LDA CURPTR
  ADC #$80
  STA $0882
  LDA CURPTR+1
  ADC #$0B
  STA $0883
  LDA #0
  STA $0886
  STA $0881
  LDA #CURSAV
  STA $0880
  LDA #1
  STA $0884
  STA $0885
  STA $0887
  LDA $26
  ASL A
  ADC #$80
  ROL A
  ASL A
  ADC #$80
  ROL A
  STA CURPTR
  LDA #CURPTR
  STA $0880
  LDA #0
  STA $0887
  JSR RDKEY
  PHA
  LDA #CURSAV
  STA $0880
  LDA #0
  STA $0887
  PLA
  RTS

modelen:
  .byte 1,1,2,2,2,2,3,3,3,2,2,3,2
; Operand value per mode: 0 none, 1 byte, 2 word, 3 branch target.
mval:
  .byte 0,0,1,1,1,1,2,2,2,1,1,2,3
; Offsets into strtab before and after the value.
mpre:
  .byte 0,1,4,8,8,8,8,8,8,11,11,11,8
msuf:
  .byte 0,0,0,0,15,18,0,15,18,21,25,29,0
; Listing pad after the bytes, indexed by length.
padlen:
  .byte 0,8,5,2

s_byte = 31
s_inv = 39
strtab:
  .byte 0
  .text " A"
  .byte 0
  .text " #$"
  .byte 0
  .text " $"
  .byte 0
  .text " ($"
  .byte 0
  .text ",X"
  .byte 0
  .text ",Y"
  .byte 0
  .text ",X)"
  .byte 0
  .text "),Y"
  .byte 0
  .text ")"
  .byte 0
  .text ".BYTE $"
  .byte 0
  .text "invalid command: "
  .byte 0

mnames:
  .text "ADCANDASLBCCBCSBEQBITBMI"
  .text "BNEBPLBRKBVCBVSCLCCLDCLI"
  .text "CLVCMPCPXCPYDECDEXDEYEOR"
  .text "INCINXINYJMPJSRLDALDXLDY"
  .text "LSRNOPORAPHAPHPPLAPLPROL"
  .text "RORRTIRTSSBCSECSEDSEISTA"
  .text "STXSTYTAXTAYTSXTXATXSTYA"
opmnem:
  .byte $0A,$22,$FF,$FF,$FF,$22,$02,$FF,$24,$22,$02,$FF,$FF,$22,$02,$FF
  .byte $09,$22,$FF,$FF,$FF,$22,$02,$FF,$0D,$22,$FF,$FF,$FF,$22,$02,$FF
  .byte $1C,$01,$FF,$FF,$06,$01,$27,$FF,$26,$01,$27,$FF,$06,$01,$27,$FF
  .byte $07,$01,$FF,$FF,$FF,$01,$27,$FF,$2C,$01,$FF,$FF,$FF,$01,$27,$FF
  .byte $29,$17,$FF,$FF,$FF,$17,$20,$FF,$23,$17,$20,$FF,$1B,$17,$20,$FF
  .byte $0B,$17,$FF,$FF,$FF,$17,$20,$FF,$0F,$17,$FF,$FF,$FF,$17,$20,$FF
  .byte $2A,$00,$FF,$FF,$FF,$00,$28,$FF,$25,$00,$28,$FF,$1B,$00,$28,$FF
  .byte $0C,$00,$FF,$FF,$FF,$00,$28,$FF,$2E,$00,$FF,$FF,$FF,$00,$28,$FF
  .byte $FF,$2F,$FF,$FF,$31,$2F,$30,$FF,$16,$FF,$35,$FF,$31,$2F,$30,$FF
  .byte $03,$2F,$FF,$FF,$31,$2F,$30,$FF,$37,$2F,$36,$FF,$FF,$2F,$FF,$FF
  .byte $1F,$1D,$1E,$FF,$1F,$1D,$1E,$FF,$33,$1D,$32,$FF,$1F,$1D,$1E,$FF
  .byte $04,$1D,$FF,$FF,$1F,$1D,$1E,$FF,$10,$1D,$34,$FF,$1F,$1D,$1E,$FF
  .byte $13,$11,$FF,$FF,$13,$11,$14,$FF,$1A,$11,$15,$FF,$13,$11,$14,$FF
  .byte $08,$11,$FF,$FF,$FF,$11,$14,$FF,$0E,$11,$FF,$FF,$FF,$11,$14,$FF
  .byte $12,$2B,$FF,$FF,$12,$2B,$18,$FF,$19,$2B,$21,$FF,$12,$2B,$18,$FF
  .byte $05,$2B,$FF,$FF,$FF,$2B,$18,$FF,$2D,$2B,$FF,$FF,$FF,$2B,$18,$FF
; Mode per opcode, two to a byte: even opcode low nibble, odd high.
opmode:
  .byte $90,$00,$30,$03,$20,$01,$60,$06,$AC,$00,$40,$04,$80,$00,$70,$07
  .byte $96,$00,$33,$03,$20,$01,$66,$06,$AC,$00,$40,$04,$80,$00,$70,$07
  .byte $90,$00,$30,$03,$20,$01,$66,$06,$AC,$00,$40,$04,$80,$00,$70,$07
  .byte $90,$00,$30,$03,$20,$01,$6B,$06,$AC,$00,$40,$04,$80,$00,$70,$07
  .byte $90,$00,$33,$03,$00,$00,$66,$06,$AC,$00,$44,$05,$80,$00,$70,$00
  .byte $92,$02,$33,$03,$20,$00,$66,$06,$AC,$00,$44,$05,$80,$00,$77,$08
  .byte $92,$00,$33,$03,$20,$00,$66,$06,$AC,$00,$40,$04,$80,$00,$70,$07
  .byte $92,$00,$33,$03,$20,$00,$66,$06,$AC,$00,$40,$04,$80,$00,$70,$07

; Bank lines live in free ROM after the shell (ADR 0107): the $D000-$D8FF
; window is full. The jump from clscmd is the only entry.
* = $E800
; ------------------------------------------------------------- bank lines

bankent:
  JSR bankln
  BCC bk_ok
  LDX #s_inv
  JSR pstr
  LDY #0
bk_ln:
  CPY LINLN
  BEQ bk_cr
  LDA buffer,Y
  JSR mout
  INY
  BNE bk_ln
bk_cr:
  JMP mcr
bk_ok:
  RTS

; n/start.end, n/addr, or n/addr: bytes from the digit at LINPS. C=0 when
; served, C=1 for a malformed line (nothing written). Bank 0 is main memory;
; banks 1-3 go through the memory manager, eight bytes a row.
bankln:
  LDY LINPS
  LDA buffer,Y
  SEC
  SBC #$30
  CMP #4
  BCS bk_bad
  STA BANKN
  INY
  INY
  STY IX
  JSR bkhex
  BCS bk_bad
  LDA TVLO
  STA BADR
  STA BREM
  LDA TVHI
  STA BADR+1
  STA BREM+1
  JSR bknext
  BEQ bk_dump
  CMP #$2E
  BEQ bk_rng
  CMP #$3A
  BEQ bk_dep
bk_bad:
  SEC
  RTS
bk_rng:
  INC IX
  JSR bkhex
  BCS bk_bad
  LDA TVLO
  STA BREM
  LDA TVHI
  STA BREM+1
  JSR bknext
  BNE bk_bad
bk_dump:
  SEC
  LDA BREM
  SBC BADR
  STA BREM
  LDA BREM+1
  SBC BADR+1
  STA BREM+1
bd_row:
  LDA BREM+1
  BNE bd_full
  LDA BREM
  CMP #7
  BCC bd_part
bd_full:
  LDA #7
bd_part:
  STA BLAST
  JSR bkfetch
  JSR bkprint
  LDA BREM+1
  BNE bd_more
  LDA BREM
  CMP BLAST
  BEQ bd_end
bd_more:
  CLC
  LDA BREM
  SBC BLAST
  STA BREM
  LDA BREM+1
  SBC #0
  STA BREM+1
  SEC
  LDA BADR
  ADC BLAST
  STA BADR
  BCC bd_row
  INC BADR+1
  JMP bd_row
bd_end:
  CLC
  RTS

; Deposit: a first pass checks every byte, a second writes.
bk_dep:
  INC IX
  LDA IX
  STA IXPRV
  LDA #0
  STA WPASS
dp_pass:
  LDA IXPRV
  STA IX
  LDA #0
  STA NBYT
dp_lp:
  JSR bknext
  BEQ dp_end
  JSR bkhex
  BCS dp_bad
  LDA NDIG
  CMP #3
  BCS dp_bad
  LDA WPASS
  BEQ dp_cnt
  LDA TVLO
  JSR bkput
dp_cnt:
  INC NBYT
  BNE dp_lp
dp_end:
  LDA NBYT
  BEQ dp_bad
  LDA WPASS
  BNE dp_done
  INC WPASS
  BNE dp_pass
dp_done:
  CLC
  RTS
dp_bad:
  JMP bk_bad

; Spaces skipped; A=0 (Z=1) at the end of the line, else the next character.
bknext:
  LDY IX
bn_sp:
  CPY LINLN
  BEQ bn_end
  LDA buffer,Y
  CMP #$20
  BNE bn_out
  INY
  BNE bn_sp
bn_end:
  LDA #0
bn_out:
  STY IX
  RTS

; A hex number of 1-4 digits into TVLO/TVHI after spaces; C=1 if none.
; NDIG counts the digits, so a caller can limit it.
bkhex:
  JSR bknext
  LDA #0
  STA TVLO
  STA TVHI
  STA NDIG
bh_lp:
  CPY LINLN
  BEQ bh_end
  LDA buffer,Y
  JSR hexv
  BCS bh_end
  LDX #4
bh_sh:
  ASL TVLO
  ROL TVHI
  DEX
  BNE bh_sh
  ORA TVLO
  STA TVLO
  INC NDIG
  INY
  BNE bh_lp
bh_end:
  STY IX
  LDA NDIG
  BEQ bh_no
  CMP #5
  RTS
bh_no:
  SEC
  RTS

; The row at BADR, BLAST+1 bytes, into BKROW.
bkfetch:
  LDX BANKN
  BNE bf_mm
  LDY #0
bf_lp:
  LDA (BADR),Y
  STA BKROW,Y
  CPY BLAST
  BEQ bf_out
  INY
  BNE bf_lp
bf_out:
  RTS
bf_mm:
  LDX BLAST
  INX
  LDA #BKROW
  JSR bkregs
  LDA #1
  STA MMCMD
  RTS

; Point the memory manager at BKROW (A) and BADR in bank BANKN for X bytes.
bkregs:
  STA MMMAIN
  LDA #0
  STA MMMAIN+1
  STA MMLEN+1
  STX MMLEN
  LDA BADR
  STA MMOFF
  LDA BADR+1
  STA MMOFF+1
  LDA BANKN
  STA MMBANK
  RTS

; Store A at BADR in bank BANKN and step BADR (16-bit wrap).
bkput:
  LDX BANKN
  BNE bp_mm
  LDY #0
  STA (BADR),Y
  JMP bp_inc
bp_mm:
  STA BKROW
  LDX #1
  LDA #BKROW
  JSR bkregs
  LDA #0
  STA MMCMD
bp_inc:
  INC BADR
  BNE bp_out
  INC BADR+1
bp_out:
  RTS

; "n/AAAA: xx xx" and a return.
bkprint:
  LDA BANKN
  ORA #$30
  JSR mout
  LDA #SLASH
  JSR mout
  LDA BADR+1
  JSR mhex
  LDA BADR
  JSR mhex
  LDA #$3A
  JSR mout
  LDX #0
bpr_lp:
  JSR msp
  LDA BKROW,X
  JSR mhex
  CPX BLAST
  BEQ bpr_cr
  INX
  BNE bpr_lp
bpr_cr:
  JMP mcr

; IRQ handler (ADR 0113). $FFFE is ROM, so it jumps through the timer's
; vector register with the registers as the processor left them (the status
; is on the stack). With no handler (high byte 0) it acknowledges the timer
; and returns.
* = $EFA0
irqent:
  PHA
  LDA $0899
  BEQ irq_none
  PLA
  JMP ($0898)
irq_none:
  STA $0891
  PLA
  RTI

; Power-on beep (ADR 0114, ADR 0121), the Apple //e bell: a period of 1092 cycles for
; 6 jiffies. The host calls it when it boots the monitor or the shell.
* = $EFB0
pwrbeep:
  LDA #<1092
  STA $0902
  LDA #>1092
  STA $0903
  LDA #$41
  STA $0900
  LDA #6
  JSR $FCA8
  STA $0900
  RTS

* = $FFFE
  .byte $A0,$EF
