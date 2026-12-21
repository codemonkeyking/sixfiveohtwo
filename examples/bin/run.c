/* run.c: run a source file (ADR 0100).
 *
 * Runs from the OS shell as `run path args`, and the shell starts it for a
 * command that resolves to a .asm or .c file when it builds inside the
 * machine. It queues the stages `cc -u -o name.img path` would (shared code in
 * ../src/cc/stages.c), then the image with the arguments, so the program is
 * built when it is missing or older than its source, and a failed stage stops
 * the queue before the program runs. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <go65.h>

#include "../src/cc/stages.c"

static char img[PATHLEN + 8];

static void usage(void)
{
    puts("usage: run file.c|file.asm [args]");
    exit(1);
}

int main(int argc, char* argv[])
{
    char* src;
    unsigned n;
    unsigned char i;
    unsigned char ext;

    who = "run";
    if (argc < 2) {
        usage();
    }
    src = argv[1];
    ext = suffix(src);
    if (ext == 0) {
        usage();
    }
    n = strlen(src);
    if (n > PATHLEN) {
        die("path too long: ", src);
    }
    memcpy(img, src, n - ext);
    img[n - ext] = 0;
    strcat(img, ".img");
    plan(src, img, 0, 1);
    line[0] = 0;
    if (strchr(img, '/') == NULL) {
        strcpy(line, "./");
    }
    strcat(line, img);
    for (i = 2; i < argc; ++i) {
        if (strlen(line) + strlen(argv[i]) + 1 > 79) {
            die("command line too long: ", argv[i]);
        }
        strcat(line, " ");
        strcat(line, argv[i]);
    }
    if (go65_queue(line) != 0) {
        die("shell queue full", "");
    }
    return 0;
}
