/* minds.h: how the machine leads a realm. It sees the whole map, which a person
 * does not, but gives its orders through rules.h like a person, and pays the same.
 *
 * A mind first looks over its land. Then it makes farms, mines and towns of what it
 * lacks, raises as many soldiers as it can feed and pay, and sends each army to
 * the best place nearby: a town in danger, a weaker enemy, or land to take. */

#define TOWNS   8               /* that it thinks of */
#define FIELDS  3               /* that it makes in a season */
#define REACH   5               /* sectors that an army looks around */
#define PARTY   25              /* soldiers who are sent to take land */
#define GUARD   30              /* and who stay in a town */

#pragma paged

static unsigned my_towns[TOWNS];
static unsigned char town_count;
static unsigned fields[FIELDS], field_worth[FIELDS];    /* the best first */
static unsigned best_mine, best_town;

/* The land of a realm: its towns, and the best places for more. */
static void survey(unsigned char n)
{
    register unsigned char* g = ground;
    register struct sector* s;
    register unsigned char x, own;
    register unsigned worth;
    unsigned char y, k, there;
    unsigned mine_worth = 0, town_worth = 0;

    own = (n + 1) << 3;
    town_count = 0;
    best_mine = NOWHERE;
    best_town = NOWHERE;
    for (k = 0; k < FIELDS; ++k) {
        field_worth[k] = 0;
    }
    for (y = 0; y < DEEP; ++y) {
        there = 0;
        for (x = 0; x < WIDE; ++x, ++g) {
            if ((*g & 0x38) != own) {
                continue;
            }
            if (!there) {
                there = 1;
                get_row(y, row);
            }
            if (USE(*g) == TOWN) {
                if (town_count < TOWNS) {
                    my_towns[town_count] = g - ground;
                    ++town_count;
                }
                continue;
            }
            if (USE(*g) != WILD) {
                continue;
            }
            s = &row[x];
            if (TERRAIN(*g) >= HILLS) {
                worth = s->people >> 4;
                worth += TERRAIN(*g) == HILLS ? s->ore << 2 : s->ore;
                if (worth > mine_worth) {
                    mine_worth = worth;
                    best_mine = g - ground;
                }
                continue;
            }
            worth = s->people >> 4;
            worth += TERRAIN(*g) == PLAIN ? s->soil * 10 : s->soil << 2;
            if (worth > field_worth[FIELDS - 1]) {
                for (k = FIELDS - 1; k && worth > field_worth[k - 1]; --k) {
                    field_worth[k] = field_worth[k - 1];
                    fields[k] = fields[k - 1];
                }
                field_worth[k] = worth;
                fields[k] = g - ground;
            }
            if (s->people > town_worth) {
                town_worth = s->people;
                best_town = g - ground;
            }
        }
    }
}

static unsigned char saves;     /* gold for a town, so there are fewer soldiers */

/* Farms when food is short, a mine when gold is, and a town for a rich realm. */
static void think_use(unsigned char n)
{
    struct realm* r = &realms[n];
    unsigned char k;

    forecast(n);
    saves = 0;
    if (best_town != NOWHERE && food_change > 0 && r->sectors > 12 * r->towns) {
        saves = order_use(n, best_town, TOWN);
    }
    if (best_mine != NOWHERE && food_change > 0 && r->gold >= MINECOST + wages) {
        order_use(n, best_mine, MINE);
    }
    for (k = 0; k < FIELDS && field_worth[k]; ++k) {
        if (food_change < 0 || (food_change < eaten >> 1 && r->gold >= FARMCOST + wages)) {
            order_use(n, fields[k], FARM);      /* too poor is no harm */
        }
    }
}

/* The enemies, with their strength where they stand. */
static unsigned char foe_count;
static unsigned foe_spot[REALMS * ARMIES], foe_power[REALMS * ARMIES];
static unsigned char foe_x[REALMS * ARMIES], foe_y[REALMS * ARMIES];

static void find_foes(unsigned char n)
{
    unsigned char i;

    foe_count = 0;
    for (i = 0; i < REALMS * ARMIES; ++i) {
        if (i >> 4 != n && armies[i].men) {
            foe_spot[foe_count] = armies[i].spot;
            foe_x[foe_count] = armies[i].spot & WIDE - 1;
            foe_y[foe_count] = armies[i].spot >> 6;
            foe_power[foe_count] = power(&armies[i], 1);
            ++foe_count;
        }
    }
}

/* The nearest enemy within so many sectors, or NONE. */
#include "near.asm"
unsigned char foe_near(unsigned spot, unsigned char far);

/* A soldier eats and earns a quarter, and no longer pays taxes, which is an eighth.
 * So with twice what is left over as soldiers, a quarter of it stays. What is
 * in store counts as spread over 32 seasons. */
static void think_raise(unsigned char n)
{
    static struct sector s;
    unsigned char k, at = 0;
    unsigned men, most = 0;
    long can;

    if (town_count == 0) {
        return;
    }
    forecast(n);
    food_change += realms[n].food >> 5;         /* a hoard is for soldiers too */
    gold_change += realms[n].gold >> 5;
    can = food_change < gold_change ? food_change : gold_change;
    if (can < 10) {
        return;
    }
    men = can > 1000 ? 2000 : (unsigned)can << 1;
    can = realms[n].gold / MANCOST;
    if (saves) {
        can >>= 2;
    }
    if (men > can) {
        men = can;
    }
    find_foes(n);
    for (k = 0; k < town_count; ++k) {
        get_sector(my_towns[k], &s);
        if (foe_near(my_towns[k], 6) != NONE) {
            s.people += TOWNFULL;
        }
        if (s.people > most) {
            most = s.people;
            at = k;
        }
    }
    get_sector(my_towns[at], &s);
    if (men > s.people >> 2) {
        men = s.people >> 2;
    }
    if (men >= LEAST) {
        order_raise(n, my_towns[at], men);
    }
}

/* Whether another army of the realm than this one goes there. */
unsigned char taken(unsigned char i, unsigned spot);

/* Go towards a goal with so many soldiers, around water. */
static void go(unsigned char i, unsigned goal, unsigned men)
{
    unsigned char ways[4], x, y, gx, gy, k, side, up, no, last = NONE;

    gx = goal & WIDE - 1;
    gy = goal >> 6;
    armies[i].goal = goal;
    while (armies[i].spot != goal && armies[i].moves) {
        x = armies[i].spot & WIDE - 1;
        y = armies[i].spot >> 6;
        side = gx > x ? EAST : WEST;
        up = gy > y ? SOUTH : NORTH;
        k = (gx > x ? gx - x : x - gx) >= (gy > y ? gy - y : y - gy);
        ways[0] = k ? side : up;
        ways[1] = k ? up : side;
        if (last != NONE && (k ? gy == y : gx == x)) {
            ways[1] = last;             /* on along the shore */
        }
        ways[2] = ways[1] ^ 2;
        ways[3] = ways[0] ^ 2;
        no = E_WATER;
        for (k = 0; k < 4; ++k) {
            if (last != NONE && ways[k] == (last ^ 2)) {
                continue;
            }
            no = order_move(i, ways[k], men);
            if (no != E_WATER) {
                break;
            }
        }
        if (no) {
            return;
        }
        last = ways[k];
        i = moved;
        men = armies[i].men;
    }
}

static unsigned goal_worth;     /* of what choose() found */
static unsigned char goal_land; /* it is land without an army */

/* The best place for an army within its reach, or NOWHERE. */
static unsigned choose(unsigned char i)
{
    static const unsigned char worths[TERRAINS] = { 0, 0, 30, 22, 26, 16 };
    static struct sector s;
    register unsigned char* g;
    register unsigned char x, own, v, best, to, cx, d;
    unsigned char k, y, cy, from, last, foe;
    unsigned at = armies[i].spot, goal = NOWHERE, mine = power(&armies[i], 0), spot;

    best = 0;
    own = ((i >> 4) + 1) << 3;
    goal_land = 0;
    /* A town in danger: to the enemy when that is weaker, or else into the town. */
    for (k = 0; k < town_count; ++k) {
        d = apart(at, my_towns[k]);
        if (d > 10) {
            continue;
        }
        foe = foe_near(my_towns[k], 4);
        if (foe != NONE && 100 - 5 * d > best) {
            best = 100 - 5 * d;
            goal = foe_power[foe] < mine ? foe_spot[foe] : my_towns[k];
        }
    }
    /* An enemy that is weaker by a third. */
    for (k = 0; k < foe_count; ++k) {
        d = apart(at, foe_spot[k]);
        if (d <= 6 && 60 - 5 * d > best && foe_power[k] + (foe_power[k] >> 1) < mine) {
            best = 60 - 5 * d;
            goal = foe_spot[k];
        }
    }
    /* Land of others, with nobody near who is stronger. */
    cx = at & WIDE - 1;
    cy = at >> 6;
    from = cx > REACH ? cx - REACH : 0;
    to = cx < WIDE - REACH ? cx + REACH : WIDE - 1;
    last = cy < DEEP - REACH ? cy + REACH : DEEP - 1;
    for (y = cy > REACH ? cy - REACH : 0; y <= last; ++y) {
        g = ground + ((unsigned)y << 6) + from;
        k = y > cy ? y - cy : cy - y;
        for (x = from; x <= to; ++x, ++g) {
            v = *g;
            if ((v & 0x38) == own || (v & 7) < PLAIN) {
                continue;
            }
            v = worths[v & 7];
            if (*g & 0x38) {
                v += 4;
            }
            if (*g >= TOWN) {
                v += 24;
            }
            if (v <= best) {
                continue;
            }
            d = x > cx ? x - cx : cx - x;
            d += k;
            d += d;
            if (v <= best + d) {
                continue;
            }
            v -= d;
            spot = g - ground;
            if (taken(i, spot)) {
                continue;
            }
            foe = foe_near(spot, 1);
            if (foe != NONE && foe_power[foe] >= mine) {
                continue;
            }
            if (USE(*g) == TOWN) {
                get_sector(spot, &s);
                if (armies[i].men < s.people / 8) {
                    continue;
                }
            }
            best = v;
            goal = spot;
            goal_land = USE(*g) != TOWN;
        }
    }
    goal_worth = best;
    return goal;
}

/* The first town of another realm that is nearest. */
static unsigned far_goal(unsigned char i)
{
    unsigned char k, d, best = NONE;
    unsigned goal = NOWHERE;

    for (k = 0; k < REALMS; ++k) {
        if (k != i >> 4 && OWNER(ground[homes[k]]) != (i >> 4) + 1) {
            d = apart(armies[i].spot, homes[k]);
            if (d < best) {
                best = d;
                goal = homes[k];
            }
        }
    }
    return goal;
}

/* An army sends parties to free land, and goes itself when there is a reason. */
static void march(unsigned char i, unsigned char* parties)
{
    unsigned goal, men;
    unsigned char k, guard;

    for (k = 0; k < 4; ++k) {
        if (armies[i].men == 0 || armies[i].moves == 0) {
            return;
        }
        goal = choose(i);
        men = armies[i].men;
        guard = USE(ground[armies[i].spot]) == TOWN ? GUARD : 0;
        if (goal != NOWHERE && goal_land && men >= 2 * PARTY) {
            if (*parties == 0) {
                return;
            }
            --*parties;
            go(i, goal, PARTY);
            continue;                   /* the others look again */
        }
        if (guard && goal_worth < 60 && men < guard + LEAST) {
            return;                     /* they are the guard */
        }
        if (goal == NOWHERE) {
            goal = far_goal(i);
            if (goal == NOWHERE) {
                return;
            }
        }
        if (guard && men >= guard + LEAST) {
            men -= guard;
        }
        go(i, goal, men);
        return;
    }
}

static void think_move(unsigned char n)
{
    unsigned char i, parties = ARMIES - 3;
    unsigned char first = n << 4;

    find_foes(n);
    for (i = first; i < first + ARMIES; ++i) {
        armies[i].goal = NOWHERE;
        if (armies[i].men && parties) {
            --parties;
        }
    }
    for (i = first; i < first + ARMIES; ++i) {
        if (armies[i].goal == NOWHERE) {
            march(i, &parties);
        }
    }
}

/* All orders of a realm for a season. */
static void think(unsigned char n)
{
    if (realms[n].alive) {
        survey(n);
        think_use(n);
        think_move(n);
        think_raise(n);
    }
}
#pragma resident
