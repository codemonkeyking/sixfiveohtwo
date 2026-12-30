/* matrix.c - the product of two matrices of ints. */
#include <stdio.h>
#include <stdlib.h>

#define SIZE 8

int a[SIZE][SIZE];
int b[SIZE][SIZE];
int c[SIZE][SIZE];

int run(void)
{
    REGISTER unsigned char i;
    REGISTER unsigned char j;
    REGISTER unsigned char k;
    REGISTER int sum;

    for (i = 0; i < SIZE; ++i) {
        for (j = 0; j < SIZE; ++j) {
            a[i][j] = i + j;
            b[i][j] = i - j;
        }
    }
    for (i = 0; i < SIZE; ++i) {
        for (j = 0; j < SIZE; ++j) {
            sum = 0;
            for (k = 0; k < SIZE; ++k) {
                sum += a[i][k] * b[k][j];
            }
            c[i][j] = sum;
        }
    }
    return c[3][5] + c[7][0];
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
