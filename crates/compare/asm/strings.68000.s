| strings - copying, comparing and searching text, as
| examples/mcc/bench/strings.c.
        .section .text.run,"ax"
        .globl  run
run:
        lea     from,a0
        lea     text,a1
copy:   move.b  (a0)+,(a1)+
        bne.s   copy
        move.b  #'z',text+56
        moveq   #0,d0           | the result
        moveq   #'o',d1
        moveq   #100,d2
        bsr.s   score
        moveq   #'t',d1
        moveq   #10,d2
        bsr.s   score
| one more if the text is above the other
        lea     text,a0
        lea     from,a1
compare:
        move.b  (a0)+,d3
        beq.s   ended
        cmp.b   (a1)+,d3
        beq.s   compare
        bra.s   differ
ended:  cmp.b   (a1)+,d3
differ: bls.s   same
        addq.w  #1,d0
same:   rts

| score adds D2 to the result for each D1 in the text, or its capital.
score:  lea     text,a0
each:   move.b  (a0)+,d3
        beq.s   scored
        cmp.b   d1,d3
        beq.s   add
        cmpi.b  #'A',d3
        bcs.s   each
        cmpi.b  #'Z',d3
        bhi.s   each
        addi.b  #32,d3
        cmp.b   d1,d3
        bne.s   each
add:    add.w   d2,d0
        bra.s   each
scored: rts

from:   .asciz  "The quick brown fox jumps over the lazy dog and runs away"

        .bss
text:   .space  80
