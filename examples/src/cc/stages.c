/* stages.c: queue the stages that turn a source file into an image (ADR 0100).
 *
 * Shared by cc and run. A program cannot run another program and wait for it,
 * so the stages are queued with go65_queue and run by the shell in order after
 * the caller returns; the first one that fails stops the rest. With -E or -S
 * the intermediate files are the source's name with .i and .asm. A full build
 * keeps them out of the way, as .name.i and .name.asm, so it never overwrites
 * a hand-written name.asm beside name.c. */

#define PATHLEN 40
#define QLEN 80

static char ipath[PATHLEN + 8];
static char spath[PATHLEN + 8];
static char line[QLEN + 1];
static unsigned char dirty;
static unsigned char overlay;   /* 1 to split the code into overlays (ADR 0091) */
static const char* who;

static void die(const char* msg, const char* arg)
{
    printf("%s: %s%s\n", who, msg, arg);
    exit(1);
}

static int newer(const unsigned char* a, const unsigned char* b)
{
    signed char i;

    for (i = 3; i >= 0; --i) {
        if (a[i] != b[i]) {
            return a[i] > b[i];
        }
    }
    return 0;
}

/* stale reports whether out must be made from in: always without update, after
 * an earlier stage was queued, when out is missing, or when in is newer. */
static int stale(unsigned char update, const char* in, const char* out)
{
    unsigned char ti[4];
    unsigned char to[4];

    if (!update || dirty) {
        return 1;
    }
    if (go65_stat(out, to) != 0 || go65_stat(in, ti) != 0) {
        return 1;
    }
    return newer(ti, to);
}

static void queue(const char* a, const char* b, const char* c, const char* d)
{
    if (strlen(a) + strlen(b) + strlen(c) + strlen(d) > 79) {
        die("command line too long: ", b);
    }
    strcpy(line, a);
    strcat(line, b);
    strcat(line, c);
    strcat(line, d);
    if (go65_queue(line) != 0) {
        die("shell queue full", "");
    }
}

/* suffix returns the length of src's extension (2 for .c, 4 for .asm), or 0. */
static unsigned char suffix(const char* src)
{
    unsigned n;

    n = strlen(src);
    if (n > 2 && strcmp(src + n - 2, ".c") == 0) {
        return 2;
    }
    if (n > 4 && strcmp(src + n - 4, ".asm") == 0) {
        return 4;
    }
    return 0;
}

/* hide writes the path of src (n - ext characters) with ".name" for its name
 * and suffix s into buf, so dir/name.c becomes dir/.name.i. */
static void hide(char* buf, const char* src, unsigned len, const char* s)
{
    unsigned slash;
    unsigned i;

    slash = 0;
    for (i = 0; i < len; ++i) {
        if (src[i] == '/') {
            slash = i + 1;
        }
    }
    memcpy(buf, src, slash);
    buf[slash] = '.';
    memcpy(buf + slash + 1, src + slash, len - slash);
    buf[len + 1] = 0;
    strcat(buf, s);
}

/* plan queues the stages from src (a .c or .asm path) to out. stop is 0 for
 * the whole way, 'E' to stop after cpp (the result goes to out, or to the .i
 * file) and 'S' after mcc (to out, or the .asm file). update skips stages
 * whose output is not older than their input. */
static void plan(const char* src, const char* out, char stop, unsigned char update)
{
    unsigned n;
    unsigned char ext;

    n = strlen(src);
    ext = suffix(src);
    if (n > PATHLEN || (out != NULL && strlen(out) > PATHLEN)) {
        die("path too long: ", src);
    }
    dirty = 0;
    if (ext == 2) {
        if (stop == 0) {
            hide(ipath, src, n - 2, ".i");
            hide(spath, src, n - 2, ".asm");
        } else {
            memcpy(ipath, src, n - 2);
            ipath[n - 2] = 0;
            strcpy(spath, ipath);
            strcat(ipath, ".i");
            strcat(spath, ".asm");
        }
        if (stale(update, src, ipath) || stop == 'E') {
            if (stop == 'E' && out != NULL) {
                queue("cpp ", src, " > ", out);
            } else {
                queue("cpp ", src, " > ", ipath);
            }
            dirty = 1;
        }
        if (stop == 'E') {
            return;
        }
        if (stale(update, ipath, spath)) {
            queue(overlay ? "mcc -overlay " : "mcc ", ipath, "", "");
            dirty = 1;
        }
        if (stop == 'S') {
            if (out != NULL && strcmp(out, spath) != 0) {
                queue("mv ", spath, " ", out);
            }
            return;
        }
        src = spath;
    }
    if (stale(update, src, out)) {
        queue("asm -o ", out, " ", src);
    }
}
