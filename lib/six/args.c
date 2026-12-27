/* args.c: split the shell's command line into argc and argv (ADR 0071).
 *
 * The shell keeps the typed command (one pipeline stage, without < and >)
 * at ARGBUF $0600 and points ARGPTR ($AE/$AF) at the text after the
 * command word. argv[0] is the command word; argv[1..] are the words at
 * ARGPTR, split on spaces in place. A space inside a word is byte 1 there
 * (ADR 0156). */

#define ARGBUF ((char*)0x0600)
#define ARGPTR (*(char**)0xAE)
#define ARGSP 1

/* The table has a page of OS memory, $0700, that nothing else uses while a C
 * program runs (ADR 0128): 127 words, the most a line holds, and the null. */
#define MAXARGS 127
#define args ((char**)0x0700)

extern int _argc;          /* callmain.o: __argc, __argv */
extern char** _argv;

static char* word(char* p, unsigned char n)
{
    char* start;
    while (*p == ' ') {
        ++p;
    }
    if (*p == '\0' || n >= MAXARGS) {
        return 0;
    }
    start = p;
    while (*p != '\0' && *p != ' ') {
        if (*p == ARGSP) {
            *p = ' ';
        }
        ++p;
    }
    if (*p == ' ') {
        *p++ = '\0';
    }
    args[n] = start;
    return p;
}

void six_initargs(void)
{
    unsigned char n = 0;
    char* rest = ARGPTR;
    char* p;

    /* argv[0]: the first word of ARGBUF, copied so splitting it cannot
     * cut the argument text ARGPTR points at. */
    static char name[32];
    unsigned char i = 0;
    p = ARGBUF;
    while (*p == ' ') {
        ++p;
    }
    while (*p != '\0' && *p != ' ' && i < sizeof name - 1) {
        name[i++] = *p == ARGSP ? ' ' : *p;
        ++p;
    }
    name[i] = '\0';
    args[n++] = name;

    p = rest;
    if (p != 0 && (unsigned)p >= 0x0600 && (unsigned)p < 0x0700) {
        while ((p = word(p, n)) != 0) {
            ++n;
        }
    }
    args[n] = 0;
    _argc = n;
    _argv = args;
}
