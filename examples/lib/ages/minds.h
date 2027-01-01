/* minds.h: how the machine leads a people. It knows the whole map, which a person
 * does not, but it gives its orders through rules.h like a person, and pays the same.
 *
 * A mind chooses what to discover, tells its cities what to build, sends settlers to
 * good land nearby, and leads its soldiers: home when a city is in danger, else to
 * the nearest city of the other people once there are enough of them. */

#define REACH   8               /* sectors that settlers look around */
#define DANGER  4               /* a soldier so near to a city is one */
#define WORTHY  28              /* the least that land has to be worth */
#define ARMY    4               /* soldiers that begin a war */

#pragma paged

/* What survey() finds. */
static unsigned char foe_count;
static unsigned foe_spots[UNITS];       /* soldiers of the other people */
static unsigned char my_settlers;
static unsigned char free_soldiers;     /* those that no city needs */
static unsigned target;                 /* the city to attack, or NOWHERE */
static unsigned my_work;                /* of all cities in a turn */
static unsigned char alarm;             /* some city is in danger */

/* The nearest soldier of the other people, up to so far, or 255. */
unsigned char foe_near(unsigned spot, unsigned char far);       /* way.asm */

/* Soldiers of a people in a sector. */
static unsigned char soldiers_at(unsigned spot, unsigned char who)
{
    unsigned char i, n = 0;

    if (!(ground[spot] & UNIT)) {
        return 0;
    }
    for (i = unit_at(spot, who); i != NONE; i = find_unit(spot, i + 1, FIRST(who) + UNITS)) {
        n += units[i].kind != SETTLERS;
    }
    return n;
}

#define wanted_at(spot) (foe_near((spot), DANGER) != NONE ? 2 : 1)

static void survey(unsigned char who)
{
    register struct unit* u;
    register struct city* c;
    unsigned char k, i, soldiers = 0, needed = 0, d, near = 255;
    unsigned capital = NOWHERE;

    foe_count = 0;
    my_settlers = 0;
    my_work = 0;
    alarm = 0;
    target = NOWHERE;
    u = units;
    for (i = 0; i < 2 * UNITS; ++i, ++u) {
        if (!u->kind) {
            continue;
        }
        if (PEOPLE_OF(i) != who) {
            if (attacks[u->kind]) {
                foe_spots[foe_count++] = u->spot;
            }
        } else if (u->kind == SETTLERS) {
            ++my_settlers;
        } else {
            ++soldiers;
        }
    }
    c = cities;
    for (k = 0; k < CITIES; ++k, ++c) {
        if (c->owner == who + 1) {
            if (capital == NOWHERE) {
                capital = c->spot;
            }
            my_work += c->gain_work;
            ++needed;
            if (foe_near(c->spot, DANGER) != NONE) {
                ++needed;
                alarm = 1;
            }
        }
    }
    free_soldiers = soldiers > needed ? soldiers - needed : 0;
    if (capital == NOWHERE) {
        return;
    }
    c = cities;
    for (k = 0; k < CITIES; ++k, ++c) {
        if (c->owner == 2 - who) {
            d = apart(c->spot, capital);
            if (d < near) {
                near = d;
                target = c->spot;
            }
        }
    }
}

/* The first in this order that is possible. Now and then it takes the second, so
 * that no two games are the same. In danger, what helps to defend comes first. */
static void choose_learning(unsigned char who)
{
    static const unsigned char order[DISCOVERIES + 3] = {
        BRONZE, ARCHERY, MASONRY,       /* in danger */
        FARMING, POTTERY, WRITING, HERDING, BRONZE, ARCHERY, IRON, MASONRY, GEOMETRY, SAILS, WHEEL, WATERMILL,
        AQUEDUCTS, PAPER, PRINTING, STIRRUP, COMPASS, GUNPOWDER, LENSES, STEAM
    };
    unsigned char i = alarm ? 0 : 3, found = 0;

    if (peoples[who].learning) {
        return;
    }
    for (; i < DISCOVERIES + 3; ++i) {
        if (possible(who, order[i])) {
            found = order[i];
            if (alarm || chance(4)) {
                break;
            }
        }
    }
    peoples[who].learning = found;
}

/* The best land for a city within reach, or NOWHERE. */
static unsigned char site_worth;

static unsigned find_site(unsigned spot)
{
    static unsigned char line[WIDE];
    register unsigned char* p;
    register unsigned char n, best = WORTHY - 1, d;
    unsigned char y, dx;
    unsigned at, found = NOWHERE;

    square(spot, REACH);
    for (y = top; y <= bottom; ++y) {
        at = ((unsigned)y << 6) + left;
        mm_fetch(line, STORE, WORTH + at, wide);
        p = line;
        for (n = wide; n; --n, ++p) {
            if (*p > best) {
                dx = left + (p - line);
                d = apart(((unsigned)y << 6) + dx, spot) << 2;
                if (*p > d && *p - d > best) {
                    best = *p - d;
                    found = ((unsigned)y << 6) + dx;
                }
            }
        }
    }
    site_worth = best;
    return found;
}

/* What of these can be built and is the best by a table. */
static unsigned char best_unit(unsigned char k, const unsigned char* by)
{
    unsigned char i, best = WARRIORS;

    for (i = ARCHERS; i < FIRST_BUILDING; ++i) {
        if (by[i] > by[best] && can_make(k, i)) {
            best = i;
        }
    }
    return best;
}

/* Changing a plan costs nothing, so every city makes a new one in each turn. */
static void plan_city(unsigned char k)
{
    static const unsigned char order[5] = { GRANARY, AQUEDUCT, LIBRARY, MILL, WALLS };
    static const unsigned char from[5] = { 1, 7, 2, 4, 3 };     /* the size that it is worth it for */
    register struct city* c = &cities[k];
    unsigned char who = c->owner - 1, i, there = soldiers_at(c->spot, who);

    c->aim = c->size < 5 ? AIM_BALANCE : k & 1 ? AIM_KNOW : AIM_BALANCE;
    if (c->aim != AIM_BALANCE && c->gain_food <= c->size * EATS) {
        c->aim = AIM_BALANCE;
        c->stale = 1;
    }
    if (there < wanted_at(c->spot) && peoples[who].units < UNITS) {
        c->making = best_unit(k, defends);
        return;
    }
    if (c->size > 1 && peoples[who].cities + my_settlers < 16 && my_settlers < 2 + (peoples[who].cities >> 2)
        && peoples[who].units < UNITS && find_site(c->spot) != NOWHERE) {
        c->making = SETTLERS;
        return;
    }
    if (peoples[who].units < peoples[who].cities * FREE_UNITS && (k + turn & 3) == 0) {
        c->making = best_unit(k, attacks);      /* one that costs nothing */
        return;
    }
    for (i = 0; i < 5; ++i) {
        if (c->size >= from[i] && can_make(k, order[i])) {
            c->making = order[i];
            return;
        }
    }
    if (peoples[who].units < UNITS - 2 && upkeep(who) < my_work >> 2) {
        c->making = best_unit(k, attacks);
        return;
    }
    c->making = 0;
}

/* ---- moves ---- */

#include "way.asm"
unsigned way_to(unsigned spot, unsigned goal);

static const signed char way_x[8] = { 0, 1, 1, 1, 0, -1, -1, -1 };
static const signed char way_y[8] = { -1, -1, 0, 1, 1, 1, 0, -1 };

/* A step to the neighbor that is nearest to a goal. When none is nearer than where
 * it stands, it takes the shortest way around, and keeps to it. That takes longer to
 * find, so it is not the rule. Returns 0 when it cannot go. */
static unsigned char step_to(unsigned char i, unsigned goal)
{
    register struct unit* u = &units[i];
    register unsigned char dx, dy, d;
    unsigned char way, best, best_way = NONE, c, who = PEOPLE_OF(i);
    unsigned char x = u->spot & WIDE - 1, y = u->spot >> 6, gx = goal & WIDE - 1, gy = goal >> 6;
    unsigned at;

    if (!(u->state & AROUND)) {
        best = apart(u->spot, goal) * 3;
        for (way = 0; way < 8; ++way) {
            dx = x + way_x[way] - gx;
            if (dx & 0x80) {
                dx = -dx;
            }
            dy = y + way_y[way] - gy;
            if (dy & 0x80) {
                dy = -dy;
            }
            d = dx > dy ? (dx << 1) + dx : (dy << 1) + dy;
            if (d >= best) {
                continue;
            }
            at = beside(u->spot, way);
            c = ground[at];
            if (TERRAIN(c) >= HILLS) {
                ++d;
            }
            if (d < best && TERRAIN(c) != WATER && !(c & UNIT && unit_at(at, 1 - who) != NONE)) {
                best = d;
                best_way = way;
            }
        }
    }
    if (best_way == NONE) {
        at = way_to(u->spot, goal);
        if (at == NOWHERE) {
            return 0;
        }
        for (best_way = 0; beside(u->spot, best_way) != at; ++best_way) {
        }
        u->state |= AROUND;
    }
    return !order_move(i, best_way);
}

/* Walk while there are moves. */
static void walk_to(unsigned char i, unsigned goal)
{
    while (units[i].kind && units[i].spot != goal && units[i].moves && step_to(i, goal)) {
    }
}

static void lead_settlers(unsigned char i)
{
    register struct unit* u = &units[i];

    if (u->goal == NOWHERE || !worth(u->goal) || chance(16) == 0) {
        u->goal = find_site(u->spot);
        u->state &= ~AROUND;
    }
    if (u->goal == NOWHERE) {
        /* No land here: found one where it is possible at all, or wander. */
        if (worth(u->spot) && !order_found(i)) {
            return;
        }
        walk_to(i, homes[roll() & 1]);
        return;
    }
    walk_to(i, u->goal);
    if (u->kind && u->spot == u->goal && order_found(i)) {
        u->goal = NOWHERE;
    }
}

/* Attack a neighbor when it will probably work. Returns whether it did. */
static unsigned char strike(unsigned char i)
{
    unsigned char way, chances, c, who = PEOPLE_OF(i);
    unsigned at;

    for (way = 0; way < 8; ++way) {
        at = beside(units[i].spot, way);
        if (at == NOWHERE) {
            continue;
        }
        c = ground[at];
        if (c & UNIT && unit_at(at, 1 - who) != NONE) {
            chances = odds(i, at);
            if (chances == LIKELY || (chances == OPEN && (alarm || free_soldiers >= ARMY))
                || (at == target && free_soldiers >= 2 * ARMY)) {      /* a siege wears it down */
                order_attack(i, way);
                return 1;
            }
        } else if (c & CITY && cities[find_city(at)].owner == 2 - who) {
            return !order_move(i, way);
        }
    }
    return 0;
}

static void lead_soldier(unsigned char i)
{
    register struct unit* u = &units[i];
    register struct city* c;
    unsigned char who = PEOPLE_OF(i), k, d, near;
    unsigned goal;

    if (foe_near(u->spot, 1) != NONE || (target != NOWHERE && apart(u->spot, target) == 1)) {
        while (u->kind && u->moves && strike(i)) {
        }
        if (!u->kind || !u->moves) {
            return;
        }
    }
    if (ground[u->spot] & CITY && soldiers_at(u->spot, who) <= wanted_at(u->spot)) {
        return;                 /* it is needed here */
    }
    if (u->health <= HEALTH / 2 && foe_near(u->spot, 2) == NONE) {
        return;                 /* it rests */
    }
    /* A city that lacks soldiers, the nearest one. */
    near = 255;
    goal = NOWHERE;
    c = cities;
    for (k = 0; k < CITIES; ++k, ++c) {
        if (c->owner == who + 1) {
            d = apart(c->spot, u->spot);
            if (d < near && c->spot != u->spot && soldiers_at(c->spot, who) < wanted_at(c->spot)) {
                near = d;
                goal = c->spot;
            }
        }
    }
    if (goal == NOWHERE && free_soldiers >= ARMY && (attacks[u->kind] > 1 || peoples[who].units > UNITS - 6)) {
        goal = target;
    }
    if (goal == NOWHERE && !(ground[u->spot] & CITY) && peoples[who].cities) {
        for (c = cities; c->owner != who + 1; ++c) {
        }
        goal = c->spot;         /* home */
    }
    if (goal != u->goal) {
        u->goal = goal;
        u->state &= ~AROUND;
    }
    if (goal == NOWHERE) {
        return;
    }
    while (u->kind && u->moves) {
        if (!step_to(i, goal) || u->spot == goal) {
            return;
        }
        if (u->moves && strike(i)) {
            return;
        }
    }
}

/* All orders of a people in a turn. */
static void think(unsigned char who)
{
    unsigned char i, end = FIRST(who) + UNITS;

    survey(who);
    choose_learning(who);
    for (i = 0; i < CITIES; ++i) {
        if (cities[i].owner == who + 1) {
            plan_city(i);
        }
    }
    for (i = FIRST(who); i < end; ++i) {
        if (units[i].kind == SETTLERS) {
            lead_settlers(i);
        } else if (units[i].kind) {
            lead_soldier(i);
        }
    }
}

#pragma resident
