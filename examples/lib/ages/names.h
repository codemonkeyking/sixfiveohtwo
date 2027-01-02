/* names.h: the names in ages, and the lines that it says often. They are in the file
 * names, a line each, and wait in bank 3 behind what land.h keeps there, because main
 * memory has no room for them. */

#define NAMES   0x2C00u         /* in bank 3: the lines, with a zero behind each */
#define PLACES  0x2A00u         /* and where each one begins */
#define LONGEST 40

/* The first line of each group, in the order of the file: plain numbers, as long
 * macros do not fit into others. load_names() finds out when N_ALL is wrong, and a
 * test looks at the last line of each group. */
#define N_ITEMS      0
#define N_KNOWN      16         /* discoveries */
#define N_LANDS      37         /* what is on a sector */
#define N_TOWNS      45         /* 16 for each people */
#define N_REASONS    109
#define N_EXTRAS     129
#define N_PEOPLES    141
#define N_ALL        146

#define TOWNS   64

#define item_name(i)      say(N_ITEMS + (i))
#define discovery_name(d) say(N_KNOWN + (d))
#define terrain_name(t)   say(N_LANDS + (t))
#define town_name(n)      say(N_TOWNS + (n))
#define reason(e)         say(N_REASONS + (e))
#define extra_name(x)     say(N_EXTRAS + (x))
#define people_name(who)  say(N_PEOPLES + (who))

/* A line by its number. It is good until three others have been asked for. */
static char* say(unsigned char line)
{
    static char said[3][LONGEST];
    static unsigned char next;
    unsigned at;

    if (++next >= 3) {
        next = 0;
    }
    mm_fetch(&at, STORE, PLACES + ((unsigned)line << 1), 2);
    mm_fetch(said[next], STORE, at, LONGEST);
    return said[next];
}

#pragma paged

/* Read the file. Returns 0 when it is not there or has another number of lines. */
static unsigned char load_names(void)
{
    static char line[LONGEST + 1];
    FILE* f = fopen("/lib/ages/names", "r");
    unsigned at = NAMES;
    unsigned char n = 0, size;

    if (!f) {
        return 0;
    }
    while (fgets(line, sizeof(line), f)) {
        size = strlen(line);
        line[size - 1] = 0;
        mm_stash(&at, STORE, PLACES + ((unsigned)n << 1), 2);
        mm_stash(line, STORE, at, size);
        at += size;
        ++n;
    }
    fclose(f);
    return n == N_ALL;
}

#pragma resident
