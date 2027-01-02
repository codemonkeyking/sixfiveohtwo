/* minds.h: how the machine leads a people. It knows the whole map, which a person
 * does not, but it gives its orders through rules.h like a person, and pays the same.
 *
 * A mind chooses what to discover, tells its cities what to build, sends settlers to
 * good land nearby, and leads its soldiers: home when a city is in danger, else to
 * the nearest city of the other people once there are enough of them. */

#define REACH   8               /* sectors that settlers look around */
#define DANGER  4               /* a soldier so near to a city is one */
#define WORTHY  28              /* the least that land has to be worth */
#define ARMY    2               /* soldiers that begin a war */
#define SIEGE   6               /* and that attack a city which is well defended */

#pragma paged

/* What survey() finds, beside what count_units() does. */
static unsigned char free_soldiers;     /* those that no city needs */
static unsigned target;                 /* the city to attack, or NOWHERE */
static unsigned my_work;                /* of all cities in a turn */
static unsigned char alarm;             /* some city is in danger */

static unsigned prey;                   /* the barbarian nearest to the capital, or NOWHERE */
#define HUNT    12              /* how far it may be */

/* Cities that lack soldiers, and how many. */
static unsigned char lacks;
static unsigned char lack_city[MOST_CITIES], lack_many[MOST_CITIES];

/* Soldiers of a people in a sector. */
static unsigned char soldiers_at(unsigned spot, unsigned char who)
{
    unsigned char i, n = 0;

    if (!(ground[spot] & UNIT)) {
        return 0;
    }
    for (i = unit_at(spot, who); i != NONE; i = find_unit(spot, i + 1, FIRST(who) + UNITS)) {
        n += attacks[units[i].kind] != 0;
    }
    return n;
}

#define wanted_at(spot) (foe_near((spot), DANGER) != NONE ? 2 : 1)

static void survey(unsigned char who)
{
    register struct city* c;
    register unsigned char k, d;
    unsigned char needed = 0, near, want;
    unsigned capital = NOWHERE;

    count_units(who);
    my_work = 0;
    alarm = 0;
    lacks = 0;
    target = NOWHERE;
    prey = NOWHERE;
    c = cities;
    for (k = 0; k < CITIES; ++k, ++c) {
        if (c->owner == who + 1) {
            if (capital == NOWHERE) {
                capital = c->spot;
            }
            my_work += c->gain_work;
            want = wanted_at(c->spot);
            needed += want;
            if (want > 1) {
                alarm = 1;
            }
            d = soldiers_at(c->spot, who);
            if (d < want) {
                lack_city[lacks] = k;
                lack_many[lacks] = want - d;
                ++lacks;
            }
        }
    }
    if (who != BARBARIANS && capital != NOWHERE) {
        near = HUNT + 1;
        for (k = RAIDERS; k < ALL_UNITS; ++k) {
            if (units[k].kind) {
                d = apart(units[k].spot, capital);
                if (d < near) {
                    near = d;
                    prey = units[k].spot;
                }
            }
        }
    }
    free_soldiers = my_soldiers > needed ? my_soldiers - needed : 0;
    if (capital == NOWHERE) {
        return;
    }
    near = 255;
    c = cities;
    for (k = 0; k < CITIES; ++k, ++c) {
        if (c->owner && c->owner != who + 1) {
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
        FARMING, POTTERY, WRITING, HERDING, BRONZE, WHEEL, ARCHERY, IRON, MASONRY, GEOMETRY, SAILS, WATERMILL,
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
    unsigned char who = c->owner - 1, i, aim, there = soldiers_at(c->spot, who);

    /* On good land balance is all food, so a city that is not small works. */
    aim = c->size < 3 ? AIM_BALANCE : c->size > 4 && k & 1 ? AIM_KNOW : AIM_WORK;
    if (c->gain_food <= c->size * EATS) {
        aim = AIM_BALANCE;
    }
    if (aim != c->aim) {
        c->aim = aim;
        c->stale = 1;
    }
    if (there < wanted_at(c->spot) && peoples[who].units < MOST_UNITS) {
        c->making = best_unit(k, defends);
        return;
    }
    if (c->size > 1 && peoples[who].cities + my_settlers < MOST_CITIES && my_settlers < 2 + (peoples[who].cities >> 2)
        && peoples[who].units < MOST_UNITS && find_site(c->spot) != NOWHERE) {
        c->making = SETTLERS;
        return;
    }
    if (c->size > 3 && peoples[who].cities >= 3 && my_settlers < (peoples[who].cities < 8 ? 1 : 2) && peoples[who].units < MOST_UNITS
        && (has[who][WHEEL] || has[who][FARMING] || has[who][MASONRY])) {
        c->making = SETTLERS;           /* for roads and fields */
        return;
    }
    if (peoples[who].units < peoples[who].cities * FREE_UNITS && peoples[who].units < MOST_UNITS - 2
        && (k + turn & 3) == 0) {
        c->making = best_unit(k, attacks);      /* one that costs nothing */
        return;
    }
    for (i = 0; i < 5; ++i) {
        if (c->size >= from[i] && can_make(k, order[i])) {
            c->making = order[i];
            return;
        }
    }
    if (peoples[who].units < MOST_UNITS - 2 && upkeep(who) < my_work >> 2) {
        c->making = best_unit(k, attacks);
        return;
    }
    c->making = 0;
}

/* ---- moves ---- */

/* A step to the neighbor that is nearest to a goal. When none is nearer than where
 * it stands, it takes the shortest way around, and keeps to it. That takes longer to
 * find, so it is not the rule. Returns 0 when it cannot go. */
static unsigned char step_to(unsigned char i, unsigned goal)
{
    register struct unit* u = &units[i];
    unsigned char way = NONE;
    unsigned at;

    if (!(u->state & AROUND)) {
        way = nearest_way(u->spot, goal, PEOPLE_OF(i));
    }
    if (way == NONE) {
        at = way_to(u->spot, goal);
        if (at == NOWHERE) {
            return 0;
        }
        for (way = 0; beside(u->spot, way) != at; ++way) {
        }
        u->state |= AROUND;
    }
    return !order_move(i, way);
}

/* Walk while there are moves. */
static void walk_to(unsigned char i, unsigned goal)
{
    register struct unit* u = &units[i];

    while (u->kind && u->spot != goal && u->moves && step_to(i, goal)) {
    }
}

/* The own city that settlers go to next: the one they go to already, or one by chance. */
static unsigned next_city(unsigned char i, unsigned was)
{
    unsigned char n, k, who = PEOPLE_OF(i) + 1;

    if (was != NOWHERE && was != units[i].spot && ground[was] & CITY && cities[find_city(was)].owner == who) {
        return was;
    }
    was = NOWHERE;
    n = chance(peoples[who - 1].cities);
    for (k = 0; k < CITIES; ++k) {
        if (cities[k].owner == who && cities[k].spot != units[i].spot) {
            was = cities[k].spot;
            if (!n) {
                break;
            }
            --n;
        }
    }
    return was;
}

static void lead_settlers(unsigned char i)
{
    register struct unit* u = &units[i];
    unsigned was = u->goal;

    if (u->state >> 5) {
        return;                 /* they are at work */
    }
    if (u->goal == NOWHERE || !worth(u->goal) || chance(16) == 0) {
        u->goal = peoples[PEOPLE_OF(i)].cities < MOST_CITIES ? find_site(u->spot) : NOWHERE;
        u->state &= ~AROUND;
    }
    if (u->goal == NOWHERE) {
        /* No land here: found one where it is possible at all, or go from city to city,
         * and make roads and work on the land on the way. Or wander. */
        if (worth(u->spot) && !order_found(i)) {
            return;
        }
        if ((ground[u->spot] & WORKED && !order_improve(i)) || !order_road(i)) {
            return;
        }
        was = next_city(i, was);
        walk_to(i, was == NOWHERE ? homes[roll() & PEOPLES - 1] : was);
        if (u->kind) {
            u->goal = was;
        }
        return;
    }
    walk_to(i, u->goal);
    if (u->kind && u->spot == u->goal && order_found(i)) {
        u->goal = NOWHERE;
    }
}

/* Whether a soldier that goes to the same place will soon be beside a sector too. */
static unsigned char friend_comes(unsigned char i, unsigned spot)
{
    register struct unit* u;
    unsigned char k = FIRST(PEOPLE_OF(i)), end = k + UNITS, d;

    u = &units[k];
    for (; k < end; ++k, ++u) {
        if (attacks[u->kind] && k != i && !(ground[u->spot] & CITY)) {
            d = apart(u->spot, spot);
            if (d > 1 && d < 4) {
                return 1;
            }
        }
    }
    return 0;
}

/* Attack a neighbor when it will probably work. Returns whether it did. */
static unsigned char strike(unsigned char i)
{
    register struct unit* u = &units[i];
    unsigned char way, chances, c, who = PEOPLE_OF(i);
    unsigned at;

    for (way = 0; way < 8; ++way) {
        at = beside(u->spot, way);
        if (at == NOWHERE) {
            continue;
        }
        c = ground[at];
        if (c & UNIT && foreign(at, who)) {
            chances = odds(i, at);
            c = u->kind;
            if (chances != LIKELY) {
                if (units[defender(at)].kind == SPEARMEN && (c == CHARIOTS || c == KNIGHTS)) {
                    continue;           /* spears stop riders */
                }
                /* Better with support, but it does not wait for ever. */
                if (!helpers && !alarm && PEOPLE_OF(i) != BARBARIANS && friend_comes(i, at) && chance(4)) {
                    continue;
                }
            }
            if (chances == LIKELY || (chances == OPEN && (alarm || free_soldiers >= ARMY || at == prey))
                || (at == target && free_soldiers >= SIEGE)     /* a siege wears it down */
                || (at == prey && free_soldiers >= ARMY)) {
                order_attack(i, way);
                return 1;
            }
        } else if (c & CITY && cities[find_city(at)].owner != who + 1) {
            return !order_move(i, way);
        }
    }
    return 0;
}

/* Go to a place, and fight whoever is beside the way. */
static void walk_and_strike(unsigned char i, unsigned goal)
{
    register struct unit* u = &units[i];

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

static void lead_soldier(unsigned char i)
{
    register struct unit* u = &units[i];
    register struct city* c;
    unsigned char who = PEOPLE_OF(i), k, d, near, sent;
    unsigned goal;

    if (foe_near(u->spot, 1) != NONE || (prey != NOWHERE && apart(u->spot, prey) == 1)
        || (target != NOWHERE && apart(u->spot, target) == 1)) {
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
    if (who == BARBARIANS) {
        walk_and_strike(i, target);
        return;
    }
    /* A city that lacks soldiers, the nearest one. */
    near = 255;
    goal = NOWHERE;
    for (k = 0; k < lacks; ++k) {
        if (lack_many[k]) {
            d = apart(cities[lack_city[k]].spot, u->spot);
            if (d < near) {
                near = d;
                goal = cities[lack_city[k]].spot;
                sent = k;
            }
        }
    }
    if (near != 255) {
        --lack_many[sent];
    }
    if (goal == NOWHERE && free_soldiers) {
        goal = prey;
    }
    if (goal == NOWHERE && !alarm && free_soldiers >= ARMY && (attacks[u->kind] > 1 || peoples[who].units > MOST_UNITS - 6)) {
        goal = target;
    }
    if (goal == NOWHERE && !(ground[u->spot] & CITY) && peoples[who].cities) {
        for (c = cities; c->owner != who + 1; ++c) {
        }
        goal = c->spot;         /* home */
    }
    walk_and_strike(i, goal);
}

/* Scouts go to where the nearest other people began, then from one to another. */
static void lead_scouts(unsigned char i)
{
    register struct unit* u = &units[i];
    unsigned char who = PEOPLE_OF(i), k, d, near = 255;

    if (u->goal == NOWHERE) {
        for (k = 0; k < PEOPLES; ++k) {
            d = apart(u->spot, homes[k]);
            if (k != who && d < near) {
                near = d;
                u->goal = homes[k];
            }
        }
    }
    while (u->moves && apart(u->spot, u->goal) > 2) {
        if (!step_to(i, u->goal)) {
            break;
        }
    }
    if (u->moves >= MOVE) {     /* it is there, or something is in its way */
        u->goal = homes[roll() & PEOPLES - 1];
        u->state &= ~AROUND;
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
        } else if (units[i].kind == SCOUTS) {
            lead_scouts(i);
        } else if (units[i].kind) {
            lead_soldier(i);
        }
    }
}

/* ---- barbarians ---- */

#define LANDINGS 20             /* the first turn with one */
#define SHORE    5              /* how far from every city */

/* Two or three of them on a coast that the person does not see. */
static void land_raiders(void)
{
    unsigned char tries, i, n, kind;
    unsigned at, sea;

    for (tries = 0; tries < 60; ++tries) {
        at = roll() % SPOTS;
        if (TERRAIN(ground[at]) < GRASS || TERRAIN(ground[at]) == PEAKS || ground[at] & UNIT
            || near_city(at, SHORE - 1, 0) != NONE || in_sight(at)) {
            continue;
        }
        for (i = 0; i < 8; ++i) {
            sea = beside(at, i);
            if (sea != NOWHERE && TERRAIN(ground[sea]) == WATER) {
                break;
            }
        }
        if (i == 8 || way_to(at, homes[PERSON]) == NOWHERE) {
            continue;
        }
        kind = turn < 60 ? WARRIORS : turn < 100 ? SWORDSMEN : KNIGHTS;
        for (n = 2 + (roll() & 1); n; --n) {
            add_unit(BARBARIANS, n == 1 && turn < 60 ? ARCHERS : kind, at);
        }
        return;
    }
}

/* All that barbarians do in a turn: those on guard fight who comes beside them, and the
 * others go to the nearest city. */
static void raid(void)
{
    unsigned char i, k, far;

    if (turn >= LANDINGS && (turn & 7) == 4 && peoples[BARBARIANS].units <= ALL_UNITS - RAIDERS - 3) {
        land_raiders();
    }
    survey(BARBARIANS);
    alarm = 1;                  /* they fear less */
    for (i = RAIDERS; i < ALL_UNITS; ++i) {
        if (!units[i].kind) {
            continue;
        }
        if (units[i].state & GUARD) {
            strike(i);
            continue;
        }
        target = NOWHERE;
        for (far = 4; far < 128 && target == NOWHERE; far <<= 1) {
            k = near_city(units[i].spot, far, 0);
            if (k != NONE) {
                target = cities[k].spot;
            }
        }
        lead_soldier(i);
    }
}

#pragma resident
