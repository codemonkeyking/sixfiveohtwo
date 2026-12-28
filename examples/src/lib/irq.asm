; irq.asm - interrupt handlers in C (ADR 0177).
;
; The timer's handler keeps the registers and the zero page of the runtime,
; $C0-$D7, and has a soft stack of its own: the program's may hold a struct below
; MCSP, or have MCSP half changed. It is the first page of the soft stack, which
; the program's own reaches only with more than 1,792 bytes.

IRQCTL  = $0890
IRQSTAT = $0891
IRQPER  = $0892
IRQVEC  = $0898
IRQTOP  = $C9           ; the page above the handler's stack
IRQZP   = $C0           ; what is kept, and its last byte
IRQLAST = $17

; void irq_every(unsigned cycles, void (*f)(void)): f is at MCSP, cycles at MCSP+2.
F_irq_every:
  SEI
  LDY #$00
  STY IRQCTL
  LDA (MCSP),Y
  STA IRQGO+1
  INY
  LDA (MCSP),Y
  STA IRQGO+2
  INY
  LDA (MCSP),Y
  STA IRQPER
  INY
  LDA (MCSP),Y
  STA IRQPER+1
  LDA #<IRQRUN
  STA IRQVEC
  LDA #>IRQRUN
  STA IRQVEC+1
  STA IRQSTAT
  LDA #$03
  STA IRQCTL
  CLI
  RTS

; void irq_stop(void)
F_irq_stop:
  LDA #$00
  STA IRQCTL
  STA IRQSTAT
  RTS

IRQRUN:
  PHA
  TXA
  PHA
  TYA
  PHA
  STA IRQSTAT
  LDX #IRQLAST
IRQKEEP:
  LDA IRQZP,X
  STA IRQSAVE,X
  DEX
  BPL IRQKEEP
  LDA #$00
  STA MCSP
  LDA #IRQTOP
  STA MCSP+1
  LDA #$00              ; no arguments
  JSR IRQGO
  LDX #IRQLAST
IRQBACK:
  LDA IRQSAVE,X
  STA IRQZP,X
  DEX
  BPL IRQBACK
  PLA
  TAY
  PLA
  TAX
  PLA
  RTI
IRQGO:
  JMP $0000
IRQSAVE:
  .byte $00, $00, $00, $00, $00, $00, $00, $00, $00, $00, $00, $00
  .byte $00, $00, $00, $00, $00, $00, $00, $00, $00, $00, $00, $00
