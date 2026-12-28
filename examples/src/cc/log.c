/* log.c: how far a build is (ADR 0175).
 *
 * Shared by cpp, mcc and asm. cc starts them with -p and their place, as in
 * -p 2/3. Then they show it with their name and that of the source, a dot for
 * every so many lines, and what they made of it:
 *
 *   2/3 mcc rails.c ....... 9886 lines
 *
 * All of it goes to the screen, past a redirect. Without -p they are silent. */

static const char* logplace;   /* what came with -p, or null */
static unsigned char logopen;  /* the line has begun and not ended */
static unsigned loglines;

/* LOGLINE counts a line. n, a power of 2, are a dot. */
#define LOGLINE(n) if ((++loglines & ((n) - 1)) == 0) logdot()

static void logdot(void)
{
    if (logopen) {
        fputs(logopen == 1 ? " ." : ".", stderr);
        logopen = 2;
    }
}

/* logstart begins the line. The hidden files that cc keeps between the stages
 * have a dot before the name of the C source that they come from. */
static void logstart(const char* tool, const char* src)
{
    const char* name = strrchr(src, '/');
    const char* end;

    if (logplace == NULL) {
        return;
    }
    name = name == NULL ? src : name + 1;
    end = strrchr(name, '.');
    fprintf(stderr, "%s %s ", logplace, tool);
    if (name[0] == '.' && end != NULL && (strcmp(end, ".i") == 0 || strcmp(end, ".asm") == 0)) {
        for (++name; name < end; ++name) {
            fputc(*name, stderr);
        }
        name = ".c";
    }
    fputs(name, stderr);
    logopen = 1;
}

/* logbreak ends the line before a message. */
static void logbreak(void)
{
    if (logopen) {
        fputc('\n', stderr);
        logopen = 0;
    }
}

static void logend(unsigned long n, const char* what)
{
    if (logopen) {
        fprintf(stderr, " %lu %s", n, what);
        logbreak();
    }
}
