/* hello.c: print HELLO from C (ADR 0071).
 *
 * Run it from the OS shell: `make run`, then `./hello.c`. The host
 * compiles it with cc65 for the `six` target and loads it at $0A00. */

#include <stdio.h>

int main(void)
{
    puts("HELLO");
    return 0;
}
