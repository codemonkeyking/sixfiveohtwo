/* wait.c: k_wait spends cycles and keeps C locals. */

#include <go65.h>

int main(void)
{
    unsigned char keep = 9;
    k_wait(2);
    *(volatile unsigned char*)0x0300 = keep;
    return 0;
}
