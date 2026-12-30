/* sort.c - quicksort of ints, by index. */
#include <stdio.h>
#include <stdlib.h>

int list[100];

void sort(int low, int high)
{
    REGISTER int i = low;
    REGISTER int j = high;
    REGISTER int middle = list[(low + high) / 2];
    int kept;

    while (i <= j) {
        while (list[i] < middle) {
            ++i;
        }
        while (middle < list[j]) {
            --j;
        }
        if (i <= j) {
            kept = list[i];
            list[i] = list[j];
            list[j] = kept;
            ++i;
            --j;
        }
    }
    if (low < j) {
        sort(low, j);
    }
    if (i < high) {
        sort(i, high);
    }
}

int run(void)
{
    REGISTER int i;
    REGISTER unsigned seed = 74;

    for (i = 0; i < 100; ++i) {
        seed = seed * 5 + 3001;
        list[i] = seed & 1023;
    }
    sort(0, 99);
    for (i = 1; i < 100; ++i) {
        if (list[i - 1] > list[i]) {
            return -1;
        }
    }
    return list[0] + list[50] + list[99];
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
