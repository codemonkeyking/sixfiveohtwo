/* switch.c: case, default, fall-through, break, and continue inside a
 * switch (ADR 0088). */
#include <stdio.h>

int pick(int n)
{
    switch (n) {
    case 1:
        return 10;
    case 2:
        return 20;
    default:
        return 0;
    }
}

int spill(int n)
{
    int s = 0;
    switch (n) {
    case 1:
        s += 1;
    case 2:
        s += 2;
        break;
    case 3:
        s += 4;
    }
    return s;
}

int sign(int c)
{
    switch (c) {
    case -1:
        return 1;
    case 'a':
        return 2;
    }
    return 0;
}

int main(void)
{
    printf("pick %d %d %d\n", pick(1), pick(2), pick(9));
    printf("spill %d %d %d %d\n", spill(1), spill(2), spill(3), spill(7));
    printf("sign %d %d %d\n", sign(-1), sign('a'), sign(5));

    int total = 0;
    for (int i = 0; i < 5; i++) {
        switch (i) {
        case 2:
            continue;
        case 4:
            break;
        default:
            total += i;
        }
        total += 100;
    }
    printf("total %d\n", total);
    return 0;
}
