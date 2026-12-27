/* map.h: the northeastern United States for rails.c, on 320 columns from Lake
 * Michigan to Maine and 150 rows from Ontario to Virginia. The outlines were
 * drawn for this game from rough longitudes and latitudes. The terrain has no table of
 * its own: rails.c reads the color of the picture where a milepost is. */

struct area {
    const int* points;          /* column and row of each, 16 at most */
    unsigned char count;
    unsigned char color;
};

static const int plateau[] = {
    74, 163, 102, 130, 123, 102, 150, 74, 191, 62, 226, 61, 245, 75, 219, 89,
    193, 107, 179, 126, 160, 163
};
static const int green[] = {
    262, 72, 262, 45, 264, 10, 303, 10, 293, 44, 279, 68
};
static const int ridge[] = {
    117, 163, 138, 137, 159, 111, 178, 91, 202, 79, 210, 86, 188, 104,
    174, 119, 164, 140, 153, 163
};
static const int adirondack[] = {
    231, 44, 233, 26, 255, 26, 257, 44
};
static const int white[] = {
    270, 40, 272, 23, 300, 24, 295, 38
};
static const int michigan[] = {
    7, 10, 15, 37, 12, 52, 14, 65, 19, 75, 28, 76, 37, 68, 42, 56, 37, 40,
    41, 23, 52, 10
};
static const int huron[] = {
    69, 10, 90, 16, 92, 30, 80, 37, 86, 41, 98, 34, 105, 52, 111, 52, 119, 45,
    119, 33, 126, 23, 123, 10
};
static const int georgian[] = {
    128, 10, 133, 24, 147, 26, 150, 19, 141, 10
};
static const int erie[] = {
    90, 74, 102, 79, 119, 78, 140, 70, 160, 61, 167, 55, 155, 55, 141, 60,
    128, 58, 116, 66, 104, 69, 95, 68
};
static const int clair[] = {
    99, 64, 106, 64, 105, 59, 100, 60
};
static const int ontario[] = {
    152, 47, 162, 48, 183, 46, 202, 47, 214, 43, 214, 33, 197, 36, 176, 37,
    159, 41
};
static const int north[] = {
    338, 30, 317, 42, 308, 51, 307, 58, 304, 65, 310, 71, 312, 74, 320, 75,
    320, 69, 338, 70
};
static const int sound[] = {
    338, 67, 320, 69, 321, 76, 310, 79, 298, 80, 272, 84, 256, 89, 252, 95,
    250, 109, 338, 109
};
static const int ocean[] = {
    338, 107, 250, 107, 236, 124, 227, 115, 233, 128, 231, 140, 219, 156,
    215, 165, 338, 165
};
static const int bay[] = {
    217, 158, 210, 156, 212, 142, 209, 125, 215, 114, 218, 116, 214, 128,
    218, 140
};
static const int island[] = {
    252, 95, 258, 90, 281, 86, 288, 86, 260, 96
};

/* In the order in which they cover each other. */
#define AREAS   16
static const struct area areas[AREAS] = {
    { plateau, 11, HILL },
    { green, 6, HILL },
    { ridge, 10, PEAK },
    { adirondack, 4, PEAK },
    { white, 4, PEAK },
    { michigan, 11, WATER },
    { huron, 12, WATER },
    { georgian, 5, WATER },
    { erie, 12, WATER },
    { clair, 4, WATER },
    { ontario, 9, WATER },
    { north, 10, WATER },
    { sound, 10, WATER },
    { ocean, 9, WATER },
    { bay, 8, WATER },
    { island, 5, PLAIN }
};

/* The rivers are for the eye only. A 0 ends each, and another one the last. */
static const int rivers[] = {
    148, 98, 136, 102, 119, 121, 104, 132, 85, 128, 71, 122, 50, 136, 35, 142,
    4, 148, 0,
    252, 93, 253, 72, 256, 58, 258, 45, 0,
    215, 114, 202, 101, 203, 89, 219, 82, 214, 68, 0,
    214, 33, 234, 17, 246, 10, 0,
    0
};
