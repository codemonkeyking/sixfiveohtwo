/* carols.c: twenty Christmas songs for organ (ADR 0115,
 * ADR 0121).
 *
 * Run it from the OS shell as `carols`. It plays every song once on the
 * three sound voices, in an order that changes from run to run, and prints each
 * title. Any key stops it. */

#include <stdio.h>
#include <go65.h>
#include "carols.h"

#define READY 3         /* ticks to get a song ready */

/* Sleep to the next tick. */
static void sleep_tick(void)
{
    TMRHALT = 0;
    TMRSTAT = 0;
}

/* Show the page. Returns 1 when a key is waiting. */
static unsigned char key(void)
{
    k_frame();
    return KEYLAT & 0x80;
}

static void play(void)
{
    unsigned char n, i, from;

    for (n = 0; n < SONGS; ++n) {
        from = TMRCNT;
        if (!carol_start(order[n])) {
            puts("carols: cannot read the songs");
            return;
        }
        puts(carol_title);
        do {            /* reading and printing can outlast a tick */
            sleep_tick();
        } while ((unsigned char)(TMRCNT - from) < READY);
        for (;;) {
            sleep_tick();
            if (carol_tick()) {
                break;
            }
            if (key()) {
                return;
            }
        }
        for (i = 0; i < (n + 1 < SONGS ? FADED : RUNGOUT); ++i) {
            sleep_tick();
            if (key()) {
                return;
            }
        }
    }
}

int main(void)
{
    carol_open();
    play();
    carol_close();
    KEYLAT = 0;
    return 0;
}
