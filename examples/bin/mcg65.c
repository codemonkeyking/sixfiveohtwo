/* mcg65.c: the mini-C compiler, second half (ADR 0206): writes assembly for the 6502,
 * or with -65c02 for that.
 *
 * mcc starts it as `mcg65 -d hello.ir`, in its own place, and it leaves hello.asm. It
 * writes hello.asm.tmp and renames it over hello.asm only when all went well, so a
 * failed compile leaves the old output as it was. With -d it removes hello.ir at the
 * end. The pieces are in ../src/mcc/. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sixsys.h>

#define MAXPATH 72
#define MAXNAME 32
#define LIBDIR  "/lib/mcc/"

static FILE* outf;
static unsigned char marks; /* comments tell of the source (mcc -g, ADR 0190 and 0191) */
static char* irpath;
static unsigned char removes; /* -d */
static char srcname[MAXPATH] = "mcg65";
static unsigned errline = 1;
static char outpath[MAXPATH];
static char tmppath[MAXPATH + 4];

static void fail2(const char* msg, const char* arg);
static void fail(const char* msg);

#include "../src/mcc/ir.c"
#include "../src/mcc/bank.c"
#include "../src/mcc/frame.c"
#include "../src/mcc/gen.c"
#include "../src/mcc/back.c"

static void ended(void)
{
    fclose(irf);
    if (removes) {
        remove(irpath);
    }
}

static void fail2(const char* msg, const char* arg)
{
    ended();
    if (outf != NULL) {
        fclose(outf);
        remove(tmppath);
    }
    printf("%s:%u: %s%s\n", srcname, errline, msg, arg);
    exit(1);
}

static void fail(const char* msg)
{
    fail2(msg, "");
}

int main(int argc, char* argv[])
{
    int i;
    unsigned char n;

    for (i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "-overlay") == 0) {
            overlay = 1;
        } else if (strcmp(argv[i], "-paged") == 0) {
            overlay = 1;
            nseg = FILESEG;
        } else if (strcmp(argv[i], "-65c02") == 0) {
            cmos = 1;
        } else if (strcmp(argv[i], "-g") == 0) {
            marks = 1;
        } else if (strcmp(argv[i], "-d") == 0) {
            removes = 1;
        } else if (strcmp(argv[i], "-segsize") == 0 && i + 1 < argc) {
            ++i;
            segcap = (unsigned)atoi(argv[i]);
        } else if (irpath == 0 && argv[i][0] != '-') {
            irpath = argv[i];
        } else {
            irpath = 0;
            break;
        }
    }
    n = irpath == 0 ? 0 : (unsigned char)strlen(irpath);
    if (n < 4 || n > MAXPATH - 4 || strcmp(irpath + n - 3, ".ir") != 0) {
        puts("usage: mcg65 [-g] [-overlay|-paged] [-segsize bytes] [-65c02] [-d] file.ir");
        return 1;
    }
    strcpy(outpath, irpath);
    strcpy(outpath + n - 2, "asm");
    strcpy(tmppath, outpath);
    strcat(tmppath, ".tmp");
    irf = fopen(irpath, "r");
    if (irf == NULL) {
        printf("mcg65: cannot open %s\n", irpath);
        return 1;
    }
    header();
    outf = fopen(tmppath, "w");
    if (outf == NULL) {
        ended();
        printf("mcg65: cannot write %s\n", tmppath);
        return 1;
    }
    fprintf(outf, "; %s, written by mcc (ADR 0086).\n.include \"%sstart.asm\"\n\n", outpath, LIBDIR);
    program();
    fclose(outf);
    ended();
    if (rename(tmppath, outpath) != 0) {
        remove(tmppath);
        printf("mcg65: cannot write %s\n", outpath);
        return 1;
    }
    return 0;
}
