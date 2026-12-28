/* mcc.c: the mini-C compiler (ADR 0086).
 *
 * Runs from the OS shell as `mcc hello.c` and writes hello.asm beside the
 * source. Run the result with `./hello.asm`. It writes hello.asm.tmp and
 * renames it over hello.asm only when the whole compile succeeds, so a
 * failed compile leaves the old output as it was.
 *
 * The compiler is one pass: the parser reads the source a character at a
 * time and writes assembly as it goes. String literals wait in aux bank 3.
 * The pieces are in ../src/mcc/. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sixsys.h>

#define MAXPATH 72
#define MAXNAME 32

static FILE* outf;
static unsigned char marks; /* comments tell of the source (mcc -g, ADR 0190 and 0191) */
static char outpath[MAXPATH];
static char tmppath[MAXPATH + 4];

static void fail2(const char* msg, const char* arg);
static void fail(const char* msg);
static void fits(unsigned char bytes, long v);
static void warn(unsigned line, const char* msg, const char* arg);
static void note(char kind, unsigned char slot, const char* name, unsigned char type, unsigned pos);
static void noteagg(unsigned char t);

#include "../src/cc/log.c"
#include "../src/mcc/bank.c"
#include "../src/mcc/names.c"
#include "../src/mcc/types.c"
#include "../src/mcc/lex.c"
#include "../src/mcc/sym.c"
#include "../src/mcc/gen.c"
#include "../src/mcc/const.c"
#include "../src/mcc/parse.c"

static void fail2(const char* msg, const char* arg)
{
    if (outf != NULL) {
        fclose(outf);
        remove(tmppath);
    }
    logbreak();
    printf("%s:%u: %s%s\n", depth > 0 ? ins[depth - 1].name : "mcc", errline, msg, arg);
    exit(1);
}

static void fail(const char* msg)
{
    fail2(msg, "");
}

static void warn(unsigned line, const char* msg, const char* arg)
{
    logbreak();
    printf("%s:%u: warning: %s%s\n", ins[depth - 1].name, line, msg, arg);
}

/* fits warns when a constant has bits that a type of so many bytes has no room
 * for. */
static void fits(unsigned char bytes, long v)
{
    long most = bytes == 1 ? 255L : 65535L;

    if (bytes < 4 && (v > most || v < -(most >> 1) - 1)) {
        logbreak();
        printf("%s:%u: warning: %ld does not fit\n", ins[depth - 1].name, errline, v);
    }
}

/* finish writes what follows the code: the libraries and the strings. */
static void finish(void)
{
    unsigned char i;
    unsigned off;
    unsigned s;
    unsigned char buf[1];

    if (findfunc("main") < 0 || !FDEFINED(findfunc("main"))) {
        errline = 1;
        fail("no main function");
    }
    if (marks) {
        fputs(";@0\n", outf); /* no line of the source is behind what follows */
        for (i = 0; i < nglobs; ++i) {
            if (GNAME(i)[0] != '0') { /* no static local */
                note('g', 0, GNAME(i), GTYPE(i), 0);
            }
        }
    }
    if (overlay) {
        fputs(".overlay\n", outf); /* the rest is resident */
    }
    fprintf(outf, ".include \"%s%s.asm\"\n", LIBDIR, nseg > FILESEG ? "ovfile" : "ovnone");
    if (overlay) {
        fputs("MCCALLMAIN:\n  JSR MCFAR\n  .byte <F_main, >F_main, FSEG_main\n  RTS\n", outf);
        /* a pointer to a function leads here (ADR 0162) */
        for (i = 0; i < nfuncs; ++i) {
            if (FSIG(i) & 128) {
                fprintf(outf, "P_%s:\n  JSR MCFAR\n  .byte <F_%s, >F_%s, FSEG_%s\n  RTS\n", FNAME(i), FNAME(i), FNAME(i), FNAME(i));
            }
        }
    } else {
        fputs("MCCALLMAIN:\n  JMP F_main\n", outf);
    }
    if (usedptr) {
        /* the pointer is below the A bytes of arguments */
        fputs("MCCALP:\n  TAY\n  LDA (MCSP),Y\n  STA MCCALJ+1\n  INY\n  LDA (MCSP),Y\n  STA MCCALJ+2\n  DEY\n  TYA\nMCCALJ:\n  JMP $0000\n", outf);
    }
    if (!streams) {
        fputs("MCFCLOSEALL:\n  RTS\n", outf); /* stdio.asm leaves its own out */
    }
    for (i = 0; i < nasms; ++i) {
        fprintf(outf, ".include \"%s\"\n", asms[i]);
    }
    /* What is used comes before what it uses, or it would be left out (ADR 0164). */
    for (i = 0; i < nlibs; ++i) {
        fprintf(outf, ".include \"%s%s.asm\"\n", LIBDIR, libs[i]);
    }
    fprintf(outf, ".include \"%scrt.asm\"\n", LIBDIR);
    off = 0;
    for (s = 0; s < nstr; ++s) {
        fprintf(outf, "S_%u:\n", s);
        for (;;) {
            pool_read(buf, off, 1);
            ++off;
            g_byte(buf[0]);
            if (buf[0] == 0) {
                break;
            }
        }
        g_endbytes();
    }
    fprintf(outf, "MCEND:\n");
    if (nseg > FILESEG) {
        /* ovfile.asm's table: 26 rows of 5 bytes */
        fprintf(outf, "MCOVTAB = MCEND+%u\n", (unsigned)bssoff);
        bssoff += 130;
    }
    fprintf(outf, "MCFBUF = MCEND+%u\nMCFTAB = MCEND+%u\n", (unsigned)bssoff, (unsigned)bssoff + 1024);
    if (streams) {
        /* four 256-byte stream buffers, then four 16-byte records (ADR 0090) */
        bssoff += 1088;
    }
    /* the heap: up to the overlay window or the shell (ADR 0166) */
    fprintf(outf, "MCHEAP = MCEND+%u\nMCHLIM = $%04X\n", (unsigned)(bssoff + 1), nseg ? 0x7800u : 0xBB00u);
    fprintf(outf, "MCBSS = $%04X\nMCOVSEGS = %u\n", (unsigned)bssoff, (unsigned)nseg);
    if (overlay) {
        for (i = 0; i < nfuncs; ++i) {
            if (!FDEFINED(i)) {
                fprintf(outf, "FSEG_%s = $FF\n", FNAME(i));
            }
        }
    }
    for (s = 0; s < nglobs; ++s) {
        if (GOFF(s)) {
            fprintf(outf, "GV_%s = MCEND+%u\n", GNAME(s), GOFF(s) - 1);
        }
    }
}

int main(int argc, char* argv[])
{
    char* src;
    int i;
    unsigned char slash;

    LCWRO = 0; /* the RAM under the ROM takes stores (names.c) */
    src = 0;
    for (i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "-overlay") == 0) {
            overlay = 1;
        } else if (strcmp(argv[i], "-paged") == 0) {
            overlay = 1;
            nseg = FILESEG;
        } else if (strcmp(argv[i], "-g") == 0) {
            marks = 1;
        } else if (strcmp(argv[i], "-segsize") == 0 && i + 1 < argc) {
            ++i;
            segcap = 0;
            for (slash = 0; argv[i][slash] >= '0' && argv[i][slash] <= '9'; ++slash) {
                segcap = segcap * 10 + argv[i][slash] - '0';
            }
        } else if (strcmp(argv[i], "-p") == 0 && i + 1 < argc) {
            ++i;
            logplace = argv[i];
        } else if (src == 0 && argv[i][0] != '-') {
            src = argv[i];
        } else {
            src = 0;
            break;
        }
    }
    if (src == 0) {
        puts("usage: mcc [-g] [-overlay|-paged] [-segsize bytes] [-p place] file.c|file.i");
        return 1;
    }
    if (strlen(src) > MAXPATH - 8 || strlen(src) < 3 || (strcmp(src + strlen(src) - 2, ".c") != 0 && strcmp(src + strlen(src) - 2, ".i") != 0)) {
        puts("mcc: the source must be a .c or .i file");
        return 1;
    }
    slash = 0;
    for (i = 0; src[i] != 0; ++i) {
        if (src[i] == '/') {
            slash = (unsigned char)(i + 1);
        }
    }
    strcpy(outpath, src);
    strcpy(outpath + strlen(src) - 1, "asm");
    strcpy(tmppath, outpath);
    strcat(tmppath, ".tmp");

    ins[0].f = fopen(src, "r");
    if (ins[0].f == NULL) {
        printf("mcc: cannot open %s\n", src);
        return 1;
    }
    strcpy(ins[0].name, src + slash);
    ins[0].line = 1;
    depth = 1;

    outf = fopen(tmppath, "w");
    if (outf == NULL) {
        printf("mcc: cannot write %s\n", tmppath);
        return 1;
    }
    fprintf(outf, "; %s, written by mcc (ADR 0086).\n.include \"%sstart.asm\"\n\n", outpath, LIBDIR);
    logstart("mcc", src);
    program();
    finish();
    logend(loglines, "lines");
    fclose(outf);
    outf = NULL;
    if (rename(tmppath, outpath) != 0) {
        remove(tmppath);
        printf("mcc: cannot write %s\n", outpath);
        return 1;
    }
    return 0;
}
