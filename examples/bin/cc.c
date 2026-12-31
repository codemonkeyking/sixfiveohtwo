/* cc.c: the compiler driver (ADR 0100).
 *
 * Runs from the OS shell as `cc [-E] [-S] [-u] [-q] [-overlay|-paged] [-65c02] [-o out]
 * file.c|file.asm`.
 * It turns a source file into a load image (ADR 0066) with the tools that
 * already run in the machine: cpp (file.c to file.i), mcc (file.i to
 * file.asm) and asm (file.asm to out, a.out by default). -E stops after cpp
 * and -S after mcc; the result goes to -o, or stays at file.i or file.asm.
 * -overlay is for a program too big for main memory, such as mcc. -paged is
 * the same but leaves aux banks 2 and 3 to the program (ADR 0130).
 * -65c02 is for -S only: asm and the machine have no 65C02 (ADR 0206).
 * -u skips a stage whose output is not older than its input, and every stage
 * after a stage that runs. Each stage shows how far it is (log.c); -q leaves only
 * the errors. There is no object format, so there is no -c.
 *
 * A program cannot run another program and wait for it, so cc queues the
 * stages with six_queue and returns, as make does (ADR 0095); the shell runs
 * them in order and stops at the first one that fails. The intermediate
 * files file.i and file.asm are kept beside the source. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sixsys.h>

#include "../src/cc/stages.c"

static void usage(void)
{
    puts("usage: cc [-E] [-S] [-u] [-q] [-overlay|-paged] [-65c02] [-o out] file.c|file.asm");
    exit(1);
}

int main(int argc, char* argv[])
{
    char* src;
    char* out;
    int i;
    unsigned char update;
    unsigned char split;
    unsigned char cmos;
    char stop;
    static char command[24];

    who = "cc";
    src = NULL;
    out = NULL;
    update = 0;
    split = 0;
    cmos = 0;
    stop = 0;
    for (i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "-E") == 0 && stop == 0) {
            stop = 'E';
        } else if (strcmp(argv[i], "-S") == 0 && stop == 0) {
            stop = 'S';
        } else if (strcmp(argv[i], "-u") == 0) {
            update = 1;
        } else if (strcmp(argv[i], "-q") == 0) {
            quiet = 1;
        } else if (strcmp(argv[i], "-overlay") == 0 && !split) {
            split = 1;
            compiler = "mcc -overlay ";
        } else if (strcmp(argv[i], "-paged") == 0 && !split) {
            split = 1;
            compiler = "mcc -paged ";
        } else if (strcmp(argv[i], "-65c02") == 0) {
            cmos = 1;
        } else if (strcmp(argv[i], "-o") == 0 && out == NULL && i + 1 < argc) {
            ++i;
            out = argv[i];
        } else if (src == NULL && argv[i][0] != '-') {
            src = argv[i];
        } else {
            usage();
        }
    }
    if (src == NULL || suffix(src) == 0 || (suffix(src) == 4 && stop != 0) || (cmos && stop != 'S')) {
        usage();
    }
    if (cmos) {
        strcpy(command, compiler);
        strcat(command, "-65c02 ");
        compiler = command;
    }
    if (out == NULL && stop == 0) {
        out = "a.out";
    }
    plan(src, out, stop, update);
    return 0;
}
