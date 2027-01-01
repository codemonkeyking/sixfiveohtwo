/* tables.h: the numbers and names of ages. The first guess for the numbers came from
 * C-evo (NOTICE), and games of the machine against itself have changed them. The
 * tree, the names and what each thing gives were made for this game. */

/* ---- what a city can build ---- */

#define SETTLERS  1
#define WARRIORS  2
#define ARCHERS   3
#define SPEARMEN  4
#define CHARIOTS  5
#define SWORDSMEN 6
#define CATAPULTS 7
#define KNIGHTS   8
#define MUSKETEERS 9
#define FIRST_BUILDING 10
#define GRANARY   10
#define WALLS     11
#define LIBRARY   12
#define MILL      13
#define AQUEDUCT  14
#define LAST_ITEM 14

static const char* const item_name[LAST_ITEM + 1] = {
    "nothing", "settlers", "warriors", "archers", "spearmen", "chariots", "swordsmen", "catapults", "knights",
    "musketeers", "granary", "walls", "library", "mill", "aqueduct"
};
static const unsigned char item_cost[LAST_ITEM + 1] = { 0, 20, 10, 20, 20, 30, 30, 40, 50, 50, 40, 40, 60, 80, 60 };
static const unsigned char attacks[FIRST_BUILDING] = { 0, 0, 1, 2, 1, 3, 4, 6, 5, 4 };
static const unsigned char defends[FIRST_BUILDING] = { 0, 1, 1, 2, 3, 1, 2, 1, 3, 5 };
static const unsigned char paces[FIRST_BUILDING] = { 0, 1, 1, 1, 1, 2, 1, 1, 2, 1 };

/* ---- discoveries, in the order of the history of technology ---- */

#define ARCHERY   1
#define FARMING   2
#define HERDING   3
#define MASONRY   4
#define POTTERY   5
#define SAILS     6
#define WHEEL     7
#define BRONZE    8
#define WRITING   9
#define IRON      10
#define GEOMETRY  11
#define AQUEDUCTS 12
#define WATERMILL 13
#define PAPER     14
#define PRINTING  15
#define STIRRUP   16
#define GUNPOWDER 17
#define COMPASS   18
#define LENSES    19
#define STEAM     20
#define DISCOVERIES 20

static const char* const discovery_name[DISCOVERIES + 1] = {
    "nothing", "archery", "farming", "herding", "masonry", "pottery", "sails", "wheel", "bronze", "writing", "iron",
    "geometry", "aqueducts", "water mill", "paper", "printing", "stirrup", "gunpowder", "compass", "lenses",
    "steam engine"
};
static const unsigned char needs[DISCOVERIES + 1][3] = {
    { 0, 0, 0 },
    { 0, 0, 0 },                                /* archery */
    { 0, 0, 0 },                                /* farming */
    { 0, 0, 0 },                                /* herding */
    { 0, 0, 0 },                                /* masonry */
    { FARMING, 0, 0 },                          /* pottery */
    { HERDING, 0, 0 },                          /* sails */
    { HERDING, POTTERY, 0 },                    /* wheel */
    { POTTERY, 0, 0 },                          /* bronze */
    { POTTERY, 0, 0 },                          /* writing */
    { BRONZE, 0, 0 },                           /* iron */
    { WRITING, MASONRY, 0 },                    /* geometry */
    { GEOMETRY, 0, 0 },                         /* aqueducts */
    { IRON, GEOMETRY, 0 },                      /* water mill */
    { WRITING, WATERMILL, 0 },                  /* paper */
    { PAPER, 0, 0 },                            /* printing */
    { WHEEL, IRON, 0 },                         /* stirrup */
    { PAPER, STIRRUP, 0 },                      /* gunpowder */
    { SAILS, IRON, 0 },                         /* compass */
    { PRINTING, COMPASS, 0 },                   /* lenses */
    { WATERMILL, LENSES, GUNPOWDER }            /* steam engine */
};
#define know_cost(d) ((unsigned)(d) * ((d) * 5 + 15))

/* The discovery that an item needs. */
static const unsigned char item_needs[LAST_ITEM + 1] = {
    0, 0, 0, ARCHERY, BRONZE, WHEEL, IRON, GEOMETRY, STIRRUP, GUNPOWDER, POTTERY, MASONRY, WRITING, WATERMILL,
    AQUEDUCTS
};

/* What a discovery gives that is not an item. */
#define X_GRASS   1
#define X_PLAIN   2
#define X_FISH    3
#define X_PAPER   4
#define X_PRINT   5
#define X_SEA     6
#define X_SIGHT   7
#define X_END     8
static const unsigned char extra_of[DISCOVERIES + 1] = {
    0, 0, X_GRASS, X_PLAIN, 0, 0, X_FISH, 0, 0, 0, 0, 0, 0, 0, X_PAPER, X_PRINT, 0, 0, X_SEA, X_SIGHT, X_END
};

/* ---- the land ---- */

/* By terrain: unseen, water, grass, plain, desert, forest, hills, mountains; then
 * the same when it is rich. */
static const unsigned char base_food[16] = { 0, 1, 3, 1, 0, 1, 1, 0, 0, 1, 5, 3, 0, 1, 1, 0 };
static const unsigned char base_work[16] = { 0, 0, 0, 1, 1, 2, 2, 1, 0, 0, 0, 1, 3, 4, 4, 3 };
static const unsigned char base_know[16] = { 0, 2, 1, 1, 1, 1, 0, 0, 0, 4, 1, 1, 1, 1, 0, 0 };
static const unsigned char paths[8] = { 0, 0, 1, 1, 1, 2, 2, 3 };       /* moves that a step takes */
static const unsigned char shelter[8] = { 0, 8, 8, 8, 8, 10, 12, 14 };  /* and defense, of 8 */

#define EATS        2           /* a citizen */
#define CENTER_FOOD 2           /* the sector of a city gives this at least */
#define CENTER_WORK 2
#define CENTER_KNOW 1
#define full_store(size) (8 + 4 * (size))
#define FREE_UNITS  2           /* for each city */
#define HEALTH      10
#define TURNS       200

/* ---- cities by name ---- */

static const char* const town_names[32] = {
    "Riverside", "Oakford", "Millbrook", "Stonegate", "Ashby", "Fairhaven", "Westmere", "Longmeadow", "Highcliff",
    "Redfield", "Harbor", "Thornbury", "Elmswell", "Kingsmoor", "Larkhill", "Winterton",
    "Tamurel", "Oshkara", "Belnoor", "Ixandra", "Varduin", "Sorrat", "Quellan", "Mirazad", "Hadrune", "Zephira",
    "Ulmesh", "Corvane", "Nadirra", "Pelloc", "Yssenay", "Dorvath"
};
