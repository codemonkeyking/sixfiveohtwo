#include <go65.h>

int main(void) {
  SNDPER = 2325;
  SNDCTL = SNDON;
  SNDDUTY2 = 0x40;
  SNDPER2 = 1845;
  SNDAD2 = 0x29;
  SNDSR2 = 0xA8;
  SNDCTL2 = SNDSAW | SNDGATE;
  SNDPER3 = 3910;
  SNDCTL3 = SNDTRI | SNDRING | SNDGATE;
  SNDCUT = 1000;
  SNDRES = 8;
  SNDFLT = SNDLOW | 1;
  SNDVOL = 12;
  SNDROOM = 0xC6;
  SMPVOL = 4;
  SMPPER = 0x5CC8;
  SMPPTR = (void *)0x3456;
  SMPLEN = 0x0102;
  SMPSIZE = 0x01020304UL;
  SMPCTL = SMPRUN | SMP16;
  SMPHND = k_wavplay("none.wav");  /* no root: OS_ENOSYS */
  k_wavstop();
  return 0;
}
