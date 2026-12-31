| sieve - the primes below 1024, 0 and 1 not counted, as examples/mcc/bench/sieve.c.
        .section .text.run,"ax"
        .globl  run
run:
        lea     flags,a0
        move.l  #0x01010101,d0  | four flags at a time
        move.w  #1024/4-1,d1
fill:   move.l  d0,(a0)+
        dbra    d1,fill

        movea.l a0,a1           | the end of the flags
        lea     flags+2,a0      | the flag of i
        moveq   #0,d0           | the primes
        moveq   #2,d1           | i
        moveq   #0,d3
        move.w  #1024,d4
next:   tst.b   (a0)+
        beq.s   skip
        addq.w  #1,d0
        move.w  d1,d2           | k = i + i, counted from the end of the flags
        add.w   d2,d2
        sub.w   d4,d2
        bcc.s   skip
clear:  move.b  d3,(a1,d2.w)
        add.w   d1,d2
        bcc.s   clear           | until k is no longer below 0
skip:   addq.w  #1,d1
        cmp.w   d4,d1
        bcs.s   next
        rts

        .bss
flags:  .space  1024
