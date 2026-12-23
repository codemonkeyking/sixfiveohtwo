/* macros.c: object-like #define and #undef, octal literals and escapes, and
 * C89 literal typing (ADR 0090). */
#include <stdio.h>

#define BASE 256
#define TOP (BASE + 1) /* a comment after the text */
#define NAME "a /* not */ b"
#define N 1
#undef N
#define LOOP LOOP

int main(void)
{
    int N = 7;
    int LOOP = 3;

    printf("octal %d %d %c %c\n", 0777, '\r', '\101', '\x41');
    printf("macros %d %d %s\n", TOP, sizeof(char[BASE]), NAME);
    printf("undef %d self %d\n", N, LOOP);
    printf("literals %d %d %d %ld\n", (int)sizeof(40000), (int)sizeof(0x9C40), (int)sizeof(32767), (long)40000);
    return 0;
}
