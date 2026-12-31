| matrix - the product of two matrices of 8 by 8 words, as
| examples/mcc/bench/matrix.c. The 68030 can scale an index by
| 8, so one index reaches a row of one matrix and a column of the other.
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
each:   moveq   #0,d2           | the sum
        moveq   #0,d5           | twice the number of the term
        moveq   #7,d3
term:   move.w  (a0,d5.w),d4
        muls.w  (a1,d5.w*8),d4
        add.w   d4,d2
        addq.w  #2,d5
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
