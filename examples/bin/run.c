/* run.c: run a source file (ADR 0100).
 *
 * Runs from the OS shell as `run path args`, and the shell starts it for a
 * command that resolves to a .asm or .c file when it builds inside the
 * machine. It queues the stages `cc -u -o name.img path` would (shared code in
 * ../src/cc/stages.c), then the image with the arguments, so the program is
 * built when it is missing or older than its source, and a failed stage stops
 * the queue before the program runs.
 *
 * The shell says `run -l path`, with the command that was typed as the next line
 * of its queue. That goes behind the stages, in place of the image: by then the
 * image is there, so the command runs it, with its pipe and redirects (ADR
 * 0165). */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <six.h>

#include "../src/cc/stages.c"

/* The shell's queue in bank 1 (ADR 0106). */
#define QMETA  0xF500u /* the first slot in use, and how many are */
#define QSLOTS 0xF000u
#define QMASK  15

static char img[PATHLEN + 8];
static char typed[QLEN];

/* take moves the next line of the queue to typed. */
static void take(void)
{
    unsigned char q[2];

    mm_fetch(q, 1, QMETA, 2);
    mm_fetch(typed, 1, QSLOTS + q[0] * QLEN, QLEN);
    q[0] = (unsigned char)((q[0] + 1) & QMASK);
    --q[1];
    mm_stash(q, 1, QMETA, 2);
}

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
    unsigned char again;

    who = "run";
    again = (unsigned char)(argc == 3 && strcmp(argv[1], "-l") == 0);
    if (argc < 2) {
        usage();
    }
    src = argv[1 + again];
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
    if (again) {
        take();
    }
    plan(src, img, 0, 1);
    if (again) {
        if (six_queue(typed) != 0) {
            die("shell queue full", "");
        }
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
