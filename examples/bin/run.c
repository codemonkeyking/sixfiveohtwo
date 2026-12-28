/* run.c: run a source file (ADR 0100).
 *
 * Runs from the OS shell as `run path args`, and the shell starts it for a
 * command that resolves to a .asm or .c file when it builds inside the
 * machine. It queues the stages `cc -u -o name.img path` would (shared code in
 * ../src/cc/stages.c), then the image with the arguments, so the program is
 * built when it is missing or older than its source, and a failed stage stops
 * the queue before the program runs.
 *
 * The shell says `run -l path` to have the stages only: the command that was
 * typed waits for them, and then runs with its pipe and redirects (ADR 0189). */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <six.h>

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
    int i;
    unsigned char ext;
    unsigned char only;

    who = "run";
    only = (unsigned char)(argc == 3 && strcmp(argv[1], "-l") == 0);
    if (argc < 2) {
        usage();
    }
    src = argv[1 + only];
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
    if (only) {
        return 0;
    }
    used = 0;
    if (strchr(img, '/') == NULL) {
        add("./");
    }
    addword(img);
    for (i = 2; i < argc; ++i) {
        add(" ");
        addword(argv[i]);
        if (used == QLEN) {
            die("command line too long: ", argv[i]);
        }
    }
    if (six_queue(line) != 0) {
        die("shell queue full", "");
    }
    return 0;
}
