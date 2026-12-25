/* Reads typed keys from /dev/tty and echoes them to /dev/stdout. */
#include <fcntl.h>
#include <unistd.h>

#include "go65.h"

int main(void)
{
    int out = open("/dev/stdout", O_WRONLY);
    int fd = open("/dev/tty", O_RDONLY);
    char buf[4];
    int n = read(fd, buf, 1);

    if (n == 1) {
        write(out, "got ", 4);
        write(out, buf, 1);
    }
    close(fd);
    close(out);
    return 0;
}
