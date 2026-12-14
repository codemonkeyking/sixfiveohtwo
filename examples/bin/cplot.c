/* cplot.c: a hires pattern from C through go65.h (ADR 0071).
 *
 * Run it from the OS shell as `cplot`. It switches to the 320x200 bitmap,
 * clears hires page 1, and draws one band of a moving XOR pattern per
 * frame, showing each with BRK, until a key stops it. Then it returns to
 * text mode and the shell. */

#include <go65.h>

#define WIDTH  320
#define HEIGHT 200
#define BAND   8

static unsigned char row[WIDTH];

int main(void)
{
    unsigned x;
    unsigned char y;
    unsigned char t = 0;

    k_graph();
    k_bcls();
    while (!(KEYLAT & 0x80)) {
        for (y = 0; y < HEIGHT; ++y) {
            if ((y & (BAND - 1)) == 0) {
                /* show the page every few rows so keys are seen */
                k_frame();
                if (KEYLAT & 0x80) {
                    break;
                }
            }
            for (x = 0; x < WIDTH; ++x) {
                row[x] = (unsigned char)((x ^ y) + t);
            }
            k_hline(0, y, row, WIDTH);
        }
        ++t;
    }
    KEYLAT = 0;
    k_text();
    return 0;
}
