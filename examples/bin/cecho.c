/* cecho.c: print argc and the arguments, the C twin of echo.asm (ADR 0071).
 *
 * Runs from the OS shell as `cecho one two`, which prints `3 one two`. */

#include <stdio.h>

int main(int argc, char* argv[])
{
    int i;
    printf("%d", argc);
    for (i = 1; i < argc; ++i) {
        printf(" %s", argv[i]);
    }
    putchar('\n');
    return 0;
}
