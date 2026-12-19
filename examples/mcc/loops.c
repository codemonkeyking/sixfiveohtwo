/* loops.c: compound assignment, ++ and --, the comma operator, the three loops,
 * break and continue, and declarations in any block (ADR 0088). */
#include <stdio.h>

int main(void)
{
    int x = 10;
    x += 5; x -= 3; x *= 4; x /= 3; x %= 7; x <<= 3; x >>= 1; x |= 1; x &= 13; x ^= 6;
    printf("compound %d\n", x);

    int i = 5;
    printf("incr %d %d %d %d %d\n", i++, ++i, i--, --i, i);

    int a, b;
    a = b = 3;
    printf("chain %d\n", a + b);
    printf("comma %d\n", (a = 1, b = 2, a + b));

    int s = 0;
    int n = 0;
    while (n < 5) {
        s += n;
        n++;
    }
    printf("while %d\n", s);

    n = 9;
    do {
        n++;
    } while (n < 3);
    printf("do %d\n", n);

    s = 0;
    for (int k = 1; k <= 4; k++) {
        s += k * k;
    }
    printf("for %d\n", s);

    printf("skip");
    for (int j = 0; j < 10; j++) {
        if (j % 2) {
            continue;
        }
        if (j > 5) {
            break;
        }
        printf(" %d", j);
    }
    putchar('\n');

    {
        int x = 99;
        printf("inner %d\n", x);
    }
    printf("outer %d\n", x);
    return 0;
}
