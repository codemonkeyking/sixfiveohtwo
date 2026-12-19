/* hello.c: hello world for the mini-C compiler (ADR 0086).
 *
 * Run `mcc mcc/hello.c` in the OS shell, then `./mcc/hello.asm`. */

#include <stdio.h>

int add(int a, int b)
{
    return a + b;
}

int main(void)
{
    int n;
    n = add(40, 2);
    puts("Hello, World!");
    printf("%s %d %c%%\n", "answer:", n - 50, 'x');
    return 0;
}
