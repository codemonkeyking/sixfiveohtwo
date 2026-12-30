/* sieve.c - the primes below 1024, 0 and 1 not counted. */
#include <stdio.h>
#include <stdlib.h>

unsigned char flags[1024];

int run(void)
{
    REGISTER int i;
    REGISTER int k;
    REGISTER int count = 0;

    for (i = 0; i < 1024; ++i) {
        flags[i] = 1;
    }
    for (i = 2; i < 1024; ++i) {
        if (flags[i]) {
            ++count;
            for (k = i + i; k < 1024; k += i) {
                flags[k] = 0;
            }
        }
    }
    return count;
}

int main(int argc, char* argv[])
{
    int times;
    int result = 0;

    for (times = argc > 1 ? atoi(argv[1]) : 1; times > 0; --times) {
        result = run();
    }
    printf("%d\n", result);
    return 0;
}
