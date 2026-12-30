/* realms.c: a game of nations against three realms of the machine (ADR 0204).
 *
 * Run it from the OS shell as `realms`. You lead humans, elves, dwarves or orcs on a
 * map that chance has made and that you do not know yet. Farms feed your people,
 * mines and towns bring gold, and armies are raised in towns, take land and fight.
 * All give their orders, and then a season passes for all. The game ends when one
 * realm is left, or after 100 seasons, and :w saves it.
 *
 * The keys are those of vi where vi has one: h j k l and the arrows move, w and b go
 * to the next army and the one before, and a colon begins a command. ? shows all.
 *
 * The idea of such a game is that of Conquer by Edward Barlow and Adam Bryant; the
 * rules, the numbers, the words and the code are our own.
 *
 * ../lib/realms has land.h, the map; rules.h, what can be ordered and what a season
 * brings; and minds.h, how the machine leads a realm. This file has the page, the
 * keys and the saved game. */

#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <six.h>
#include "../lib/realms/land.h"
#include "../lib/realms/rules.h"
#include "../lib/realms/minds.h"

/* ---- the page ---- */

#define ROWS    22              /* of the map */
#define SIDE    65              /* where the panel begins, */
#define SIDEW   15              /* and how wide it is */
#define NEWS    22              /* the row of messages, */
#define PROMPT  23              /* and that of questions */
#define TEXTB   1               /* the bank of the page */
#define GLYPHS  0x0400
#define INKS    0x0B80
#define C_TEXT  0x70
#define C_TITLE 0xB0
#define C_NEWS  0xF0
#define C_HERE  0x0F            /* the cursor */

static const char* const people_names[4] = { "humans", "elves", "dwarves", "orcs" };
static const unsigned char grounds[4] = { 4, 2, 3, 1 };        /* blue, green, brown, red */
static const char letters[] = "hedo";
static const char* const terrain_names[TERRAINS] = { "unknown", "water", "plain", "forest", "hills", "mountains" };

static unsigned char view;      /* 0 terrain, 1 uses, 2 owners */
#define VIEWS   3
static unsigned char top;       /* the first row of the map on the page */
static unsigned here;           /* the sector of the cursor */
static char text[82];
static unsigned char seen[REALMS * ARMIES];     /* armies that are in sight */

/* What each byte of the known map looks like, for this view. */
static unsigned char glyphs[256];
static unsigned char inks[256];
static unsigned char signs[REALMS];     /* and the armies of each realm */
static unsigned char sign_inks[REALMS];
#include "../lib/realms/page.asm"
void dress(unsigned char* cells, unsigned char* colors, unsigned char rows);
void muster(unsigned char* cells, unsigned first, unsigned size);

/* Where the rows of the page begin, as to multiply takes longer. */
static const unsigned rows_at[24] = {
    0, 80, 160, 240, 320, 400, 480, 560, 640, 720, 800, 880, 960, 1040, 1120, 1200, 1280, 1360, 1440, 1520, 1600,
    1680, 1760, 1840
};
#define ROW(y) rows_at[y]

/* Write a string with blanks behind it, in one color. */
static void put(unsigned char x, unsigned char y, unsigned char width, char* s, unsigned char color)
{
    static char line[80];
    unsigned at = ROW(y) + x, n = strlen(s);

    memset(line, ' ', width);
    memcpy(line, s, n < width ? n : width);
    mm_stash(line, TEXTB, GLYPHS + at, width);
    mm_fill(TEXTB, INKS + at, width, color);
}

static void news(char* s)
{
    put(0, NEWS, 80, s, C_NEWS);
}

#pragma paged

static void look_up_glyphs(void)
{
    static const char plains[] = " ~.%n^";
    static const unsigned char colors[] = { 0x00, 0xC0, 0xA0, 0x20, 0x30, 0x70 };
    register unsigned char c = 0, t;
    unsigned char glyph, color, owner;

    do {
        t = TERRAIN(c);
        glyph = t < TERRAINS ? plains[t] : ' ';
        color = t < TERRAINS ? colors[t] : 0;
        owner = OWNER(c);
        if (t >= PLAIN && t < TERRAINS) {
            if (owner && owner <= REALMS) {
                color = 0xF0 | grounds[realms[owner - 1].kind];
            }
            if (view == 0) {
                if (USE(c) == TOWN) {
                    glyph = '#';
                }
            } else if (view == 1) {
                glyph = "-fmt"[c >> 6];
            } else {
                glyph = owner && owner <= REALMS ? letters[realms[owner - 1].kind] : '-';
            }
        }
        glyphs[c] = glyph;
        inks[c] = color;
    } while (++c);
    for (c = 0; c < REALMS; ++c) {
        signs[c] = letters[realms[c].kind] - 32;
        sign_inks[c] = grounds[realms[c].kind] + 8;
    }
}

/* Rows of the map with the armies in them, some at a time. */
#define SOME    8
static void draw_rows(unsigned char from, unsigned char to)
{
    unsigned char* cells = (unsigned char*)belt;
    unsigned char* colors = cells + SOME * WIDE;
    unsigned at, size;
    unsigned char n;
    unsigned first;

    while (from <= to) {
        n = to - from + 1;
        if (n > SOME) {
            n = SOME;
        }
        first = (unsigned)(top + from) << 6;
        size = (unsigned)n << 6;
        mm_fetch(cells, STORE, KNOWN + first, size);
        dress(cells, colors, n);
        if (view == 0) {
            muster(cells, first, size);
        }
        at = ROW(from);
        mm_rect(0, (unsigned)cells, WIDE, TEXTB, GLYPHS + at, 80, WIDE, n);
        mm_rect(0, (unsigned)colors, WIDE, TEXTB, INKS + at, 80, WIDE, n);
        from += n;
    }
}

/* One sector with what is on it. */
static void draw_spot(unsigned spot, unsigned char cursor)
{
    unsigned char y = spot >> 6, c, glyph, ink, i;
    unsigned at;

    if (y < top || y >= top + ROWS) {
        return;
    }
    c = known(spot);
    glyph = glyphs[c];
    ink = inks[c];
    if (view == 0) {
        i = 0;
        while ((i = find(spot, i, REALMS * ARMIES)) != NONE) {
            if (seen[i]) {
                glyph = signs[i >> 4];
                ink = sign_inks[i >> 4];
                break;
            }
            ++i;
        }
    }
    if (cursor) {
        ink = C_HERE;
    }
    at = ROW(y - top) + (spot & WIDE - 1);
    mm_fill(TEXTB, GLYPHS + at, 1, glyph);
    mm_fill(TEXTB, INKS + at, 1, ink);
}

static void draw_map(void)
{
    draw_rows(0, ROWS - 1);
    draw_spot(here, 1);
}

/* Which armies the person sees. Near a sector only, when that is one. */
static void spy(unsigned near)
{
    unsigned char i;

    for (i = 0; i < ARMIES; ++i) {
        seen[i] = 1;
    }
    for (; i < REALMS * ARMIES; ++i) {
        if (armies[i].men == 0) {
            seen[i] = 0;
        } else if (near == NOWHERE || seen[i] || apart(near, armies[i].spot) <= 2) {
            seen[i] = in_sight(armies[i].spot);
        }
    }
}

/* ---- the panel ---- */

static char shown[20][SIDEW + 1];       /* what its lines say */

static void side(unsigned char y)
{
    static char line[SIDEW + 1];
    char* was = shown[y];

    text[SIDEW] = 0;
    if (strcmp(text, was)) {
        strcpy(was, text);
        memset(line, ' ', SIDEW);
        memcpy(line, text, strlen(text));
        mm_stash(line, TEXTB, GLYPHS + SIDE + ROW(y), SIDEW);   /* its color is there */
    }
}

static void draw_realm(void)
{
    struct realm* r = &realms[0];

    sprintf(text, "SEASON %d", season);
    put(SIDE, 0, SIDEW, text, C_TITLE);
    sprintf(text, "of the %s", people_names[r->kind]);
    side(1);
    forecast(0);
    sprintf(text, "food %ld", r->food);
    side(3);
    sprintf(text, food_change < 0 ? "     %ld" : "    +%ld", food_change);
    side(4);
    sprintf(text, "gold %ld", r->gold);
    side(5);
    sprintf(text, gold_change < 0 ? "     %ld" : "    +%ld", gold_change);
    side(6);
    sprintf(text, "land %u", r->sectors);
    side(7);
    sprintf(text, "towns %d", r->towns);
    side(8);
}

static void draw_sector(void)
{
    static struct sector s;
    static const char* const uses[4] = { "wild", "farm", "mine", "town" };
    unsigned char c = known(here), i, now, owner = OWNER(c);

    put(SIDE, 10, SIDEW, terrain_names[TERRAIN(c)], C_TITLE);
    text[0] = 0;
    if (TERRAIN(c) < PLAIN) {
        for (i = 11; i < 20; ++i) {
            side(i);
        }
        return;
    }
    if (owner == 0) {
        strcpy(text, "of nobody");
    } else if (owner == 1) {
        strcpy(text, "yours");
    } else {
        sprintf(text, "of the %s", people_names[realms[owner - 1].kind]);
    }
    side(11);
    strcpy(text, uses[c >> 6]);
    side(12);
    get_sector(here, &s);
    now = owner == 1 || in_sight(here);
    strcpy(text, "people ?");
    if (now) {
        sprintf(text, "people %u", s.people);
    }
    side(13);
    sprintf(text, "soil %d", s.soil);
    side(14);
    sprintf(text, "ore %d", s.ore);
    side(15);
    i = now ? find(here, 0, REALMS * ARMIES) : NONE;
    text[0] = 0;
    if (i != NONE) {
        if (i < ARMIES) {
            strcpy(text, "your army");
        } else {
            sprintf(text, "army of %s", people_names[realms[i >> 4].kind]);
        }
        side(17);
        sprintf(text, "%u men", armies[i].men);
        side(18);
        text[0] = 0;
        if (i < ARMIES) {
            sprintf(text, "%d moves", armies[i].moves);
        }
        side(19);
    } else {
        side(17);
        side(18);
        side(19);
    }
}

static void draw_page(void)
{
    unsigned char y;

    k_setcol(C_TEXT);
    k_cls();
    memset(shown, 0, sizeof(shown));
    look_up_glyphs();
    for (y = 0; y < ROWS; ++y) {
        put(WIDE, y, 1, "|", C_TEXT);
    }
    draw_map();
    draw_realm();
    draw_sector();
    put(SIDE, 21, SIDEW, "? shows keys", C_TEXT);
}

/* ---- the cursor ---- */

/* Move a plane of the map on the page, by way of a spare bank as they overlap. */
#define SPARE   3
static void slide(unsigned from, unsigned to, unsigned char rows)
{
    mm_rect(TEXTB, from, 80, SPARE, 0, WIDE, WIDE, rows);
    mm_rect(SPARE, 0, WIDE, TEXTB, to, 80, WIDE, rows);
}

/* Move the map on the page by some rows and draw those that come. */
static void scroll_to(unsigned char to)
{
    unsigned char n;
    unsigned by;

    if (to > top) {
        n = to - top;
        top = to;
        if (n >= ROWS) {
            draw_rows(0, ROWS - 1);
            return;
        }
        by = n * 80;
        slide(GLYPHS + by, GLYPHS, ROWS - n);
        slide(INKS + by, INKS, ROWS - n);
        draw_rows(ROWS - n, ROWS - 1);
    } else if (to < top) {
        n = top - to;
        top = to;
        if (n >= ROWS) {
            draw_rows(0, ROWS - 1);
            return;
        }
        by = n * 80;
        slide(GLYPHS, GLYPHS + by, ROWS - n);
        slide(INKS, INKS + by, ROWS - n);
        draw_rows(0, n - 1);
    }
}

static void go_there(unsigned spot)
{
    unsigned char y = spot >> 6;

    draw_spot(here, 0);
    here = spot;
    if (y < top) {
        scroll_to(y);
    } else if (y >= top + ROWS) {
        scroll_to(y - (ROWS - 1));
    }
    draw_spot(here, 1);
    draw_sector();
}

/* So many sectors in a direction, up to the edge. */
static void move_cursor(unsigned char way, unsigned char n)
{
    register unsigned char x = here & WIDE - 1;
    register unsigned char y = here >> 6;

    if (way == NORTH) {
        y = y > n ? y - n : 0;
    } else if (way == SOUTH) {
        y = y + n < DEEP ? y + n : DEEP - 1;
    } else if (way == WEST) {
        x = x > n ? x - n : 0;
    } else {
        x = x + n < WIDE ? x + n : WIDE - 1;
    }
    if (((unsigned)y << 6) + x != here) {
        go_there(((unsigned)y << 6) + x);
    }
}

/* ---- keys ---- */

#define KEY_LEFT 0x08           /* also Backspace */
#define KEY_DOWN 0x0E
#define KEY_UP   0x10
#define KEY_RIGHT 0x15
#define KEY_RET  0x0D
#define KEY_ESC  0x1B
#define KEY_DEL  0x7F

static unsigned waited;         /* frames, which make chance */

static unsigned char wait_key(void)
{
    unsigned char key;

    do {
        k_frame();
        ++waited;
        key = KEYLAT;
        KEYLAT = 0;
    } while (!(key & 0x80));
    return key & 0x7F;
}

/* The direction of a key, or NONE. */
static unsigned char way_of(unsigned char key)
{
    switch (key) {
    case 'k':
    case KEY_UP:
        return NORTH;
    case 'l':
    case KEY_RIGHT:
        return EAST;
    case 'j':
    case KEY_DOWN:
        return SOUTH;
    case 'h':
    case KEY_LEFT:
        return WEST;
    }
    return NONE;
}

static char answer[8];

/* Read a word behind a question. Returns 0 when Esc, or Backspace at its start,
 * leaves it. */
static unsigned char ask(char* question, unsigned char digits)
{
    unsigned char key, n = 0, given;

    for (;;) {
        answer[n] = 0;
        sprintf(text, "%s%s_", question, answer);
        put(0, PROMPT, 80, text, C_NEWS);
        key = wait_key();
        given = key == KEY_RET;
        if (key == KEY_LEFT || key == KEY_DEL) {
            if (n == 0) {
                key = KEY_ESC;
            } else {
                --n;
            }
        } else if (key > ' ' && n < (digits ? 4 : 6) && (!digits || (key >= '0' && key <= '9'))) {
            answer[n] = key;
            ++n;
        }
        if (given || key == KEY_ESC) {
            put(0, PROMPT, 80, "", C_TEXT);
            return given;
        }
    }
}

/* ---- orders ---- */

static unsigned char changed;   /* since the game was saved */
static unsigned char hand;      /* the army that is taken, or NONE */
static unsigned party;          /* of its soldiers, only so many go; 0 is all */

static const char* const reasons[E_MEN + 1] = {
    "", "That sector is not yours", "The land there is not right for it", "It is that already",
    "A town stays a town", "", "Soldiers are raised in a town of yours",
    "A town has to keep some of its people, and an army has some",
    "There are 16 armies already", "There is no way over water", "They have not enough moves left",
    "They cannot leave before they have fought", "An army has 9999 soldiers at most",
    "They are not so many"
};

/* Say why an order was refused. Returns whether it was carried out. */
static unsigned char done(unsigned char no, unsigned cost)
{
    if (no == E_GOLD) {
        sprintf(text, "That costs %u gold, and you do not have it", cost);
        news(text);
    } else {
        news(reasons[no]);
    }
    if (no) {
        return 0;
    }
    changed = 1;
    return 1;
}

static void use_here(unsigned char use)
{
    unsigned cost = use == FARM ? FARMCOST : use == MINE ? MINECOST : town_cost(0);

    if (done(order_use(0, here, use), cost)) {
        draw_spot(here, 1);
        draw_realm();
        draw_sector();
    }
}

static void raise_here(void)
{
    unsigned men, cost;

    if (OWNER(ground[here]) != 1 || USE(ground[here]) != TOWN) {
        done(E_NOTOWN, 0);
        return;
    }
    if (!ask("Raise how many soldiers? ", 1)) {
        return;
    }
    men = atoi(answer);
    cost = realms[0].kind == ORCS ? men : men * MANCOST;
    if (done(order_raise(0, here, men), cost)) {
        draw_spot(here, 1);
        draw_realm();
        draw_sector();
    }
}

static void say_hand(void)
{
    if (hand == NONE) {
        put(0, PROMPT, 80, "", C_TEXT);
        return;
    }
    sprintf(text, "%u soldiers, %d moves left. Arrows move them, s splits, Return lets go",
            party ? party : armies[hand].men, armies[hand].moves);
    put(0, PROMPT, 80, text, C_NEWS);
}

/* Take the army at the cursor. */
static void take_hand(void)
{
    hand = army_at(here, 0);
    party = 0;
    news(hand == NONE ? "No army of yours is here" : "");
    say_hand();
}

static void split_hand(void)
{
    if (hand == NONE) {
        take_hand();
        if (hand == NONE) {
            return;
        }
    }
    if (ask("How many of them go? ", 1)) {
        party = atoi(answer);
        if (party == 0 || party > armies[hand].men) {
            party = 0;
            done(E_MEN, 0);
        }
    }
    say_hand();
}

static void move_hand(unsigned char way)
{
    unsigned char y;

    if (done(order_move(hand, way, party ? party : armies[hand].men), 0)) {
        hand = moved;
        party = 0;
        here = armies[hand].spot;
        spy(here);
        y = here >> 6;
        if (y < top) {
            scroll_to(y);
        } else if (y >= top + ROWS) {
            scroll_to(y - (ROWS - 1));
        }
        y -= top;
        draw_rows(y > 3 ? y - 3 : 0, y < ROWS - 4 ? y + 3 : ROWS - 1);
        draw_spot(here, 1);
        draw_sector();
        if (foe_at(here, 0) != NONE) {
            news("They will fight when the season ends");
            hand = NONE;
        }
    }
    say_hand();
}

/* The next army of the person with moves, or the one before. */
static void next_army(unsigned char step)
{
    static unsigned char last = ARMIES - 1;
    unsigned char n = ARMIES;

    do {
        last = (last + step) & (ARMIES - 1);
        if (armies[last].men && armies[last].moves) {
            news("");
            go_there(armies[last].spot);
            return;
        }
    } while (--n);
    news("No army of yours has moves left");
}

/* ---- the game ---- */

/* These are in other segments. */
static void pass_season(void);
static unsigned char command(void);
static void show_help(void);
static void show_end(unsigned char why);

/* Play until the game is left or over. */
static void play(void)
{
    unsigned char key, way, big;

    for (;;) {
        key = wait_key();
        way = way_of(key);
        if (hand != NONE) {
            if (way != NONE) {
                move_hand(way);
                continue;
            }
            if (key == 's') {
                split_hand();
                continue;
            }
            hand = NONE;
            say_hand();
            if (key == KEY_RET || key == KEY_ESC || key == 'm') {
                continue;
            }
        }
        big = key | 0x20;
        if (way == NONE && key >= 'H' && key <= 'L') {
            way = way_of(big);
            if (way != NONE) {
                move_cursor(way, 8);
                continue;
            }
        }
        if (way != NONE) {
            move_cursor(way, 1);
            continue;
        }
        switch (key) {
        case 'w':
            next_army(1);
            break;
        case 'b':
            next_army(ARMIES - 1);
            break;
        case 'V':
            view = view == VIEWS - 1 ? 0 : view + 1;
            look_up_glyphs();
            draw_map();
            news(view == 0 ? "Land and armies" : view == 1 ? "Uses" : "Owners");
            break;
        case 'F':
            use_here(FARM);
            break;
        case 'M':
            use_here(MINE);
            break;
        case 'T':
            use_here(TOWN);
            break;
        case 'R':
            raise_here();
            break;
        case 'm':
            take_hand();
            break;
        case 's':
            split_hand();
            break;
        case 'E':
            pass_season();
            if (over()) {
                if (over() == O_GONE) {
                    news("Your last town is lost");
                }
                put(0, PROMPT, 80, "Any key", C_TEXT);
                wait_key();
                show_end(over());
                return;
            }
            break;
        case '?':
            show_help();
            draw_page();
            break;
        case ':':
            if (command()) {
                return;
            }
            break;
        }
    }
}

/* ---- the saved game ---- */

#pragma paged

/* The mark changes with what is kept. */
#define SAVED   "RL1"
static const char game_file[] = "/lib/realms/game";
static const char new_file[] = "/lib/realms/new";
static FILE* disk;
#define P_WRITE 0
#define P_READ  1
#define P_CHECK 2               /* read and forget */
static unsigned char passing;
static unsigned char broken;
static unsigned sum;

static void add_up(unsigned char* p, unsigned n)
{
    register unsigned char* q = p;
    register unsigned left = n;
    register unsigned s = sum;

    do {
        s += *q;
        s += s;
        if (s & 0x100) {
            ++s;
        }
        ++q;
    } while (--left);
    sum = s;
}

/* A part of the game to its file, or from it. */
static void part(void* at, unsigned size)
{
    unsigned n;
    char* p = at;

    while (size && !broken) {
        n = size > sizeof(row) ? sizeof(row) : size;
        if (passing == P_WRITE) {
            if (p != (char*)row) {
                memcpy(row, p, n);
            }
            fwrite(row, 1, n, disk);
        } else {
            broken = fread(row, 1, n, disk) != n;
            if (passing == P_READ && p != (char*)row) {
                memcpy(p, row, n);
            }
        }
        add_up((unsigned char*)row, n);
        p += n;
        size -= n;
    }
}

/* Everything that a game is. Returns whether it was all there and right. */
static unsigned char pass_game(char* file, unsigned char how)
{
    char mark[4];
    unsigned at, was;

    disk = fopen(file, how == P_WRITE ? "w" : "r");
    if (!disk) {
        return 0;
    }
    passing = how;
    broken = 0;
    sum = 1;
    strcpy(mark, SAVED);
    if (how == P_WRITE) {
        fwrite(mark, 1, 4, disk);
    } else {
        broken = fread(mark, 1, 4, disk) != 4 || memcmp(mark, SAVED, 4) != 0;
    }
    part(&seed, 2);
    part(&season, 1);
    part(&arrivals, 1);
    part(&here, 2);
    part(&top, 1);
    part(&view, 1);
    part(homes, sizeof(homes));
    part(realms, sizeof(realms));
    part(armies, sizeof(armies));
    part(ground, sizeof(ground));
    for (at = 0; at < KNOWN + SPOTS && !broken; at += sizeof(row)) {
        if (how == P_WRITE) {
            mm_fetch(row, STORE, at, sizeof(row));
        }
        part(row, sizeof(row));
        if (how == P_READ && !broken) {
            mm_stash(row, STORE, at, sizeof(row));
        }
    }
    if (how == P_WRITE) {
        fwrite(&sum, 1, 2, disk);
    } else if (!broken) {
        broken = fread(&was, 1, 2, disk) != 2 || was != sum || fgetc(disk) != EOF;
    }
    fclose(disk);
    return !broken;
}

/* Into another file first, so that the old one stays when this fails. fwrite() does not
 * tell of a full disk, so the file is read again before it takes the other's place. */
static unsigned char save(void)
{
    news("Saving ...");
    if (pass_game(new_file, P_WRITE) && pass_game(new_file, P_CHECK) && rename(new_file, game_file) == 0) {
        changed = 0;
        news("The game is saved");
        return 1;
    }
    remove(new_file);
    news("The game cannot be saved");
    return 0;
}

/* Go on with a saved game, if there is one and the person wants to. */
static unsigned char go_on(void)
{
    unsigned char key;

    disk = fopen(game_file, "r");
    if (!disk) {
        return 0;
    }
    fclose(disk);
    if (!pass_game(game_file, P_CHECK)) {
        news("The saved game cannot be used");
        return 0;
    }
    put(0, PROMPT, 80, "Go on with the saved game? y or n", C_NEWS);
    do {
        key = wait_key();
    } while (key != 'y' && key != 'Y' && key != 'n' && key != 'N');
    put(0, PROMPT, 80, "", C_TEXT);
    return (key == 'y' || key == 'Y') && pass_game(game_file, P_READ);
}

/* ---- the first page, the last one, and help ---- */

static const char* const gifts[4] = {
    "They grow faster in number",
    "Their farms yield more, and forest does not slow them",
    "They get more gold, and hold hills and mountains better",
    "They attack better, and their soldiers cost half"
};

/* Returns a people, or NONE for Esc. */
static unsigned char ask_people(void)
{
    unsigned char i, key;

    k_setcol(C_TITLE);
    k_plot(8, 4);
    k_print("REALMS");
    k_setcol(C_TEXT);
    k_plot(8, 6);
    k_print("Which people do you lead?");
    for (i = 0; i < 4; ++i) {
        sprintf(text, "%c  %s", letters[i], people_names[i]);
        put(10, 8 + 2 * i, 14, text, C_NEWS);
        put(24, 8 + 2 * i, 56, gifts[i], C_TEXT);
    }
    k_plot(8, 18);
    k_print("Esc leaves");
    for (;;) {
        key = wait_key() | 0x20;
        if (key == (KEY_ESC | 0x20)) {
            return NONE;
        }
        for (i = 0; i < 4; ++i) {
            if (key == letters[i]) {
                return i;
            }
        }
    }
}

static const char* const help[] = {
    "h j k l, arrows   move the cursor        H J K L   by eight sectors",
    "w  b              the next army with moves left, the one before",
    "V                 what the map shows: land and armies, uses, owners",
    "",
    "F  M  T           make the sector a farm, a mine, a town",
    "                  50 gold, 100 gold, 500 gold for each town you have",
    "R                 raise soldiers in a town, 2 gold each, 1 for orcs",
    "m                 take the army here; then the keys of the cursor move it",
    "s                 split it: only so many soldiers move",
    "E                 end the season",
    "",
    ":w  :q  :wq  :q!  save, leave, both, leave without saving",
    "",
    "land     ~ water  . plain  % forest  n hills  ^ mountains  # town",
    "uses     f farm   m mine   t town    - none",
    "owners   h humans e elves  d dwarves o orcs  - nobody; their armies H E D O",
    "",
    "An army of 20 takes the land where it ends the season. For a town it needs a",
    "tenth as many soldiers as there are people. All eat, and soldiers want pay.",
    0
};

static void show_help(void)
{
    unsigned char y;

    k_setcol(C_TEXT);
    k_cls();
    for (y = 0; help[y]; ++y) {
        put(2, y + 1, 78, help[y], C_TEXT);
    }
    put(0, PROMPT, 80, "Any key brings the map back", C_NEWS);
    wait_key();
}

/* The realms by their points, and who has won. */
static void show_end(unsigned char why)
{
    unsigned char order[REALMS], i, k, n;

    remove(game_file);
    changed = 0;
    for (i = 0; i < REALMS; ++i) {
        for (k = i; k && points(order[k - 1]) < points(i); --k) {
            order[k] = order[k - 1];
        }
        order[k] = i;
    }
    k_setcol(C_TEXT);
    k_cls();
    put(8, 4, 60, "THE GAME IS OVER", C_TITLE);
    if (why == O_GONE) {
        put(8, 6, 60, "Your realm is gone.", C_TEXT);
    } else if (why == O_ALONE) {
        put(8, 6, 60, "No other realm is left. You have won.", C_TEXT);
    } else {
        n = order[0];
        sprintf(text, "%d seasons are over. The %s have won.", SEASONS, people_names[realms[n].kind]);
        put(8, 6, 60, n ? text : "All seasons are over. You have won.", C_TEXT);
    }
    for (i = 0; i < REALMS; ++i) {
        n = order[i];
        sprintf(text, "%d  %s", i + 1, people_names[realms[n].kind]);
        put(8, 9 + i, 14, text, n ? C_TEXT : C_NEWS);
        if (realms[n].alive) {
            sprintf(text, "%u points, %u sectors, %d towns", points(n), realms[n].sectors, realms[n].towns);
        } else {
            strcpy(text, "gone");
        }
        put(22, 9 + i, 50, text, n ? C_TEXT : C_NEWS);
    }
    put(8, 15, 60, "Any key ends the game", C_TEXT);
    wait_key();
}

/* ---- what a season brought ---- */

static unsigned char told, to_tell;

/* Show text, and wait for a key when more is to come. */
static void tell(void)
{
    news(text);
    ++told;
    if (told < to_tell) {
        sprintf(text, "Any key: %d more", to_tell - told);
        put(0, PROMPT, 80, text, C_TEXT);
        wait_key();
    }
}

static void tell_season(void)
{
    static struct note* n;
    unsigned char i;
    char* who;

    told = 0;
    to_tell = noted + (gained || given) + (revolts != 0) + (realms[0].hunger != 0) + (realms[0].debt != 0);
    for (i = 0; i < noted; ++i) {
        n = &notes[i];
        who = people_names[realms[n->who].kind];
        if (n->kind != N_GONE) {
            go_there(n->spot);
        }
        switch (n->kind) {
        case N_WON:
        case N_LOST:
            sprintf(text, "You have %s a battle against the %s. You lost %u soldiers, they %u",
                    n->kind == N_WON ? "won" : "lost", who, n->lost, n->killed);
            break;
        case N_TOOK:
            sprintf(text, n->who == NONE ? "You have taken a town" : "You have taken a town of the %s", who);
            break;
        case N_FELL:
            sprintf(text, "The %s have taken a town of yours", who);
            break;
        case N_GONE:
            sprintf(text, "The realm of the %s is gone", who);
            break;
        }
        tell();
    }
    if (gained || given) {
        sprintf(text, "You have gained %u sectors and lost %u", gained, given);
        tell();
    }
    if (revolts) {
        sprintf(text, "%u sectors have revolted and are free", revolts);
        tell();
    }
    if (realms[0].hunger) {
        strcpy(text, "There was not enough food. People and soldiers have starved");
        tell();
    }
    if (realms[0].debt) {
        strcpy(text, "There was not enough gold. Soldiers without pay have left");
        tell();
    }
    put(0, PROMPT, 80, "", C_TEXT);
}

#pragma paged

/* ---- a season, and commands ---- */

/* The machine's realms give their orders, and the season ends for all. */
static void pass_season(void)
{
    unsigned char i, n;

    hand = NONE;
    put(0, PROMPT, 80, "", C_TEXT);
    begin_end();
    for (i = 0; i < REALMS - 1; ++i) {
        n = 1 + (i + season) % 3;
        if (realms[n].alive) {
            sprintf(text, "The %s are thinking ...", people_names[realms[n].kind]);
            news(text);
            think(n);
        }
    }
    news("The season ends ...");
    end_season();
    changed = 1;
    spy(NOWHERE);
    draw_map();
    draw_realm();
    draw_sector();
    news("");
    tell_season();
}

/* A command behind a colon. Returns whether the game is left. */
static unsigned char command(void)
{
    if (!ask(":", 0)) {
        return 0;
    }
    if (strcmp(answer, "w") == 0) {
        save();
    } else if (strcmp(answer, "wq") == 0) {
        return save();
    } else if (strcmp(answer, "q!") == 0) {
        return 1;
    } else if (strcmp(answer, "q") == 0) {
        if (!changed) {
            return 1;
        }
        news("The game is not saved. :w saves it, :q! leaves without that");
    } else {
        sprintf(text, "There is no command :%s", answer);
        news(text);
    }
    return 0;
}

#pragma resident

int main(int argc, char* argv[])
{
    unsigned char color, kind;

    if (argc > 1) {
        printf("realms: %s?\nusage: realms\n", argv[1]);
        return 1;
    }
    color = k_getcol();
    k_text();
    k_setcol(C_TEXT);
    k_cls();
    KEYLAT = 0;
    kind = 0;
    if (!go_on()) {
        kind = ask_people();
        if (kind != NONE) {
            RTCSNAP = 0;
            seed = (RTCHOUR * 3607u + RTCMIN * 60u + RTCSEC ^ waited * 257u) | 1;
            put(0, NEWS, 80, "The land rises from the sea ...", C_NEWS);
            new_game(kind);
            here = homes[0];
            top = here >> 6;
            top = top < ROWS / 2 ? 0 : top - ROWS / 2 > DEEP - ROWS ? DEEP - ROWS : top - ROWS / 2;
            view = 0;
        }
    }
    if (kind != NONE) {
        hand = NONE;
        spy(NOWHERE);
        draw_page();
        play();
    }
    k_setcol(color);
    k_cls();
    KEYLAT = 0;
    return 0;
}
