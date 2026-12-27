/* list.c: the names of the files that a build read (ADR 0170).
 *
 * Shared by cpp and asm. With -d they leave the list beside the source:
 * dir/.name.d for dir/name.c, a name on each line. A name starts at the
 * directory of the source, or with a slash. The last line is a dot; without it
 * the build stopped. cc, run and the shell read the list to see that a program
 * is older than what it includes. */

static char listpath[80];       /* empty without -d */
static unsigned listdir;        /* how much of it is the directory */

/* note adds a name before the file is opened, so that one that is missing is there
 * too, and a handle is free for this. */
static void note(const char* path)
{
    FILE* f;

    if (listpath[0] == 0) {
        return;
    }
    f = fopen(listpath, "a");
    if (f != NULL) {
        fprintf(f, "%s\n", memcmp(path, listpath, listdir) == 0 ? path + listdir : path);
        fclose(f);
    }
}

/* startlist empties the list of src, which ends in ext more characters. */
static void startlist(const char* src, unsigned char ext)
{
    unsigned n;
    unsigned i;
    FILE* f;

    n = strlen(src) - ext;
    listdir = 0;
    for (i = 0; i < n; ++i) {
        if (src[i] == '/') {
            listdir = i + 1;
        }
    }
    memcpy(listpath, src, listdir);
    listpath[listdir] = '.';
    memcpy(listpath + listdir + 1, src + listdir, n - listdir);
    strcpy(listpath + n + 1, ".d");
    f = fopen(listpath, "w");
    if (f == NULL) {
        listpath[0] = 0;
    } else {
        fclose(f);
    }
}
