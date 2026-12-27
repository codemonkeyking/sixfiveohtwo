/* Writes to the standard streams through /dev and copies stdin to stdout. */
#include <stdio.h>

int main(void)
{
    FILE* out = fopen("/dev/stdout", "w");
    FILE* err = fopen("/dev/stderr", "w");
    FILE* in = fopen("/dev/stdin", "r");
    char buf[16];
    int n;

    fputs("out\r", out);
    fputs("err\r", err);
    n = fread(buf, 1, sizeof buf, in);
    if (n > 0) {
        fwrite(buf, 1, n, out);
    }
    fclose(in);
    fclose(err);
    fclose(out);
    return 0;
}
