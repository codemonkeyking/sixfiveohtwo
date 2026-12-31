| matrix - the product of two matrices of 8 by 8 words, as
| examples/mcc/bench/matrix.c.
        .section .text.run,"ax"
        .globl  run
run:
        lea     left,a0
        lea     right,a1
        moveq   #8,d4
        moveq   #0,d0           | i
row:    moveq   #0,d1           | j
fill:   move.w  d0,d2
        add.w   d1,d2
        move.w  d2,(a0)+
        move.w  d0,d2
        sub.w   d1,d2
        move.w  d2,(a1)+
        addq.w  #1,d1
        cmp.w   d4,d1
        bne.s   fill
        addq.w  #1,d0
        cmp.w   d4,d0
        bne.s   row

        lea     left,a0         | the row of the left one
        lea     product,a2
        moveq   #7,d0
each_row:
        lea     right,a1        | the column of the right one
        moveq   #7,d1
each:   movea.l a0,a3
        movea.l a1,a4
        moveq   #0,d2           | the sum
        moveq   #7,d3
term:   move.w  (a3)+,d4
        muls.w  (a4),d4
        add.w   d4,d2
        lea     16(a4),a4
        dbra    d3,term
        move.w  d2,(a2)+
        addq.l  #2,a1
        dbra    d1,each
        lea     16(a0),a0
        dbra    d0,each_row
        move.w  product+58,d0   | c[3][5] + c[7][0]
        add.w   product+112,d0
        rts

        .bss
left:   .space  128
right:  .space  128
product: .space 128
