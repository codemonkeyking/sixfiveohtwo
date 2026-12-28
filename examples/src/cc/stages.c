/* stages.c: queue the stages that turn a source file into an image (ADR 0100).
 *
 * Shared by cc and run. A program cannot run another program and wait for it,
 * so the stages are queued with six_queue and run by the shell in order after
 * the caller returns; the first one that fails stops the rest. With -E or -S
 * the intermediate files are the source's name with .i and .asm. A full build
 * keeps them out of the way, as .name.i and .name.asm, so it never overwrites
 * a hand-written name.asm beside name.c. */

#define PATHLEN 40
#define QLEN 80

static char ipath[PATHLEN + 8];
static char spath[PATHLEN + 8];
static char line[QLEN + 1];
static unsigned char used; /* characters in line, QLEN when it is too long */
static const char* compiler = "mcc "; /* cc adds an option that splits the code into overlays (ADR 0091) */
static const char* who;
static unsigned char quiet; /* 1 to say nothing but errors */
static char stage; /* the one being queued, and how many there are, as digits */
static char stages;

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

/* stale reports whether out must be made from in: always without update, when out
 * is missing, or when in is newer. */
static int stale(unsigned char update, const char* in, const char* out)
{
    unsigned char ti[4];
    unsigned char to[4];

    if (!update) {
        return 1;
    }
    if (six_stat(out, to) != 0 || six_stat(in, ti) != 0) {
        return 1;
    }
    return newer(ti, to);
}

/* add puts text at the end of line. */
static void add(const char* s)
{
    while (*s != 0 && used < QLEN) {
        line[used] = *s;
        ++used;
        ++s;
    }
    line[used] = 0;
}

/* addword does so for a path or an argument, in quotes if the shell would not
 * read it back as it is (ADR 0156). */
static void addword(const char* s)
{
    char c[2];
    const char* p;

    p = s;
    while (*p != 0 && strchr(" $*?<>|;&\"'", *p) == NULL) {
        ++p;
    }
    if (*p == 0) {
        add(s);
        return;
    }
    c[1] = 0;
    add("'");
    while (*s != 0) {
        c[0] = *s;
        if (*s == '\'') {
            add("'\"'\"'");
        } else {
            add(c);
        }
        ++s;
    }
    add("'");
}

/* queue queues a line of a command, a path, more of the command and a path. The
 * space before it tells the shell not to show it: with -p the tool itself says
 * what it does (log.c), if that fits the line. */
static void queue(const char* a, const char* b, const char* c, const char* d)
{
    char place[8];
    unsigned char log;

    ++stage;
    for (log = !quiet; ; log = 0) {
        used = 0;
        add(" ");
        add(a);
        if (log) {
            strcpy(place, "-p 1/3 ");
            place[3] = stage;
            place[5] = stages;
            add(place);
        }
        addword(b);
        add(c);
        addword(d);
        if (used != QLEN) {
            break;
        }
        if (!log) {
            die("command line too long: ", b);
        }
    }
    if (six_queue(line) != 0) {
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

/* edited reports whether a file that the source includes is missing or newer than
 * out, by the list that cpp or asm left (list.c), or whether the list has no end
 * because the build stopped. */
static int edited(const char* src, unsigned char ext, const char* out)
{
    static char name[PATHLEN + 80];
    unsigned char to[4];
    unsigned char ti[4];
    unsigned dir;
    unsigned n;
    FILE* f;
    char* at;

    n = strlen(src) - ext;
    hide(name, src, n, ".d");
    if (six_stat(out, to) != 0) {
        return 1;
    }
    f = fopen(name, "r");
    if (f == NULL) {
        return 0; /* built before there were lists */
    }
    for (dir = n; dir != 0 && src[dir - 1] != '/'; --dir) {
    }
    at = name + dir;            /* the directory is there already */
    while (fgets(at, 80, f) != NULL) {
        at[strcspn(at, "\n")] = 0;
        if (strcmp(at, ".") == 0) {
            fclose(f);
            return 0;
        }
        if (six_stat(at[0] == '/' ? at : name, ti) != 0 || newer(ti, to)) {
            break;
        }
    }
    fclose(f);
    return 1;
}

/* plan queues the stages from src (a .c or .asm path) to out. stop is 0 for
 * the whole way, 'E' to stop after cpp (the result goes to out, or to the .i
 * file) and 'S' after mcc (to out, or the .asm file). update skips stages
 * whose output is not older than their input and what that includes. */
static void plan(const char* src, const char* out, char stop, unsigned char update)
{
    unsigned n;
    unsigned char ext;
    unsigned char first; /* the stages before this one have nothing to do */

    n = strlen(src);
    ext = suffix(src);
    if (n > PATHLEN || (out != NULL && strlen(out) > PATHLEN)) {
        die("path too long: ", src);
    }
    stage = '0';
    if (ext == 4) {
        if (stale(update, src, out) || edited(src, ext, out)) {
            stages = '1';
            queue("asm -d ", src, " -o ", out);
        }
        return;
    }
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
    if (stop == 'E' || stale(update, src, ipath) || edited(src, ext, ipath)) {
        first = 1;
    } else if (stale(update, ipath, spath)) {
        first = 2;
    } else if (stop == 0 && stale(update, spath, out)) {
        first = 3;
    } else {
        first = 4;
    }
    stages = (char)((stop == 'E' ? '2' : stop == 'S' ? '3' : '4') - first);
    if (first == 1) {
        queue("cpp -d ", src, " > ", stop == 'E' && out != NULL ? out : ipath);
        if (stop == 'E') {
            return;
        }
    }
    if (first <= 2) {
        queue(compiler, ipath, "", "");
    }
    if (stop == 'S') {
        if (out != NULL && strcmp(out, spath) != 0) {
            quiet = 1; /* mv has no -p */
            queue("mv ", spath, " ", out);
        }
        return;
    }
    if (first <= 3) {
        queue("asm ", spath, " -o ", out);
    }
}
