; loadaddr.s: the two-byte load address in front of a `six` image (ADR 0066).

        .export __LOADADDR__ : absolute = 1

.segment "LOADADDR"
        .addr   *+2
