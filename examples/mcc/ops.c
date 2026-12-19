/* ops.c: every operator mini-C has (ADR 0087).
 *
 * Run `mcc mcc/ops.c`, then `./mcc/ops.asm`. Each line is checked by
 * features/mini-c.feature. */

#include <stdio.h>

int main(void)
{
    printf("%d %d\n", 2 + 3 * 4, (2 + 3) * 4);
    printf("%d %d %d %d\n", -7 / 2, -7 % 3, 7 / -2, 7 % -3);
    printf("%d %d %d %d %d\n", 1 << 4, -16 >> 2, 15 ^ 60, ~5, 6 & 3 | 8);
    printf("%d %d\n", 5 / 0, 5 % 0);
    printf("%d %d %d %d %d\n", -1 < 1, 3 >= 3, 2 != 2, 2 <= 1, 5 > -5);
    printf("%d %d %d %d\n", !7, !0, 5 && 9, 0 || 4);
    printf("%d %d %d\n", 300 * 100, 1 << 16, 100 >> 20);
    printf("%d %d\n", 7 - -3, -(2 + 3));
    return 0;
}
