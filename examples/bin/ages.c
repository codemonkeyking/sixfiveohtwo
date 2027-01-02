/* ages - a game of cities and discoveries (ADR 0207).
 *
 *   /$ ages
 *
 * One person leads a people against three that the machine leads, and barbarians. Settlers
 * found cities, which grow by the land around them and build units and buildings.
 * Discoveries lead from archery to the steam engine, and who makes that one first
 * has won. ? shows the keys.
 *
 * ../lib/ages has the rest: land.h the map, rules.h what is possible and what a turn
 * brings, with tables.h, and minds.h what the machine thinks. The file pictures there is
 * made from pictures.asm, and words has a line of text for each discovery, then the help.
 * Here are the screen, the keys and the files. */

#include <stdio.h>
#include <string.h>
#include <sixpage.h>
#include <pics.h>
#include <text.h>
#include "../lib/ages/land.h"
#include "../lib/ages/rules.h"
#include "../lib/ages/minds.h"

/* The picture of the map: 20 by 10 sectors, and five lines of text below. */
#define SEENX   20
#define SEENY   10
#define PANELY  160
#define PAGE    2               /* the bank that is shown */

/* Pictures: seven kinds of land after a black one, what is rich, the cursor, five of
 * worked land and 31 of roads, which only draw.asm names, then the same twelve for each
 * people. */
#define P_RICH   8
#define P_CURSOR 9
#define P_UNITS  45             /* and the kind */
#define P_CITY   56
#define P_GUARD  57
#define P_PEOPLE 12

/* Colors: a row of the palette for the land and one for each people, then those of the
 * text. */
#define C_LAND   0x40
#define C_PAPER  160
#define C_TEXT   161
#define C_TITLE  162
#define C_NEWS   163
#define C_DIM    164

static unsigned here;           /* the cursor */
static unsigned char camx, camy;
static unsigned char hand;      /* the unit that the keys lead, or NONE */
static unsigned char changed;   /* since the game was saved */
static char text[82];

/* ---- what all parts call, so it stays in memory ---- */

#define L_WHAT  0               /* the sector under the cursor, */
#define L_MORE  1               /* and what it gives */
#define L_NEWS  2
#define L_LEARN 3
#define L_KEYS  4

static unsigned char news_shown;        /* the line has a text */

static void news(char* s)
{
    if (*s || news_shown) {
        text_line(L_NEWS, s, C_NEWS);
    }
    news_shown = *s;
}

/* A name at the start of a line. */
static void capital(void)
{
    if (text[0] >= 'a' && text[0] <= 'z') {
        text[0] -= 32;
    }
}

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

/* A line of the file of words, from 1, into text. Returns 0 after the last one. */
static unsigned char words(unsigned char line)
{
    FILE* f = fopen("/lib/ages/words", "r");

    text[0] = 0;
    if (!f) {
        return 0;
    }
    while (line && fgets(text, sizeof(text), f)) {
        --line;
    }
    fclose(f);
    if (line) {
        text[0] = 0;
        return 0;
    }
    text[strlen(text) - 1] = 0;
    return 1;
}

#pragma paged

/* ---- the map ---- */

static unsigned char sight[WIDE];       /* which sectors of the row are in sight */
static unsigned char row_known[SEENX], row_city[SEENX];
/* The pictures of each people: where its units begin, and its city. */
static const unsigned char people_units[PEOPLES + 1] = {
    P_UNITS, P_UNITS + P_PEOPLE, P_UNITS + 2 * P_PEOPLE, P_UNITS + 3 * P_PEOPLE, P_UNITS + 4 * P_PEOPLE
};
static const unsigned char people_city[PEOPLES] = {
    P_CITY, P_CITY + P_PEOPLE, P_CITY + 2 * P_PEOPLE, P_CITY + 3 * P_PEOPLE
};

/* Some sectors of a row of the map. */
#include "../lib/ages/draw.asm"
void draw_row(unsigned char y, unsigned char from, unsigned char n);

static void draw_map(void)
{
    unsigned char i;

    for (i = 0; i < SEENY; ++i) {
        draw_row(camy + i, camx, SEENX);
    }
}

static void draw_spot(unsigned spot)
{
    register unsigned char x = spot & WIDE - 1, y = spot >> 6;

    if ((unsigned char)(x - camx) < SEENX && (unsigned char)(y - camy) < SEENY) {
        draw_row(y, x, 1);
    }
}

/* Move the picture so that the cursor is in it, by as little as possible. What stays
 * is moved at once, and only what comes is drawn. Returns whether it moved. */
static unsigned char follow(void)
{
    register unsigned char x = here & WIDE - 1, y = here >> 6, i;
    unsigned char dx = 0, dy = 0;

    if (x + 1 < camx || x > camx + SEENX || y + 1 < camy || y > camy + SEENY) {
        camx = x < SEENX / 2 ? 0 : x > WIDE - SEENX / 2 ? WIDE - SEENX : x - SEENX / 2;
        camy = y < SEENY / 2 ? 0 : y > DEEP - SEENY / 2 ? DEEP - SEENY : y - SEENY / 2;
        draw_map();
        return 1;
    }
    if (x < camx) {
        --camx;
        dx = 1;
        mm_move(PAGE, 0, 16, PANELY * 320u - 16);
    } else if (x == camx + SEENX) {
        ++camx;
        dx = 2;
        mm_move(PAGE, 16, 0, PANELY * 320u - 16);
    }
    if (y < camy) {
        --camy;
        dy = 1;
        mm_move(PAGE, 0, 16 * 320, (PANELY - 16) * 320u);
    } else if (y == camy + SEENY) {
        ++camy;
        dy = 2;
        mm_move(PAGE, 16 * 320, 0, (PANELY - 16) * 320u);
    }
    if (dx) {
        for (i = 0; i < SEENY; ++i) {
            if (i != (dy == 1 ? 0 : SEENY - 1) || !dy) {        /* that is in the row */
                draw_row(camy + i, dx == 1 ? camx : camx + SEENX - 1, 1);
            }
        }
    }
    if (dy) {
        draw_row(dy == 1 ? camy : camy + SEENY - 1, camx, SEENX);
    }
    return dx | dy;
}

/* ---- the panel ---- */

#define plural(n) ((n) == 1 ? "" : "s")

/* What a unit of the person is busy with, behind its name. */
static char* doing(unsigned char i)
{
    static char what[20];
    unsigned char job = job_of(i);
    char* name = "fields";

    if (job == J_REST) {
        return ": resting";
    }
    if (is_sent(&units[i])) {
        return ": going";
    }
    if (units[i].state & GUARD) {
        return ": on guard";
    }
    if (!job) {
        return "";
    }
    if (job >= J_ROAD - 1) {
        name = "road";
        job -= J_ROAD - 2;
    } else if (TERRAIN(ground[units[i].spot]) >= HILLS) {
        name = "mine";
    }
    sprintf(what, ": %s, %d turn%s", name, job, plural(job));
    return what;
}

/* Its moves, whole ones and thirds, and its health. */
static void tell_state(unsigned char i, unsigned char land)
{
    unsigned char n = units[i].moves / MOVE, part_of = units[i].moves % MOVE;

    strcpy(text, "moves ");
    if (n || !part_of) {
        sprintf(text + 6, "%d ", n);
    }
    if (part_of) {
        sprintf(text + strlen(text), "%d/%d ", part_of, MOVE);
    }
    sprintf(text + strlen(text), " health %d/%d  on %s", units[i].health, HEALTH, terrain_name(land));
}

static char* keys_shown;                /* the last line, or 0 when it has another text */
static unsigned char title_of;          /* the unit in the hand that the first line names, and 1, or 0 */

static void show_sector(void)
{
    static char turn_text[10];
    unsigned char c = known(here), i, k, titled = 0;
    register unsigned char t;
    char* keys = "{w} next unit {T} tree {E} end turn {?} help";

    k = NONE;
    text[0] = 0;
    if (!c) {
        text_line(L_WHAT, "Unknown land", C_TEXT);
        text_line(L_MORE, "", C_TEXT);
    } else {
        i = hand != NONE ? hand : ground[here] & UNIT && in_sight(here) ? find_unit(here, 0, ALL_UNITS) : NONE;
        if (c & CITY) {
            k = find_city(here);
        }
        t = c & 15;
        if (k != NONE && cities[k].owner == PERSON + 1 && hand == NONE) {
            if (cities[k].stale) {
                choose_land(k);
            }
            sprintf(text, "%s, %d citizen%s", city_name(k), cities[k].size, plural(cities[k].size));
            text_line(L_WHAT, text, C_TITLE);
            sprintf(text, "food +%d  work %d  knowledge %d  %s", cities[k].gain_food - cities[k].size * EATS,
                    cities[k].gain_work, cities[k].gain_know, cities[k].making ? item_name(cities[k].making) : "idle");
            if (cities[k].gain_food < cities[k].size * EATS) {
                sprintf(text, "food -%d  work %d  knowledge %d  %s", cities[k].size * EATS - cities[k].gain_food,
                        cities[k].gain_work, cities[k].gain_know,
                        cities[k].making ? item_name(cities[k].making) : "idle");
            }
            keys = "{Return} open the city {w} next unit {E} end";
        } else if (c & CITY && hand == NONE) {
            i = known_city(here);
            if (i >> 5) {
                sprintf(text, "%s, of the %s", k == NONE ? "Ruins" : city_name(k), people_name(i >> 5));
            } else {
                strcpy(text, "Ruins of your city");
            }
            text_line(L_WHAT, text, C_TITLE);
            sprintf(text, "size %d when it was last seen", i & 31);
        } else if (i != NONE) {
            if (hand == NONE || title_of != hand + 1) {
                if (i < UNITS) {
                    sprintf(text, units[i].state & VETERAN ? "Your veteran %s%s" : "Your %s%s", item_name(units[i].kind),
                            doing(i));
                } else {
                    sprintf(text, "%s of the %s", item_name(units[i].kind), people_name(PEOPLE_OF(i)));
                }
                capital();
                text_line(L_WHAT, text, C_TITLE);
                titled = 1;
            }
            tell_state(i, TERRAIN(t));
            if (i < UNITS) {
                keys = units[i].kind == SETTLERS ? "{B} found {O} road {I} improve {G} go {?} help"
                     : units[i].health < HEALTH ? "{m} move {G} go {r} rest {g} guard {w} next"
                                                : "{m} move {G} go {g} guard {s} skip {w} next";
            }
        } else {
            sprintf(text, "%s%s%s%s", terrain_name(TERRAIN(t)), t & RICH ? ", rich" : "",
                    !(c & FIXED) ? "" : TERRAIN(t) >= HILLS ? ", mine" : ", fields", road_at(here) ? ", road" : "");
            capital();
            text_line(L_WHAT, text, C_TITLE);
            use_people(PERSON);
            t = KIND(c);
            sprintf(text, "%d food, %d work, %d knowledge", gives[G_FOOD][t], gives[G_WORK][t], gives[G_KNOW][t]);
        }
        text_line(L_MORE, text, C_TEXT);
    }
    if (hand == NONE || titled) {
        sprintf(turn_text, "Turn %d", turn);
        text_right(L_WHAT, turn_text, C_DIM);
    }
    title_of = hand != NONE ? hand + 1 : 0;
    if (hand != NONE) {
        keys = "Lead it: {h j k l y u b n}  {Esc} lets go";
    }
    if (keys != keys_shown) {
        text_line(L_KEYS, keys, C_DIM);
        keys_shown = keys;
    }
}

static void show_learning(void)
{
    unsigned char d = peoples[PERSON].learning;

    if (d) {
        sprintf(text, "Learning %s, %u/%u", discovery_name(d), peoples[PERSON].knowledge, know_cost(d));
    } else {
        strcpy(text, "Nothing is studied. {T} chooses");
    }
    text_line(L_LEARN, text, C_TEXT);
    sprintf(text, "%u gold", peoples[PERSON].gold);
    text_right(L_LEARN, text, C_TITLE);
}

static void draw_panel(void)
{
    text_panel(PANELY, 5, C_PAPER);
    keys_shown = 0;
    title_of = 0;
    news_shown = 0;
    show_learning();
    show_sector();
}

static void draw_page(void)
{
    draw_map();
    draw_panel();
}

/* ---- keys ---- */

/* The direction of a key, or NONE. */
static unsigned char way_of(unsigned char key)
{
    switch (key) {
    case 'k':
    case KEY_UP:
        return NORTH;
    case 'u':
        return NORTH + 1;
    case 'l':
    case KEY_RIGHT:
        return EAST;
    case 'n':
        return EAST + 1;
    case 'j':
    case KEY_DOWN:
        return SOUTH;
    case 'b':
        return SOUTH + 1;
    case 'h':
    case KEY_LEFT:
        return WEST;
    case 'y':
        return WEST + 1;
    }
    return NONE;
}

static void go_there(unsigned spot)
{
    unsigned was = here;

    if (spot != here) {
        here = spot;
        draw_spot(was);
        follow();
        draw_spot(here);
    }
    show_sector();
}

/* ---- orders ---- */

/* Draw what is in sight from one sector and not from another one: all of it, or only
 * where units are. */
static void draw_beyond(unsigned spot, unsigned other, unsigned char all)
{
    static unsigned at;
    static unsigned char last, x1, x2, y1, y2, start, both;
    register unsigned char x, end, y;

    square(other, 2 + far_sight);
    x1 = left;
    x2 = left + wide;
    y1 = top;
    y2 = bottom;
    square(spot, 2 + far_sight);
    last = bottom < camy + SEENY ? bottom : camy + SEENY - 1;
    start = left > camx ? left : camx;
    end = left + wide < camx + SEENX ? left + wide : camx + SEENX;
    for (y = top > camy ? top : camy; y <= last; ++y) {
        if (y < y1 || y > y2) {
            if (all) {
                draw_row(y, start, end - start);
                continue;
            }
            both = 0;
        } else {
            both = 1;                   /* the row is in both squares */
        }
        at = row_of(y) + start;
        for (x = start; x < end; ++x) {
            if ((!both || x < x1 || x >= x2) && (all || ground[at] & UNIT)) {
                draw_row(y, x, 1);
            }
            ++at;
        }
    }
}

static void take_hand(unsigned char i)
{
    hand = i;
    if (i != NONE) {
        recall(i);
        go_there(units[i].spot);
        draw_spot(here);
    }
}

/* What helps one of the two in a battle, as a line of the panel. */
static void tell_helps(unsigned char line, char* whom, unsigned spot)
{
    strcpy(text, whom);
    if (helpers) {
        sprintf(text + strlen(text), " %d beside them,", helpers);
    }
    if (helps & H_VETERAN) {
        strcat(text, " veterans,");
    }
    if (helps & H_GROUND) {
        sprintf(text + strlen(text), " %s,", terrain_name(TERRAIN(ground[spot])));
    }
    if (helps & H_WALLS) {
        strcat(text, " walls,");
    }
    if (helps & H_SPEARS) {
        strcat(text, " spears,");
    }
    if (!helps && !helpers) {
        strcat(text, " nothing,");
    }
    text[strlen(text) - 1] = 0;
    text_line(line, text, C_TEXT);
}

/* The health of a unit as a bar at the end of a line. */
#define BARX 240
#define POINT 8                 /* as wide as one of health */
static void draw_bar(unsigned char line, unsigned char i)
{
    unsigned char y = PANELY + line * 8 + 1, n, full;

    full = units[i].kind ? units[i].health * POINT : 0;
    for (n = 0; n < 6; ++n, ++y) {
        if (full) {
            mm_fill(PAGE, y * 320u + BARX, full, line == L_WHAT ? C_NEWS : C_TITLE);
        }
        if (full < HEALTH * POINT) {
            mm_fill(PAGE, y * 320u + BARX + full, HEALTH * POINT - full, C_DIM);
        }
    }
}

/* Wait for a fifth of a second, or not at all after a key, which does nothing else. */
static unsigned char hurried;

static void pause(void)
{
    unsigned char n;

    for (n = 12; n && !hurried; --n) {
        k_wait(1);              /* k_frame shows the page, but takes no time */
        k_frame();
        ++waited;
        if (KEYLAT & 0x80) {
            KEYLAT = 0;
            hurried = 1;
        }
    }
}

/* The battle, a round at a time: at most nine, so it takes less than three seconds. */
static void show_battle(void)
{
    unsigned char over_now;

    hurried = 0;
    sprintf(text, "Your %s", item_name(units[fighter].kind));
    text_line(L_WHAT, text, C_TITLE);
    sprintf(text, "%s of the %s", item_name(units[foe].kind), people_name(PEOPLE_OF(foe)));
    capital();
    text_line(L_MORE, text, C_TITLE);
    news("");
    draw_bar(L_WHAT, fighter);
    draw_bar(L_MORE, foe);
    do {
        pause();
        over_now = fight_round();
        draw_bar(L_WHAT, fighter);
        draw_bar(L_MORE, foe);
    } while (!over_now);
    pause();
}

/* What the unit in the hand does when it is told to attack. */
static void attack(unsigned char way)
{
    static const char* const chances[3] = { "likely won", "open", "likely lost" };
    unsigned spot = beside(units[hand].spot, way);
    unsigned char d = defender(spot), kind = units[hand].kind, key, wild = PEOPLE_OF(d) == BARBARIANS;
    unsigned char chance_of = odds(hand, spot);

    title_of = 0;
    news_shown = 1;
    tell_helps(L_WHAT, "For you:", spot);
    helps = foe_helps;
    helpers = 0;
    tell_helps(L_MORE, "For them:", spot);
    sprintf(text, "Attack %s?", item_name(units[d].kind));
    text_line(L_NEWS, text, C_NEWS);
    sprintf(text, "%s, y or n", chances[chance_of]);
    text_right(L_NEWS, text, C_NEWS);
    key = wait_key();
    if (key != 'y' && key != 'Y') {
        news("");
        show_sector();
        return;
    }
    begin_attack(hand, way);
    show_battle();
    changed = 1;
    if (units[hand].kind) {
        sprintf(text, "Your %s have won", item_name(kind));
        if (wild) {
            sprintf(text, "Your %s have won %d gold", item_name(kind), REWARD);
        }
        if (!units[hand].moves) {
            hand = NONE;
        }
    } else {
        sprintf(text, "Your %s have lost", item_name(kind));
        hand = NONE;
    }
    news(text);
    draw_spot(spot);
    draw_spot(here);
    if (wild) {
        show_learning();                /* and the gold */
    }
    show_sector();
}

static void move_hand(unsigned char way)
{
    register struct unit* u = &units[hand];
    unsigned from = here;
    unsigned char error, k, other = NONE;

    k = beside(from, way) == NOWHERE ? NONE : find_city(beside(from, way));
    if (k != NONE && cities[k].owner != PERSON + 1) {
        other = cities[k].owner - 1;
    }
    error = order_move(hand, way);
    if (error == E_FOE) {
        attack(way);
        return;
    }
    if (error) {
        news(reason(error));
        return;
    }
    news("");
    changed = 1;
    here = u->spot;
    look_from(here);
    draw_spot(from);
    if (!follow()) {
        draw_spot(here);
    }
    draw_beyond(here, from, 1);
    draw_beyond(from, here, 0);
    if (other != NONE) {
        k = find_city(here);
        if (k == NONE) {
            news("The city is destroyed");
            draw_map();                 /* roads led to it */
            if (has_fallen(other)) {
                sprintf(text, "The %s are gone", people_name(other));
                news(text);
            }
        } else {
            sprintf(text, "You have taken %s", city_name(k));
            news(text);
        }
    }
    if (!u->moves) {
        hand = NONE;
    }
    show_sector();
}

/* A unit of the person under the cursor that can still move. */
static unsigned char unit_here(void)
{
    unsigned char i;

    for (i = find_unit(here, 0, UNITS); i != NONE && !units[i].moves; i = find_unit(here, i + 1, UNITS)) {
    }
    return i;
}

/* Settlers under the cursor: those in the hand, or those that can still do something. */
static unsigned char settlers_here(unsigned char i)
{
    unsigned char found = NONE;

    if (i != NONE && units[i].kind == SETTLERS) {
        return i;
    }
    for (i = find_unit(here, 0, UNITS); i != NONE; i = find_unit(here, i + 1, UNITS)) {
        if (units[i].kind == SETTLERS && (found == NONE || units[i].moves)) {
            found = i;
        }
    }
    return found;
}

/* A road, or fields or a mine. */
static void work_here(unsigned char i, unsigned char key)
{
    unsigned char error = E_WORKERS;

    i = settlers_here(i);
    if (i != NONE) {
        error = key == 'O' ? order_road(i) : order_improve(i);
    }
    if (error) {
        news(reason(error));
    } else {
        changed = 1;
        news(key == 'O' ? "They make a road" : TERRAIN(ground[here]) >= HILLS ? "They dig a mine" : "They make fields");
    }
    show_sector();
}

/* The unit in the hand rests, or the first one here that is hurt. */
static void rest_here(unsigned char i)
{
    unsigned char error;

    if (i == NONE) {
        for (i = find_unit(here, 0, UNITS); i != NONE && units[i].health >= HEALTH; i = find_unit(here, i + 1, UNITS)) {
        }
    }
    error = i == NONE ? E_HEALTHY : order_rest(i);
    if (error) {
        news(find_unit(here, 0, UNITS) == NONE ? "No unit of yours is here" : reason(error));
    } else {
        changed = 1;
        news("It rests until it is healthy");
    }
    show_sector();
}

/* Ask for a place, and send the unit in the hand there, or one that is here. */
static void send(unsigned char i)
{
    unsigned char key, way, why;
    unsigned spot;

    if (i == NONE) {
        i = unit_here();
    }
    if (i == NONE) {
        news("No unit here can move");
        show_sector();
        return;
    }
    show_sector();
    news("Where to? {Return} sends it, {Esc} not");
    do {
        key = wait_key();
        way = way_of(key);
        if (way != NONE) {
            spot = beside(here, way);
            if (spot != NOWHERE) {
                go_there(spot);
            }
        }
    } while (key != KEY_RET && key != KEY_ESC);
    news("");
    if (key == KEY_RET) {
        why = order_go(i, here);
        news(why ? reason(why) : "It is on its way");
        changed = 1;
    }
    go_there(units[i].spot);
    if (key == KEY_RET) {
        draw_map();                     /* it has seen land on its way */
    }
}

static void found_here(void)
{
    unsigned char i, error = E_SETTLERS;

    i = settlers_here(NONE);
    if (i != NONE) {
        error = order_found(i);
    }
    if (error) {
        news(reason(error));
        return;
    }
    changed = 1;
    i = find_city(here);
    choose_land(i);
    look_from(here);
    draw_map();                         /* roads beside it lead to it now */
    sprintf(text, "%s is founded", city_name(i));
    news(text);
    show_sector();
}

/* A line that is typed after a colon. Returns 0 for Esc. */
static char answer[8];

static unsigned char ask(void)
{
    unsigned char n = 0, key;

    news_shown = 1;
    for (;;) {
        answer[n] = 0;
        sprintf(text, ":%s_", answer);
        text_line(L_NEWS, text, C_TEXT);
        key = wait_key();
        if (key == KEY_RET) {
            news("");
            return 1;
        }
        if (key == KEY_ESC) {
            news("");
            return 0;
        }
        if (key == KEY_LEFT || key == KEY_DEL) {
            if (n) {
                --n;
            }
        } else if (key >= ' ' && n < sizeof(answer) - 1) {
            answer[n++] = key;
        }
    }
}

/* ---- the game ---- */

/* These are in other segments. */
static void pass_turn(void);
static unsigned char command(void);
static void show_help(void);
static void show_end(unsigned char why);
static void open_city(unsigned char k);
static void open_tree(void);

/* Play until the game is left or over. */
static void play(void)
{
    static unsigned char last = UNITS - 1;
    unsigned char key, way, i;
    unsigned spot;

    for (;;) {
        key = wait_key();
        way = way_of(key);
        if (way != NONE) {
            if (hand != NONE) {
                move_hand(way);
            } else {
                spot = beside(here, way);
                if (spot != NOWHERE) {
                    go_there(spot);
                }
            }
            continue;
        }
        i = hand;
        hand = NONE;
        switch (key) {
        case 'm':
            if (i == NONE) {
                i = unit_here();
                if (i == NONE) {
                    news("No unit here can move");
                } else {
                    take_hand(i);
                }
            } else {
                show_sector();
            }
            break;
        case 'w':
            i = next_unit(last);
            if (i == NONE) {
                news("No unit waits for orders");
                show_sector();
            } else {
                last = i;
                news("");
                take_hand(i);
            }
            break;
        case 's':
        case 'g':
            if (i == NONE) {
                i = unit_here();
            }
            if (i == NONE) {
                news("No unit here waits for orders");
            } else {
                recall(i);
                units[i].state |= key == 's' ? SKIP : GUARD;
                changed = 1;
                news(key == 's' ? "It waits for the next turn" : "It guards until somebody comes");
            }
            show_sector();
            break;
        case 'r':
            rest_here(i);
            break;
        case 'G':
            send(i);
            break;
        case 'O':
        case 'I':
            work_here(i, key);
            break;
        case 'B':
            found_here();
            break;
        case KEY_RET:
            i = known(here) & CITY ? find_city(here) : NONE;
            if (i != NONE && cities[i].owner == PERSON + 1) {
                open_city(i);
                draw_page();
            } else {
                show_sector();
            }
            break;
        case 'T':
            open_tree();
            draw_page();
            break;
        case 'E':
            pass_turn();
            i = over();
            if (i) {
                show_end(i);
                return;
            }
            break;
        case '?':
            show_help();
            draw_page();
            break;
        case ':':
            show_sector();
            if (command()) {
                return;
            }
            break;
        default:
            show_sector();
        }
    }
}

/* ---- the screen ---- */

#pragma paged

static const unsigned char colors[32][3] = {
    { 0, 0, 0 }, { 0, 0, 0 }, { 24, 60, 130 }, { 70, 120, 190 }, { 84, 150, 60 }, { 62, 120, 48 },
    { 130, 190, 90 }, { 196, 180, 96 }, { 160, 144, 70 }, { 226, 204, 140 }, { 244, 228, 176 }, { 20, 70, 36 },
    { 40, 104, 50 }, { 112, 76, 44 }, { 140, 140, 146 }, { 255, 255, 255 },
    { 0, 0, 0 }, { 0, 0, 0 }, { 236, 188, 150 }, { 0, 0, 0 }, { 0, 0, 0 }, { 200, 208, 220 },
    { 130, 88, 48 }, { 240, 236, 224 }, { 150, 100, 60 }, { 104, 66, 40 }, { 0, 0, 0 }, { 0, 0, 0 },
    { 0, 0, 0 }, { 176, 82, 50 }, { 0, 0, 0 }, { 0, 0, 0 }
};
static const unsigned char text_colors[5][3] = {
    { 18, 22, 34 }, { 232, 232, 220 }, { 250, 206, 90 }, { 130, 214, 150 }, { 150, 158, 178 }
};
/* Each people: its color, the same in the shade, and which parts of its mark are
 * bright: 1 the corners, 2 the edges, 4 the middle and 8 the frame. */
static const unsigned char people_colors[PEOPLES + 1][7] = {
    { 60, 110, 230, 34, 66, 160, 7 }, { 220, 60, 40, 140, 30, 24, 8 }, { 240, 200, 40, 164, 124, 16, 5 },
    { 176, 84, 214, 104, 44, 134, 6 }, { 96, 96, 84, 54, 54, 46, 4 }
};
static const char picture_file[] = "/lib/ages/pictures";
static FILE* disk;
static unsigned char shell_color;

static void set_color(unsigned char slot, const unsigned char* rgb)
{
    static unsigned char rgba[4];

    memcpy(rgba, rgb, 3);
    rgba[3] = 255;
    k_setpal(slot, rgba);
}

static void set_colors(void)
{
    static const unsigned char parts[4] = { 10, 11, 15, 14 };
    static const unsigned char shade[2][3] = { { 24, 20, 30 }, { 255, 250, 236 } };
    unsigned char i, who, row;

    for (i = 0; i < 32; ++i) {
        set_color(C_LAND + i, colors[i]);
    }
    for (who = 0; who <= PEOPLES; ++who) {
        row = C_LAND + 0x10 + (who << 4);
        for (i = 0; i < 16; ++i) {
            set_color(row + i, colors[16 + i]);
        }
        set_color(row + 3, people_colors[who]);
        set_color(row + 4, people_colors[who] + 3);
        for (i = 0; i < 4; ++i) {
            set_color(row + parts[i], shade[(people_colors[who][6] >> i & 1)]);
        }
    }
    for (i = 0; i < 5; ++i) {
        set_color(C_PAPER + i, text_colors[i]);
    }
}

/* Read the pictures, and show an empty page. Returns 0 when they are not there. */
static unsigned char open_screen(void)
{
    static unsigned char packed[128];
    unsigned char i, who, good = 1;

    if (!load_names()) {
        puts("ages: cannot read /lib/ages/names");
        return 0;
    }
    disk = fopen(picture_file, "r");
    if (disk) {
        good = fread(packed, 1, 2, disk) == 2;
        for (i = 0; i <= P_GUARD && good; ++i) {
            good = fread(packed, 1, sizeof(packed), disk) == sizeof(packed);
            if (i <= P_UNITS) {
                pic_load(i, packed, C_LAND);
                continue;
            }
            for (who = 0; who <= PEOPLES; ++who) {
                pic_load(i + who * P_PEOPLE, packed, C_LAND + 0x10 + (who << 4));
            }
        }
        fclose(disk);
    }
    if (!disk || !good) {
        printf("ages: cannot read %s\n", picture_file);
        return 0;
    }
    shell_color = k_getcol();
    set_colors();
    text_load();
    text_keys(C_TITLE);
    k_graph();
    text_panel(0, 25, C_PAPER);
    KEYLAT = 0;
    return 1;
}

static void close_screen(void)
{
    k_text();
    k_setcol(shell_color);
    k_cls();
    KEYLAT = 0;
}

/* The first look at a game, new or saved. */
static void begin_page(void)
{
    unsigned char i, x, y;

    hand = NONE;
    here = homes[PERSON];
    for (i = 0; i < CITIES; ++i) {
        if (cities[i].owner == PERSON + 1 && cities[i].stale) {
            choose_land(i);
        }
    }
    x = here & WIDE - 1;
    y = here >> 6;
    camx = x < SEENX / 2 ? 0 : x > WIDE - SEENX / 2 ? WIDE - SEENX : x - SEENX / 2;
    camy = y < SEENY / 2 ? 0 : y > DEEP - SEENY / 2 ? DEEP - SEENY : y - SEENY / 2;
    draw_page();
}

/* ---- the saved game ---- */

/* The mark changes with what is kept. */
#define SAVED   "AG3"
static const char game_file[] = "/lib/ages/game";
static const char new_file[] = "/lib/ages/new";
#define P_WRITE 0
#define P_READ  1
#define P_CHECK 2               /* read and forget */
static unsigned char passing;
static unsigned char broken;
static unsigned sum;
#define BLOCK   512
#define block   ((char*)tally)  /* which only a new map needs */

static void add_up(unsigned n)
{
    register unsigned char* q = (unsigned char*)block;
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

/* What is in the block to the file, or from it. */
static void pass_block(unsigned n)
{
    if (broken) {
        return;
    }
    if (passing == P_WRITE) {
        fwrite(block, 1, n, disk);
    } else if (fread(block, 1, n, disk) != n) {
        broken = 1;
        return;
    }
    add_up(n);
}

/* A part of the game to its file, or from it. */
static void part(void* at, unsigned size)
{
    unsigned n;
    char* p = at;

    while (size) {
        n = size > BLOCK ? BLOCK : size;
        if (passing == P_WRITE) {
            memcpy(block, p, n);
        }
        pass_block(n);
        if (passing == P_READ && !broken) {
            memcpy(p, block, n);
        }
        p += n;
        size -= n;
    }
}

static void plane(unsigned at)
{
    unsigned char i;

    for (i = 0; i < SPOTS / BLOCK; ++i) {
        if (passing == P_WRITE) {
            mm_fetch(block, STORE, at, BLOCK);
        }
        pass_block(BLOCK);
        if (passing == P_READ && !broken) {
            mm_stash(block, STORE, at, BLOCK);
        }
        at += BLOCK;
    }
}

/* Everything that a game is. Returns whether it was all there and right. */
static unsigned char pass_game(char* file, unsigned char how)
{
    char mark[4];
    unsigned was;

    disk = fopen(file, how == P_WRITE ? "w" : "r");
    if (!disk) {
        return 0;
    }
    passing = how;
    broken = 0;
    sum = 1;
    if (how == P_WRITE) {
        strcpy(mark, SAVED);
        fwrite(mark, 1, 4, disk);
    } else {
        broken = fread(mark, 1, 4, disk) != 4 || memcmp(mark, SAVED, 4) != 0;
    }
    part(&seed, 2);
    part(&turn, 1);
    part(&far_sight, 1);
    part(homes, sizeof(homes));
    part(peoples, sizeof(peoples));
    part(has, sizeof(has));
    part(units, sizeof(units));
    part(cities, sizeof(cities));
    part(ground, sizeof(ground));
    part(roads, sizeof(roads));
    plane(KNOWN);
    plane(KCITIES);
    plane(WORTH);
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

/* Go on with a saved game, if there is one and the person wants to. Returns 2 when
 * there is one that cannot be used. */
static unsigned char go_on(void)
{
    unsigned char key;

    disk = fopen(game_file, "r");
    if (!disk) {
        return 0;
    }
    fclose(disk);
    text_panel(PANELY, 5, C_PAPER);
    if (!pass_game(game_file, P_CHECK)) {
        return 2;
    }
    text_line(L_KEYS, "Go on with the saved game? {y} or {n}", C_TEXT);
    do {
        key = wait_key() | 0x20;
    } while (key != 'y' && key != 'n');
    text_line(L_KEYS, "", C_TEXT);
    if (key == 'n' || !pass_game(game_file, P_READ)) {
        return 0;
    }
    for (key = 0; key < PEOPLES; ++key) {
        count_yields(key);
    }
    return 1;
}

/* A command behind a colon. Returns whether the game is left. */
static unsigned char command(void)
{
    if (!ask()) {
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
        news("It is not saved. :w saves, :q! leaves");
    } else {
        sprintf(text, "There is no command :%s", answer);
        news(text);
    }
    return 0;
}

#pragma paged

/* ---- pages of text ---- */

/* A text over as many lines as it needs. Returns the line after them. */
static unsigned char wrap(unsigned char line, char* s, unsigned char color)
{
    static char part_of[41];
    unsigned char n;

    while (*s) {
        n = strlen(s);
        if (n > 39) {
            for (n = 39; s[n] != ' '; --n) {
            }
        }
        memcpy(part_of, s, n);
        part_of[n] = 0;
        text_line(line++, part_of, color);
        s += n;
        if (*s) {
            ++s;
        }
    }
    return line;
}

static void show_help(void)
{
    unsigned char y;

    text_panel(0, 25, C_PAPER);
    for (y = 1; words(DISCOVERIES + y); ++y) {
        text_line(y, text, C_TEXT);
    }
    text_line(24, "Any key brings the map back", C_DIM);
    wait_key();
}

/* What a city does, builds and could build. */
static void open_city(unsigned char k)
{
    static const char* const aims[4] = { "balance", "food", "work", "knowledge" };
    register struct city* c = &cities[k];
    unsigned char i, key, item, y;
    unsigned left_over;

    text_panel(0, 25, C_PAPER);
    for (;;) {
        text_line(0, city_name(k), C_TITLE);
        sprintf(text, "%d citizen%s", c->size, plural(c->size));
        text_right(0, text, C_TITLE);
        sprintf(text, "Food       %d, eats %d, store %u of %d", c->gain_food, c->size * EATS, c->food,
                full_store(c->size));
        text_line(1, text, C_TEXT);
        sprintf(text, "Work       %d, store %u", c->gain_work, c->work);
        text_line(2, text, C_TEXT);
        sprintf(text, "Knowledge  %d", c->gain_know);
        text_line(3, text, C_TEXT);
        sprintf(text, "Its aim is %s", aims[c->aim]);
        text_line(4, text, C_NEWS);
        item = c->making;
        if (item) {
            left_over = c->work < item_cost[item] ? item_cost[item] - c->work : 0;
            i = left_over ? (left_over + c->gain_work - 1) / c->gain_work : 1;
            sprintf(text, "It builds %s, %d turn%s", item_name(item), i, plural(i));
        } else {
            strcpy(text, "It builds nothing");
        }
        text_line(6, text, C_NEWS);
        y = 8;
        for (i = 1; i <= LAST_ITEM; ++i) {
            if (can_make(k, i)) {
                if (i < FIRST_BUILDING) {
                    sprintf(text, "{%c}  %s", 'a' - 1 + i, item_name(i));
                    text_line(y, text, C_TEXT);
                    sprintf(text, "%d work  %d:%d", item_cost[i], attacks[i], defends[i]);
                } else {
                    sprintf(text, "{%c}  %s", 'a' - 1 + i, item_name(i));
                    text_line(y, text, C_TEXT);
                    sprintf(text, "%d work     ", item_cost[i]);
                }
                text_right(y, text, C_DIM);
                ++y;
            }
        }
        strcpy(text, c->built ? "It has" : "");
        for (i = FIRST_BUILDING; i <= LAST_ITEM; ++i) {
            if (has_building(k, i)) {
                strcat(text, " ");
                strcat(text, item_name(i));
            }
        }
        text_line(23, text, C_TEXT);
        text_line(24, "Aim: {B}alance {F}ood {W}ork {K}now   {Esc} back", C_DIM);
        for (;;) {
            key = wait_key();
            if (key == KEY_ESC || key == KEY_RET) {
                return;
            }
            i = key == 'B' ? AIM_BALANCE : key == 'F' ? AIM_FOOD : key == 'W' ? AIM_WORK : key == 'K' ? AIM_KNOW : NONE;
            if (i != NONE) {
                c->aim = i;
                choose_land(k);
                break;
            }
            i = key - ('a' - 1);
            if (i && i <= LAST_ITEM && can_make(k, i)) {
                c->making = i;
                break;
            }
        }
        changed = 1;
    }
}

/* What a discovery gives, in text. */
static void say_gift(unsigned char d)
{
    unsigned char i;

    if (extra_of[d]) {
        strcpy(text, extra_name(extra_of[d]));
        return;
    }
    for (i = 1; item_needs[i] != d; ++i) {
    }
    sprintf(text, i < FIRST_BUILDING ? "Cities can build %s" : "Cities can have: %s", item_name(i));
}

/* What settlers can do with it, or 0. */
static unsigned char work_of(unsigned char d)
{
    return d == WHEEL ? X_ROADS : d == FARMING ? X_FIELDS : d == MASONRY ? X_MINES : 0;
}

static void tree_line(unsigned char d, unsigned char at)
{
    unsigned char is = has[PERSON][d], can = possible(PERSON, d);

    sprintf(text, "%c %c %s", d == at ? '>' : ' ', is ? '*' : can ? '+' : ' ', discovery_name(d));
    text_line(d, text, d == at ? C_TITLE : is ? C_NEWS : can ? C_TEXT : C_DIM);
    if (d == peoples[PERSON].learning) {
        sprintf(text, "%u of %u", peoples[PERSON].knowledge, know_cost(d));
    } else if (is) {
        strcpy(text, "discovered");
    } else {
        sprintf(text, "%u", know_cost(d));
    }
    text_right(d, text, C_DIM);
}

/* All discoveries. One that is possible can be chosen. */
static void open_tree(void)
{
    unsigned char d, i, n, key, was;

    text_panel(0, 25, C_PAPER);
    text_line(0, "Discoveries: * made, + possible", C_TITLE);
    text_right(0, "{j k}", C_DIM);
    d = peoples[PERSON].learning;
    for (i = 1; !d && i <= DISCOVERIES; ++i) {
        if (possible(PERSON, i)) {
            d = i;
        }
    }
    if (!d) {
        d = 1;
    }
    for (i = 1; i <= DISCOVERIES; ++i) {
        tree_line(i, d);
    }
    for (;;) {
        strcpy(text, discovery_name(d));
        capital();
        strcat(text, needs[d][0] ? " needs " : " needs nothing");
        for (n = 0; n < 3 && needs[d][n]; ++n) {
            if (n) {
                strcat(text, ", ");
            }
            strcat(text, discovery_name(needs[d][n]));
        }
        text_line(23, "", C_TEXT);
        i = wrap(21, text, C_TEXT);
        say_gift(d);
        text_line(i, text, C_TEXT);
        if (work_of(d)) {
            text_line(i + 1, extra_name(work_of(d)), C_TEXT);
        }
        text_line(24, "{Return} studies it   {Esc} back to the map", C_DIM);
        key = wait_key();
        was = d;
        if (key == KEY_ESC || key == 'T') {
            return;
        }
        if (key == KEY_RET && possible(PERSON, d)) {
            peoples[PERSON].learning = d;
            changed = 1;
            return;
        }
        if ((key == 'j' || key == KEY_DOWN) && d < DISCOVERIES) {
            ++d;
        } else if ((key == 'k' || key == KEY_UP) && d > 1) {
            --d;
        }
        if (d != was) {
            tree_line(was, d);
            tree_line(d, d);
        }
    }
}

/* Who has won, and how. */
static void show_end(unsigned char why)
{
    unsigned char who;

    who = winner;
    remove(game_file);
    changed = 0;
    text_panel(0, 25, C_PAPER);
    text_line(3, "THE GAME IS OVER", C_TITLE);
    sprintf(text, "The %s have won.", people_name(who));
    text_line(6, who == PERSON ? "You have won." : text, C_NEWS);
    if (why == O_GONE) {
        strcpy(text, who == PERSON ? "No other people has a city left." : "You have no city left.");
    } else if (why == O_STEAM) {
        sprintf(text, "%s made the steam engine.", who == PERSON ? "You have" : "They have");
    } else {
        sprintf(text, "%d turns are over, and points decide.", TURNS);
    }
    text_line(8, text, C_TEXT);
    for (who = 0; who < PEOPLES; ++who) {
        sprintf(text, "%s", who == PERSON ? "You" : people_name(who));
        text_line(10 + who, text, C_TEXT);
        sprintf(text, "%u points, %d discoveries", points(who), peoples[who].known);
        text_right(10 + who, text, C_TEXT);
    }
    if (why == O_STEAM) {
        words(STEAM);
        wrap(16, text, C_DIM);
    }
    text_line(24, "Any key ends the game", C_DIM);
    wait_key();
}

/* ---- the turn ---- */

/* Look at a city that something is told of. */
static void look_at_city(unsigned char name)
{
    unsigned char k;

    for (k = 0; k < CITIES && !(cities[k].owner && cities[k].name == name); ++k) {
    }
    if (k < CITIES && known(cities[k].spot)) {
        go_there(cities[k].spot);
    }
}

static void tell_turn(void)
{
    register struct note* n;
    unsigned char i, found = 0;
    char* name;
    char* town;

    for (i = 0; i < noted; ++i) {
        n = &notes[i];
        name = item_name(n->what);
        town = town_name(n->name);
        switch (n->kind) {
        case N_BUILT:
            look_at_city(n->name);
            sprintf(text, "%s has built %s", town, name);
            break;
        case N_HUNGER:
            look_at_city(n->name);
            sprintf(text, "%s is hungry", town);
            break;
        case N_DISBANDED:
            sprintf(text, "Nobody can pay the %s. They leave", name);
            break;
        case N_LOST:
            sprintf(text, "Your %s were attacked and lost", name);
            break;
        case N_HELD:
            sprintf(text, "Your %s were attacked and won", name);
            break;
        case N_TAKEN:
            look_at_city(n->name);
            sprintf(text, "The %s have taken %s", people_name(n->what), town);
            break;
        case N_RAZED:
            sprintf(text, "%s is destroyed by %s", town, people_name(n->what));
            break;
        case N_PLUNDER:
            look_at_city(n->name);
            sprintf(text, "Barbarians have plundered %s", town);
            break;
        case N_GONE:
            sprintf(text, "The %s are gone", people_name(n->what));
            break;
        case N_REWARD:
            sprintf(text, "Your %s have won %d gold", name, REWARD);
            break;
        case N_HALT:
            town = reason(n->name);
            town[0] |= 32;
            sprintf(text, "Your %s: %s", name, town);
            break;
        case N_FOUND:
            found = n->what;
            sprintf(text, "You have discovered %s", discovery_name(found));
            text_line(L_WHAT, text, C_TITLE);
            text_line(L_NEWS, "", C_TEXT);
            words(found);
            wrap(L_MORE, text, C_TEXT);
            news_shown = 1;
            break;
        }
        if (n->kind != N_FOUND) {
            news(text);
        }
        sprintf(text, "Any key: %d more", noted - i - 1);
        keys_shown = 0;
        text_line(L_KEYS, i + 1 < noted ? text : "Any key goes on", C_DIM);
        wait_key();
    }
    news("");
    if (found && over() == 0) {
        open_tree();
    }
}

/* The other peoples give their orders, and the turn ends for all. */
static void pass_turn(void)
{
    unsigned char i;

    noted = 0;
    text_line(L_KEYS, "", C_DIM);
    keys_shown = 0;
    for (i = RIVAL; i < PEOPLES; ++i) {
        if (!peoples[i].gone) {
            sprintf(text, "The %s are thinking ...", people_name(i));
            news(text);
            think(i);
        }
    }
    raid();
    finish_turn();
    changed = 1;
    look_around();
    for (i = 0; i < CITIES; ++i) {
        if (cities[i].owner == PERSON + 1 && cities[i].stale) {
            choose_land(i);
        }
    }
    draw_page();
    if (noted) {
        tell_turn();
        if (over() == 0) {
            draw_page();
        }
    }
}

#pragma resident

int main(int argc, char* argv[])
{
    unsigned char how;

    if (argc > 1) {
        printf("ages: %s?\nusage: ages\n", argv[1]);
        return 1;
    }
    if (!open_screen()) {
        return 1;
    }
    how = go_on();
    if (how != 1) {
        text_panel(PANELY, 5, C_PAPER);
        text_line(L_LEARN, "The land rises from the sea ...", C_TITLE);
        RTCSNAP = 0;
        seed = (RTCHOUR * 3607u + RTCMIN * 60u + RTCSEC ^ waited * 257u) | 1;
        begin_game();
    }
    begin_page();
    if (how == 2) {
        news("The saved game cannot be used");
    }
    play();
    close_screen();
    return 0;
}
