/* hchar.c: k_hchar draws on the BANKSEL bank and RTCSNAP reads the clock. */

#include <go65.h>

int main(void)
{
    k_graph();
    BANKSEL = 2;
    k_bcls();
    HCHINK = 7;
    HCHFLAG = 0;
    k_hchar(8, 8, 'A');
    RTCSNAP = 0;
    *(volatile unsigned char*)0x0300 = RTCHOUR;
    k_text();
    return 0;
}
