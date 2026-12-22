#include <go65.h>

int main(void) {
  SNDPER = 2325;
  SNDCTL = SNDON;
  SNDPER2 = 1845;
  SNDCTL2 = SNDON;
  return 0;
}
