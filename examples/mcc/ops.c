/* ops.c: every operator mini-C has (ADR 0087).
 *
 * Run `mcc mcc/ops.c`, then `./mcc/ops.asm`. Each line is checked by
 * features/mini-c.feature. mcc works out the lines with constants itself; those
 * that start with n go through n(), so the program does the same when it runs. */

#include <stdio.h>

int n(int v)
{
    return v;
}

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
    printf("n %d %d\n", n(2) + n(3) * n(4), (n(2) + n(3)) * n(4));
    printf("n %d %d %d %d\n", -n(7) / n(2), -n(7) % n(3), n(7) / -n(2), n(7) % -n(3));
    printf("n %d %d %d %d %d\n", n(1) << n(4), -n(16) >> n(2), n(15) ^ n(60), ~n(5), n(6) & n(3) | n(8));
    printf("n %d %d\n", n(5) / n(0), n(5) % n(0));
    printf("n %d %d %d %d %d\n", -n(1) < n(1), n(3) >= n(3), n(2) != n(2), n(2) <= n(1), n(5) > -n(5));
    printf("n %d %d %d %d\n", !n(7), !n(0), n(5) && n(9), n(0) || n(4));
    printf("n %d %d %d\n", n(300) * n(100), n(1) << n(16), n(100) >> n(20));
    printf("n %d %d\n", n(7) - -n(3), -(n(2) + n(3)));
    return 0;
}
