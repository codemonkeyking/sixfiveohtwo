#include <go65.h>

int main(void) {
  SNDPER = 2325;
  SNDCTL = SNDON;
  return 0;
}
