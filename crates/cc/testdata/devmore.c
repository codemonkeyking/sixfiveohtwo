/* Uses /dev/null, /dev/zero, /dev/tty, /dev/rtc and /dev/random, a few at a
   time because a program has four handles. */
#include <fcntl.h>
#include <string.h>
#include <unistd.h>

#include "go65.h"

int main(void)
{
    int out = open("/dev/stdout", O_WRONLY);
    int fd = open("/dev/tty", O_WRONLY);
    char buf[24];
    int n;

    write(fd, "tty\r", 4);
    close(fd);
    fd = open("/dev/null", O_WRONLY);
    write(fd, "lost", 4);
    close(fd);
    fd = open("/dev/zero", O_RDONLY);
    buf[0] = 1;
    if (read(fd, buf, 4) == 4 && buf[0] == 0 && buf[3] == 0) {
        write(out, "Z", 1);
    }
    close(fd);
    fd = open("/dev/random", O_RDONLY);
    if (read(fd, buf, 8) == 8) {
        write(out, "R", 1);
    }
    close(fd);
    fd = open("/dev/rtc", O_RDONLY);
    n = read(fd, buf, sizeof buf);
    if (n == 20) {
        write(out, buf, 2);
    }
    close(fd);
    close(out);
    return 0;
}
