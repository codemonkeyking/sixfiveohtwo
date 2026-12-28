/* asm.c: the 6502 assembler (ADR 0096).
 *
 * Runs from the OS shell as `asm [-d] [-o out] prog.asm` and writes the load image
 * (ADR 0066) to `out`, or to `prog`, the path without .asm: the origin as two
 * bytes, least significant first, then the bytes from the origin on. It writes prog.tmp and renames it
 * over prog only when the whole assembly succeeds, so a failed run leaves the
 * old image as it was. `prog` then runs as a command when it is in /bin.
 *
 * A source with .overlay sections becomes an extended image (ADR 0108): $FFFF,
 * the origin, the length and the start of the main bytes, those bytes, and then
 * the segments.
 *
 * With -d it also lists the files it reads, for cc (../src/cc/list.c).
 *
 * Two passes read the source: the first sizes every line and defines the
 * labels, the second writes the bytes. Labels live in aux banks 2 and 3. The
 * pieces are in ../src/asm/. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sixsys.h>

#define MAXPATH 64
#define MAXLINE 200
#define MAXDEPTH 3
#define BUFN 250 /* a line inside a block is read faster */

static FILE* outf;
static long outpc;
static char outpath[MAXPATH + 4];
static char tmppath[MAXPATH + 8];
static unsigned char pass;
static unsigned pc;
static unsigned origin = 0x0A00;
static unsigned char sawOrg;
static unsigned errline;
static unsigned char errd;

static void die(const char* msg, const char* arg);

#include "../src/cc/list.c"
#include "../src/cc/log.c"
#include "../src/asm/optab.c"
#include "../src/asm/sym.c"
#include "../src/asm/read.c"
#include "../src/asm/branch.c"
#include "../src/asm/enc.c"

/* dropsegs removes the segments' files. */
static void dropsegs(void)
{
    unsigned char n;

    for (n = 0; n < SEGS; ++n) {
        if (segis[n] & MADE) {
            segname(n);
            remove(tmppath);
        }
    }
    segname(NOSEG);
}

static void word(unsigned v)
{
    fputc((int)(v & 0xFF), outf);
    fputc((int)(v >> 8), outf);
}

/* addsegs writes the segments after the main bytes. */
static void addsegs(void)
{
    static unsigned char buf[128];
    unsigned char n;
    unsigned got;

    fputc(segs, outf);
    for (n = 0; n < SEGS; ++n) {
        if (segis[n]) {
            fputc(n, outf);
            word(segpc[n] - OVBASE);
            segname(n);
            segf = fopen(tmppath, "r");
            segname(NOSEG);
            if (segf == NULL) {
                die("cannot read an overlay's file", "");
            }
            while ((got = fread(buf, 1, sizeof(buf), segf)) > 0) {
                fwrite(buf, 1, got, outf);
            }
            fclose(segf);
            segf = NULL;
        }
    }
    dropsegs();
}

/* die prints file:line: message and ends the run with nothing written. */
static void die(const char* msg, const char* arg)
{
    if (segf != NULL) {
        fclose(segf);
    }
    dropsegs();
    if (outf != NULL) {
        fclose(outf);
        remove(tmppath);
    }
    logbreak();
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
    unsigned char n;

    for (n = 0; n < SEGS; ++n) {
        segpc[n] = OVBASE;
    }
    depth = 0;
    nneed = 0;
    ngrow = 0;
    skipping = 0;
    pushsrc(src, src);
    nmac = 0;
    mfill = 0;
    xm = 255;
    pc = 0x0A00;
    while (progline()) {
        doline();
        LOGLINE(1024);
    }
    while (depth > 0) {
        fclose(srcf[depth - 1]);
        --depth;
    }
    settle(1);
    leaveseg();
}

int main(int argc, char* argv[])
{
    char* src;
    char* out;
    unsigned n;
    unsigned end;
    unsigned char list;

    list = 0;
    out = NULL;
    src = NULL;
    for (n = 1; n < (unsigned)argc; ++n) {
        if (strcmp(argv[n], "-o") == 0 && out == NULL && n + 1 < (unsigned)argc) {
            ++n;
            out = argv[n];
        } else if (strcmp(argv[n], "-d") == 0) {
            list = 1;
        } else if (strcmp(argv[n], "-p") == 0 && n + 1 < (unsigned)argc) {
            ++n;
            logplace = argv[n];
        } else if (src == NULL) {
            src = argv[n];
        } else {
            src = NULL;
            break;
        }
    }
    if (src == NULL) {
        puts("usage: asm [-d] [-p place] [-o out] file.asm");
        return 1;
    }
    n = strlen(src);
    if (n > MAXPATH - 8 || n < 5 || strcmp(src + n - 4, ".asm") != 0 || (out != NULL && strlen(out) > MAXPATH)) {
        puts("usage: asm [-d] [-p place] [-o out] file.asm");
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

    initmnem();
    initsym();
    for (n = 0; n < 256; ++n) {
        wtab[n] = (unsigned char)isw((char)n);
    }
    if (list) {
        startlist(src, 4);
    }
    logstart("asm", src);
    pass = 1;
    runpass(src);
    note(".");

    outf = fopen(tmppath, "w");
    if (outf == NULL) {
        logbreak();
        printf("asm: cannot write %s\n", tmppath);
        return 1;
    }
    end = pc;
    if (segs) {
        if (end > OVBASE) {
            die("the program passes the overlay window at $7800", "");
        }
        word(0xFFFFu);
        word(origin);
        word(end - origin);
    }
    word(origin);
    outpc = origin;
    pass = 2;
    sawOrg = 0;
    runpass(src);
    if (segs) {
        while (outpc < (long)end) {
            fputc(0, outf);
            ++outpc;
        }
        addsegs();
    }
    fclose(outf);
    outf = NULL;
    if (rename(tmppath, outpath) != 0) {
        remove(tmppath);
        logbreak();
        printf("asm: cannot write %s\n", outpath);
        return 1;
    }
    for (n = 0; n < SEGS; ++n) {
        outpc += segpc[n] - OVBASE;
    }
    logend(outpc - origin, "bytes");
    return 0;
}
