/* blocks.c: go65.h block copy, rectangle and print bindings (ADR 0116). */

#include <stdio.h>
#include <string.h>
#ifdef __CC65__
#include <unistd.h>
#endif
#include <go65.h>

#define MARK (*(volatile unsigned char*)0x0300)
#define DONE (*(volatile unsigned char*)0x0301)

static const char text[] = "the quick brown fox jumps over the lazy dog and then it runs far away home";
static unsigned char pic[16 * 16];
static unsigned char from[600], to[600];
static unsigned char i;

int main(void)
{
    unsigned char keep = 7;

    MARK = 1;
#ifdef __CC65__
    write(1, text, 74);
#else
    k_printn(text, 74);
#endif
    MARK = 2;
    k_print("\nab\n");
    k_printn("cdef", 2);
    printf("%d\n%s\n", 12, "end");

    for (i = 0; i < 16; ++i) {
        pic[i * 17] = 5;
    }
    mm_fill(2, 0, 64000u, 3);
    if (mm_rectkey(0, (unsigned)pic, 16, 2, 10 * 320 + 20, 320, 16, 16, 0) != 0) {
        return 1;
    }
    if (mm_rect(2, 10 * 320 + 20, 320, 3, 0, 320, 16, 16) != 0) {
        return 2;
    }
    if (mm_rect(2, 0, 320, 0, 0, 320, 16, 16) != 0xFF) {
        return 3;
    }
    k_mfill(from, 9, sizeof from);
    from[599] = 1;
    k_mcopy(to, from, sizeof to);
    if (memcmp(from, to, sizeof to) != 0 || to[0] != 9 || keep != 7) {
        return 4;
    }
    DONE = 1;
    return 0;
}
