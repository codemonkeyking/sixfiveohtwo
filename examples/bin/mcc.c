/* mcc.c: the mini-C compiler (ADR 0086), first half (ADR 0206).
 *
 * Runs from the OS shell as `mcc hello.c` and leaves hello.asm beside the
 * source. Run the result with `./hello.asm`. This half reads C and writes the
 * intermediate form (ir.c) to hello.ir. Then it starts the second half in its place,
 * mcg65, which writes the assembly and removes that file. With -i it stops before.
 *
 * It is one pass: the parser reads the source a character at a time and writes as it
 * goes. String literals wait in aux bank 2. The pieces are in ../src/mcc/. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <sixsys.h>

#define MAXPATH 72
#define MAXNAME 32

static unsigned char marks; /* write what a debugger needs too (mcc -g, ADR 0190 and 0191) */
static char irpath[MAXPATH];

static void fail2(const char* msg, const char* arg);
static void fail(const char* msg);
static void fits(unsigned char bytes, long v);
static void warn(unsigned line, const char* msg, const char* arg);
static void note(char kind, unsigned char slot, const char* name, unsigned char type, unsigned pos);
static void notetype(const char* name, unsigned char type);
static void noteagg(unsigned char t);

#include "../src/cc/log.c"
#include "../src/mcc/sizes.c"
#include "../src/mcc/ir.c"
#include "../src/mcc/bank.c"
#include "../src/mcc/pool.c"
#include "../src/mcc/names.c"
#include "../src/mcc/types.c"
#include "../src/mcc/lex.c"
#include "../src/mcc/emit.c"
#include "../src/mcc/sym.c"
#include "../src/mcc/const.c"
#include "../src/mcc/parse.c"

static void fail2(const char* msg, const char* arg)
{
    if (irf != NULL) {
        fclose(irf);
        remove(irpath);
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

/* finish writes what follows the functions: the libraries, the strings, and where the
 * globals are that begin as zeros. */
static void finish(void)
{
    unsigned char i;
    unsigned char n;
    unsigned off;
    unsigned s;
    unsigned char buf[ROW];

    if (findfunc("main") < 0 || !FDEFINED(findfunc("main"))) {
        errline = 1;
        fail("no main function");
    }
    if (marks) {
        wb(IR_NOTE);
        wtext("0"); /* no line of the source is behind what follows */
        for (i = 0; i < nglobs; ++i) {
            if (GNAME(i)[0] != '0') { /* no static local */
                note('g', 0, GNAME(i), GTYPE(i), 0);
            }
        }
    }
    wb(IR_TAIL);
    for (i = 0; i < nasms; ++i) {
        wb(IR_SOURCE);
        wtext(asms[i]);
    }
    for (i = 0; i < nlibs; ++i) {
        wb(IR_LIBRARY);
        wtext(libs[i]);
    }
    wb(IR_STRINGS);
    off = 0;
    n = ROW;
    for (s = 0; s < nstr; ++s) {
        wb(IR_STRTEXT);
        ww(s);
        do {
            if (n == ROW) {
                pool_read(buf, off, ROW);
                off += ROW;
                n = 0;
            }
            i = buf[n];
            ++n;
            e_data(i);
        } while (i != 0);
        e_rowend();
    }
    wb(IR_ZEROED);
    ww((unsigned)bssoff);
    for (s = 0; s < nglobs; ++s) {
        off = GOFF(s);
        if (off) {
            wb(IR_GPOS);
            wb((unsigned char)s);
            ww(off - 1);
        }
    }
    wb(IR_END);
    wflush();
}

/* word adds an option or a path to the command line of the second half. A space in
 * it is no end of the word. */
static char command[160];

static void word(register const char* s)
{
    register char* to = command + strlen(command);

    *to++ = ' ';
    while (*s != 0) {
        *to++ = *s == ' ' ? 1 : *s;
        ++s;
    }
    *to = 0;
}

int main(int argc, char* argv[])
{
    char* src;
    int i;
    unsigned char slash;
    unsigned char stop;

    LCWRO = 0; /* the RAM under the ROM takes stores (names.c) */
    src = 0;
    stop = 0;
    strcpy(command, "mcg65 -d");
    for (i = 1; i < argc; ++i) {
        if (strcmp(argv[i], "-overlay") == 0 || strcmp(argv[i], "-paged") == 0 || strcmp(argv[i], "-65c02") == 0) {
            word(argv[i]);
        } else if (strcmp(argv[i], "-g") == 0) {
            word(argv[i]);
            marks = 1;
        } else if (strcmp(argv[i], "-i") == 0) {
            stop = 1;
        } else if (strcmp(argv[i], "-segsize") == 0 && i + 1 < argc && strlen(argv[i + 1]) < 6) {
            word(argv[i]);
            ++i;
            word(argv[i]);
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
    if (src == 0 || strlen(command) > 60) {
        puts("usage: mcc [-g] [-i] [-overlay|-paged] [-segsize bytes] [-65c02] [-p place] file.c|file.i");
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
    strcpy(irpath, src);
    strcpy(irpath + strlen(src) - 1, "ir");

    ins[0].f = fopen(src, "r");
    if (ins[0].f == NULL) {
        printf("mcc: cannot open %s\n", src);
        return 1;
    }
    strcpy(ins[0].name, src + slash);
    ins[0].line = 1;
    depth = 1;

    irf = fopen(irpath, "w");
    if (irf == NULL) {
        printf("mcc: cannot write %s\n", irpath);
        return 1;
    }
    ws("mcir");
    wb(IR_VERSION);
    wb(INTSIZE);
    wb(PTRSIZE);
    wb(ALIGNMENT);
    logstart("mcc", src);
    program();
    finish();
    logend(loglines, "lines");
    fclose(irf);
    if (stop) {
        return 0;
    }
    word(irpath);
    six_chain("/bin/mcg65", command);
    remove(irpath);
    puts("mcc: cannot start /bin/mcg65");
    return 1;
}
