/* goto.c: goto, labels and switch with constant expressions (ADR 0089). */
#include <stdio.h>

enum { LIMIT = 3 };

int main(void)
{
    int n = 0;

again:
    n++;
    if (n < LIMIT) {
        goto again;
    }
    printf("looped %d\n", n);

    for (n = 0; n < 10; n++) {
        if (n == 4) {
            goto out;
        }
    }
out:
    printf("left at %d\n", n);

    switch (n) {
    case 2 + 2:
        printf("four\n");
        break;
    case sizeof(int) * 3:
        printf("six\n");
        break;
    default:
        printf("other\n");
    }
    return 0;
}
