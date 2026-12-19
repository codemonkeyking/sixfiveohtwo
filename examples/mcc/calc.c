/* calc.c: locals, nested calls, and the printf conversions in mini-C
 * (ADR 0086).
 *
 * Run `mcc mcc/calc.c`, then `./mcc/calc.asm`. It prints -8|Z|ok|%|32000. */

#include <stdio.h>

int twice(int v)
{
    return v + v;
}

int main(void)
{
    int a;
    char c;

    a = twice(twice(3)) - 20;
    c = 'Z';
    printf("%d|%c|%s|%%|%d\n", a, c, "ok", 32000);
    putchar(33);
    putchar(10);
    return 0;
}
