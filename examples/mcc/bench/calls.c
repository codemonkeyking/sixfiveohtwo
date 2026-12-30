/* calls.c - recursion and arguments: Fibonacci numbers and Ackermann's function. */
#include <stdio.h>
#include <stdlib.h>

int fib(REGISTER int n)
{
    if (n < 2) {
        return n;
    }
    return fib(n - 1) + fib(n - 2);
}

int ack(REGISTER int m, REGISTER int n)
{
    if (m == 0) {
        return n + 1;
    }
    if (n == 0) {
        return ack(m - 1, 1);
    }
    return ack(m - 1, ack(m, n - 1));
}

int run(void)
{
    return fib(11) + ack(2, 3);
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
