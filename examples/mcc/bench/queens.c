/* queens.c - the ways to put six queens on a board: bytes and tables. */
#include <stdio.h>
#include <stdlib.h>

#define SIZE 6

unsigned char column[SIZE];
unsigned char up[SIZE * 2];
unsigned char down[SIZE * 2];
int found;

void place(REGISTER unsigned char row)
{
    REGISTER unsigned char i;

    if (row == SIZE) {
        ++found;
        return;
    }
    for (i = 0; i < SIZE; ++i) {
        if (!column[i] && !up[row + i] && !down[row + SIZE - i]) {
            column[i] = 1;
            up[row + i] = 1;
            down[row + SIZE - i] = 1;
            place(row + 1);
            column[i] = 0;
            up[row + i] = 0;
            down[row + SIZE - i] = 0;
        }
    }
}

int run(void)
{
    found = 0;
    place(0);
    return found;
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
