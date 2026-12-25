/* sprites.c: go65.h sprite bindings (ADR 0119, ADR 0120). */

#include <string.h>
#include <go65.h>

#define DONE (*(volatile unsigned char*)0x0301)

static unsigned char pic[128];

int main(void)
{
    unsigned char keep = 7;

    k_bcls();
    memset(pic, 0x99, sizeof pic);
    if (k_sprput(1, pic) != 0 || k_sprdraw(1, 100, 50, 0x20) != 0) {
        return 1;
    }
    if (k_sprdraw(1, 100, -4, 0) != 0 || k_sprdraw(1, -4, 100, 0) != 0) {
        return 2;
    }
    /* Off the page: refused only for a bad number. */
    if (k_sprdraw(1, 200, 300, 0) != 0 || k_sprdraw(1, 200, -16, 0) != 0
        || k_sprdraw(1, 200, -200, 0) != 0 || k_sprdraw(1, 200, 250, 0) != 0
        || k_sprdraw(1, 400, 100, 0) != 0 || k_sprdraw(32, 200, 300, 0) != 0xFF) {
        return 3;
    }
    if (k_sprput(32, pic) != 0xFF || k_sprplot(1, 16, 0, 5) != 0xFF
        || k_sprplot(1, 0, 16, 5) != 0xFF || k_sprplot(32, 0, 0, 5) != 0xFF) {
        return 4;
    }
    if (k_sprplot(1, 5, 3, 0) != 0 || k_sprplot(1, 0, 0, 6) != 0
        || k_sprdraw(1, 160, 150, 0x10 | SPRFLIPH | SPRFLIPV) != 0) {
        return 5;
    }
    /* The packed copy: the first two pixels of the sprite. */
    MMBANK = 1;
    MMOFF = TXSPRITE + 128;
    MMDBANK = 2;
    MMDST = 199u * 320;
    MMROWS = 1;
    MMLEN = 2;
    MMPAL = 0x30;
    MMCMD = MMRECTP;
    if (MMCMD != 0) {
        return 6;
    }
    /* Turned pictures (ADR 0120). */
    if (k_sprput(2, pic) != 0 || k_sprturn(2, 2, 32) != 0 || k_trndraw(2, 240, 50, 0x20) != 0) {
        return 8;
    }
    if (k_sprturn(2, 63, 0) != 0 || k_trndraw(63, 245, -15, 0x40) != 0) {
        return 9;
    }
    if (k_trndraw(2, 200, 300, 0) != 0 || k_trndraw(2, 200, -20, 0) != 0
        || k_trndraw(2, 200, 204, 0) != 0 || k_trndraw(2, 200, 240, 0) != 0
        || k_trndraw(2, 200, -200, 0) != 0 || k_trndraw(2, 400, 100, 0) != 0) {
        return 10;
    }
    if (k_sprturn(32, 0, 0) != 0xFF || k_sprturn(0, 64, 0) != 0xFF
        || k_trndraw(64, 0, 0, 0) != 0xFF || TXTURNED != 0x3000u) {
        return 11;
    }
    if (keep != 7) {
        return 7;
    }
    DONE = 1;
    return 0;
}
