/* data.c: arrays, globals, initializers, static and strings (ADR 0089). */
#include <stdio.h>

int total = 7;
int zero;
char name[] = "mcc";
int primes[5] = {2, 3, 5, 7, 11};
int grid[2][3] = {{1, 2, 3}, {4, 5, 6}};
char *words[] = {"alpha", "beta", "gamma"};
int *where = &total;

static int hits;

int count(void)
{
    static int calls = 100;
    calls++;
    hits++;
    return calls;
}

int sum(int *a, int n)
{
    int i, t = 0;
    for (i = 0; i < n; i++) {
        t += a[i];
    }
    return t;
}

int main(void)
{
    int local[4] = {10, 20, 30};
    char tag[8] = "ok";
    int i;

    printf("globals %d %d %s\n", total, zero, name);
    printf("primes %d %d\n", sum(primes, 5), primes[4]);
    printf("grid %d %d\n", grid[1][2], grid[0][1]);
    printf("words %s %s %d\n", words[0], words[2], *where);
    printf("local %d %d %d %s\n", local[1], local[2], local[3], tag);
    count();
    count();
    printf("static %d %d\n", count(), hits);
    zero = 5;
    for (i = 0; i < 3; i++) {
        zero += primes[i];
    }
    printf("after %d sizeof %d %d\n", zero, (int)sizeof primes, (int)sizeof grid);
    return 0;
}
