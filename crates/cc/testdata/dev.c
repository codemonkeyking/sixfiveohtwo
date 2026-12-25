/* Writes to the standard streams through /dev and copies stdin to stdout. */
#include <fcntl.h>
#include <string.h>
#include <unistd.h>

#include "go65.h"

int main(void)
{
    int out = open("/dev/stdout", O_WRONLY);
    int err = open("/dev/stderr", O_WRONLY);
    int in = open("/dev/stdin", O_RDONLY);
    char buf[16];
    int n;

    write(out, "out\r", 4);
    write(err, "err\r", 4);
    n = read(in, buf, sizeof buf);
    if (n > 0) {
        write(out, buf, n);
    }
    close(in);
    close(err);
    close(out);
    return 0;
}
