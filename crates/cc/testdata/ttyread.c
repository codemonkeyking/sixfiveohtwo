/* Reads a typed key from /dev/tty and echoes it to /dev/stdout. */
#include <stdio.h>

int main(void)
{
    FILE* out = fopen("/dev/stdout", "w");
    FILE* tty = fopen("/dev/tty", "r");
    char buf[4];

    if (fread(buf, 1, 1, tty) == 1) {
        fputs("got ", out);
        fwrite(buf, 1, 1, out);
    }
    fclose(tty);
    fclose(out);
    return 0;
}
