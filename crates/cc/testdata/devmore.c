/* Uses /dev/null, /dev/zero, /dev/tty, /dev/rtc and /dev/random, a few at a
   time because a program has four handles. */
#include <stdio.h>

int main(void)
{
    FILE* out = fopen("/dev/stdout", "w");
    FILE* f = fopen("/dev/tty", "w");
    char buf[24];

    fputs("tty\r", f);
    fclose(f);
    f = fopen("/dev/null", "w");
    fputs("lost", f);
    fclose(f);
    f = fopen("/dev/zero", "r");
    buf[0] = 1;
    if (fread(buf, 1, 4, f) == 4 && buf[0] == 0 && buf[3] == 0) {
        fputs("Z", out);
    }
    fclose(f);
    f = fopen("/dev/random", "r");
    if (fread(buf, 1, 8, f) == 8) {
        fputs("R", out);
    }
    fclose(f);
    f = fopen("/dev/rtc", "r");
    if (fread(buf, 1, 20, f) == 20) {
        fwrite(buf, 1, 2, out);
    }
    fclose(f);
    fclose(out);
    return 0;
}
