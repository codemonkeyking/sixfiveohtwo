/* asm.c: the 6502 assembler (ADR 0096).
 *
 * Runs from the OS shell as `asm [-o out] prog.asm` and writes the load image
 * (ADR 0066) to `out`, or to `prog`, the path without .asm: the origin as two
 * bytes, least significant first, then the bytes from the origin on. It writes prog.tmp and renames it
 * over prog only when the whole assembly succeeds, so a failed run leaves the
 * old image as it was. `prog` then runs as a command when it is in /bin.
 *
 * Two passes read the source: the first sizes every line and defines the
 * labels, the second writes the bytes. Labels live in aux banks 2 and 3. The
 * pieces are in ../src/asm/. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <go65sys.h>

#define MAXPATH 64
#define MAXLINE 200
#define MAXDEPTH 3
#define BUFN 64

static FILE* outf;
static char outpath[MAXPATH + 4];
static char tmppath[MAXPATH + 8];
static unsigned char pass;
static unsigned pc;
static unsigned origin = 0x0A00;
static unsigned char sawOrg;
static unsigned errline;
static unsigned char errd;

static void die(const char* msg, const char* arg);

#include "../src/asm/optab.c"
#include "../src/asm/sym.c"
#include "../src/asm/read.c"
#include "../src/asm/enc.c"

/* die prints file:line: message and ends the run with nothing written. */
static void die(const char* msg, const char* arg)
{
    if (outf != NULL) {
        fclose(outf);
        remove(tmppath);
    }
    if (depth > 0) {
        printf("%s:%u: %s%s\n", pathof(errd), errline, msg, arg);
    } else {
        printf("asm: %s%s\n", msg, arg);
    }
    exit(1);
}

/* runpass reads the whole source once. */
static void runpass(const char* src)
{
    depth = 0;
    pushsrc(src, src);
    nmac = 0;
    mfill = 0;
    xm = 255;
    pc = 0x0A00;
    while (progline()) {
        doline();
    }
    while (depth > 0) {
        fclose(srcf[depth - 1]);
        --depth;
    }
}

int main(int argc, char* argv[])
{
    char* src;
    char* out;
    unsigned n;

    out = NULL;
    src = NULL;
    for (n = 1; n < (unsigned)argc; ++n) {
        if (strcmp(argv[n], "-o") == 0 && out == NULL && n + 1 < (unsigned)argc) {
            ++n;
            out = argv[n];
        } else if (src == NULL) {
            src = argv[n];
        } else {
            src = NULL;
            break;
        }
    }
    if (src == NULL) {
        puts("usage: asm [-o out] file.asm");
        return 1;
    }
    n = strlen(src);
    if (n > MAXPATH - 8 || n < 5 || strcmp(src + n - 4, ".asm") != 0 || (out != NULL && strlen(out) > MAXPATH)) {
        puts("usage: asm [-o out] file.asm");
        return 1;
    }
    if (out != NULL) {
        strcpy(outpath, out);
    } else {
        memcpy(outpath, src, n - 4);
        outpath[n - 4] = 0;
    }
    strcpy(tmppath, outpath);
    strcat(tmppath, ".tmp");

    pass = 1;
    runpass(src);

    outf = fopen(tmppath, "w");
    if (outf == NULL) {
        printf("asm: cannot write %s\n", tmppath);
        return 1;
    }
    fputc((int)(origin & 0xFF), outf);
    fputc((int)(origin >> 8), outf);
    outpc = origin;
    pass = 2;
    sawOrg = 0;
    runpass(src);
    fclose(outf);
    outf = NULL;
    if (rename(tmppath, outpath) != 0) {
        remove(tmppath);
        printf("asm: cannot write %s\n", outpath);
        return 1;
    }
    return 0;
}
