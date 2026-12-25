/* shapes.c: go65.h shape bindings (ADR 0118). */

#include <go65.h>

#define DONE (*(volatile unsigned char*)0x0301)

static const int open_tri[] = {200, 110, 220, 130, 180, 130};
static const int full_tri[] = {260, 110, 280, 130, 240, 130};
static int many[34];

int main(void)
{
    unsigned char keep = 7;

    k_bcls();
    k_circle(100, 100, 20, 5);
    k_disc(40, 40, 10, 6);
    k_oval(200, 40, 30, 10, 7);
    k_rect(-5, 150, 10, 160, 8);
    k_frect(30, 160, 20, 150, 9);
    k_poly(open_tri, 3, 10);
    if (k_fpoly(full_tri, 3, 11) != 0) {
        return 1;
    }
    many[2] = 50;
    if (k_fpoly(many, 17, 12) != 0xFF) {
        return 2;
    }
    if (keep != 7) {
        return 3;
    }
    DONE = 1;
    return 0;
}
