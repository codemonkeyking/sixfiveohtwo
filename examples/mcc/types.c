/* types.c: unsigned, short, long, signed, casts, typedef and enum (ADR 0089). */
#include <stdio.h>

typedef unsigned int uint;
typedef long word32;

enum color { RED, GREEN = 5, BLUE };

int main(void)
{
    unsigned u = 40000;
    uint v = 3;
    printf("unsigned %u %u %u\n", u, u / 7, u >> 3);
    printf("compare %d %d\n", u > 100, (int)u < 0);

    long big = 100000L;
    word32 sq = big * 3 + 7;
    printf("long %ld %ld %lx\n", big, sq, sq);
    printf("div %ld %ld\n", sq / 1000, sq % 1000);
    printf("neg %ld %d\n", -big, big > 99999L);

    char c = 200;
    signed char sc = (signed char)200;
    printf("char %d %d\n", c, sc);

    short s = -5;
    printf("short %d %d\n", s, (int)(s * 2L));
    printf("cast %d %d\n", (int)70000L, (char)321);

    printf("enum %d %d %d\n", RED, GREEN, BLUE);
    printf("sizeof %d %d %d %d\n", (int)sizeof(long), (int)sizeof(uint), (int)sizeof(char), (int)sizeof big);
    printf("mix %d\n", v + 1U);
    return 0;
}
