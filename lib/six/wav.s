; wav.s: .wav and MP3 files for C (ADR 0122, 0126).
;
; unsigned char __fastcall__ k_wavplay (const char* path);   WAVPLAY $EA73
; void k_wavstop (void);                                     WAVSTOP $EA76

        .export _k_wavplay, _k_wavstop

KWAVPLAY  = $EA73
_k_wavstop = $EA76
TXTPTR    = $0E

.code

; Returns 0, or the error code.
_k_wavplay:
        sta     TXTPTR
        stx     TXTPTR+1
        jsr     KWAVPLAY
        ldx     #0
        bcs     done
        txa
done:   rts
