/* speed.c - loops whose cycles are known (ADR 0203). `speed name times` runs
 * one of them so many times and prints its result. */

#include <stdio.h>
#include <stdlib.h>

unsigned char flags[1024];

/* The primes below 1024, 0 and 1 not counted. */
int sieve(void)
{
    register int i;
    register int k;
    register int count = 0;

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

void fill(void)
{
    int i;

    for (i = 0; i < 256; ++i) {
        flags[i] = i;
    }
}

/* The low byte of 0 + 1 + ... + 199. */
int quick(void)
{
    register unsigned char i;
    register unsigned char sum = 0;

    for (i = 0; i < 200; ++i) {
        sum += flags[i];
    }
    return sum;
}

int plain(void)
{
    unsigned char i;
    unsigned char sum = 0;

    for (i = 0; i < 200; ++i) {
        sum += flags[i];
    }
    return sum;
}

int main(int argc, char* argv[])
{
    int times;
    int result = 0;

    if (argc < 3) {
        return 1;
    }
    fill();
    for (times = atoi(argv[2]); times > 0; --times) {
        switch (argv[1][0]) {
        case 's':
            result = sieve();
            break;
        case 'q':
            result = quick();
            break;
        default:
            result = plain();
        }
    }
    printf("%d\n", result);
    return 0;
}
