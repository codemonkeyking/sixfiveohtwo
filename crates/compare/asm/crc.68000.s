| crc - a CRC of 16 bits over 64 bytes, as examples/mcc/bench/crc.c.
        .section .text.run,"ax"
        .globl  run
run:
        lea     data+64,a0
        moveq   #63,d0
        moveq   #0x5a,d2
fill:   move.b  d0,d1
        eor.b   d2,d1
        move.b  d1,-(a0)
        dbra    d0,fill

        moveq   #-1,d0          | the sum
        move.w  #0x1021,d3
        moveq   #63,d2
byte:   move.b  (a0)+,d1
        lsl.w   #8,d1
        eor.w   d1,d0
        moveq   #7,d1
bit:    add.w   d0,d0
        bcc.s   even
        eor.w   d3,d0
even:   dbra    d1,bit
        dbra    d2,byte
        rts

        .bss
data:   .space  64
