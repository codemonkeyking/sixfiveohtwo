/* branch.c: if, else, ?: and the skipped side of && and || in mini-C
 * (ADR 0087).
 *
 * Run `mcc mcc/branch.c`, then `./mcc/branch.asm`. Each line is checked by
 * features/mini-c.feature. */

#include <stdio.h>

int hit(void)
{
    putchar(35);
    return 1;
}

int max(int a, int b)
{
    if (a > b) return a;
    else return b;
}

int sign(int v)
{
    if (v < 0) return -1;
    else if (v == 0) return 0;
    else return 1;
}

int main(void)
{
    printf("%d %d\n", max(3, 9), max(7, -2));
    printf("%d %d %d\n", sign(-5), sign(0), sign(8));
    printf("%d %d\n", 1 ? 10 : 20, 0 ? 10 : 20);
    printf("%d\n", 0 ? 1 : 0 ? 2 : 3);
    0 && hit();
    1 || hit();
    1 ? 0 : hit();
    puts("done");
    if (1) if (0) puts("x"); else puts("y");
    return 0;
}
