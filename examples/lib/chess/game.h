/* game.h: the rules of chess, a game, and the opponent, for ../../bin/chess.c and for
 * its tests. Nothing here knows the page or the keys. Moves and search are in assembly
 * (ADR 0177, ADR 0196). */

/* ---- the position ---- */

/* A square is its row * 16 + its column, from a1, so a step from it left the board
 * when a bit of $88 is set. A piece is its kind, and SIDE more for a black one. */
#define SQUARE(c, r)    ((r) * 16 + (c))
#define NONE    0xFF            /* no square */
#define PAWN    1
#define KNIGHT  2
#define BISHOP  3
#define ROOK    4
#define QUEEN   5
#define KING    6
#define SIDE    8               /* black, in a piece and in side */

/* A move is from, to, a flag, and how soon to look at it. In the flag: */
#define PROMOTE 0x07            /* the kind that a pawn becomes */
#define PASSANT 0x08
#define CASTLE  0x10

/* The pieces, and in the 8 bytes right of each row the number of the piece there. */
static unsigned char board[128];
static unsigned char where[32]; /* the squares of the pieces: 16 white, 16 black; kings first */
static unsigned char side;      /* that is to move: 0 or SIDE */
static unsigned char rights;    /* to castle: 1 white on the king's side, 2 on the other, 4 and 8 black */
static unsigned char ep;        /* where a pawn can take en passant, or NONE */
static unsigned char quiet;     /* moves since the last capture or pawn move */
static int score;               /* of white over black, a pawn being 100 */
static unsigned char pieces[2]; /* how many numbers each side has given out */

/* What moves.asm and search.asm share. A ply is a move that is tried. */
#define PLIES   32
static unsigned char ply;
static unsigned char moves[4096];
static unsigned char value[768];        /* by kind and square: low bytes, and high ones 8 later */
static unsigned char keeps[128];        /* the rights that stay when a square is touched */
static unsigned char line[240];         /* by distance: 1 + the direction, 9 for a knight, or 0 */
static unsigned char check[PLIES], taken[PLIES], takenslot[PLIES];
static unsigned char oldfrom[PLIES], oldto[PLIES], oldflag[PLIES], oldrights[PLIES];
static unsigned char oldep[PLIES], oldquiet[PLIES], oldlow[PLIES], oldhigh[PLIES];
static unsigned char goodfrom[PLIES], goodto[PLIES];
static unsigned char firstlo[PLIES], firsthi[PLIES], nextlo[PLIES], nexthi[PLIES];
static unsigned char lowlo[PLIES], lowhi[PLIES], highlo[PLIES], highhi[PLIES];
static unsigned char bestlo[PLIES], besthi[PLIES];
static unsigned char left[PLIES], calm[PLIES], only[PLIES], legals[PLIES], soon[PLIES];
static unsigned char stop;      /* the search has to end */
static unsigned long nodes;     /* positions that it looked at */

unsigned char attacked(unsigned char at, unsigned char by);
unsigned char* generate(unsigned char* to, unsigned char captures);
void make(const unsigned char* move);
unsigned char legal(void);
void undo(void);
void count_up(void);
int search(int low, int high, unsigned char depth);
static void pulse(void);
#include "moves.asm"
#include "search.asm"

static const unsigned char first_row[8] = {
    ROOK, KNIGHT, BISHOP, QUEEN, KING, BISHOP, KNIGHT, ROOK
};

/* ---- what pieces are worth ---- */

static unsigned char ending;    /* few pieces are left, and kings come out */

static void set_value(unsigned char kind, unsigned char at, int v)
{
    unsigned char* p = value + (kind - 1) * 128 + at;

    p[0] = v;
    p[8] = v >> 8;
}

static const unsigned char pawn_rows[8] = { 0, 0, 3, 9, 18, 40, 75, 0 };
static const unsigned char pawn_columns[8] = { 0, 1, 2, 8, 8, 0, 1, 0 };
static const unsigned char king_columns[8] = { 24, 30, 16, 4, 6, 4, 32, 26 };

/* What each kind is worth on each square, for white: a sum of a few simple wishes. */
static void set_values(void)
{
    unsigned char c, r, at, x, y, mid;

    for (r = 0; r < 8; ++r) {
        for (c = 0; c < 8; ++c) {
            at = SQUARE(c, r);
            x = c < 4 ? c : 7 - c;
            y = r < 4 ? r : 7 - r;
            mid = x + y;                /* 0 in a corner, 6 in the middle */
            set_value(PAWN, at, 100 + pawn_rows[r] + (r > 1 && r < 6 ? pawn_columns[c] * 2 : 0));
            set_value(KNIGHT, at, 296 + 7 * mid - (r == 0 ? 8 : 0));
            set_value(BISHOP, at, 316 + 4 * mid - (r == 0 ? 10 : 0));
            set_value(ROOK, at, 500 + 3 * x + (r == 6 ? 18 : 0));
            set_value(QUEEN, at, 905 + 2 * mid);
            set_value(KING, at, ending ? 10 * mid
                      : r == 0 ? king_columns[c] : -14 * (int)r);
        }
    }
}

/* Look whether few pieces are left, and count anew. */
static void weigh(void)
{
    static const unsigned char weights[7] = { 0, 0, 3, 3, 5, 9, 0 };
    unsigned char i, few, sum = 0;

    for (i = 0; i < 32; ++i) {
        if (where[i] != NONE) {
            sum += weights[board[where[i]] & 7];
        }
    }
    few = sum <= 26;
    if (few != ending) {
        ending = few;
        set_values();
    }
    count_up();
}

/* ---- a game ---- */

#define PLAYING 0
#define MATE    1
#define STALEMATE 2
#define THRICE  3
#define FIFTY   4
#define FEW     5
#define TOOLONG 6
static unsigned char state;
static unsigned moved;          /* how many moves were made */
static unsigned char count;     /* the legal moves, which are at the start of moves[] */

#define LONGEST 1200
#define KEPT    0x5B00u         /* in bank 1: the positions since quiet was 0, and */
#define KEPTLEN 34
#define LOG     0x6C00u         /* all moves with what undo() needs */
#define LOGLEN  8
static int sums[128];           /* the scores of the kept positions: equal ones have equal scores */

static void set_first(unsigned char n, const unsigned char* at)
{
    firstlo[n] = (unsigned)at;
    firsthi[n] = (unsigned)at >> 8;
}

/* List the legal moves at the start of moves[], and return how many there are. */
static unsigned char count_moves(void)
{
    unsigned char *from, *to = moves, *end = generate(moves, 0);

    for (from = moves; from != end; from += 4) {
        make(from);
        if (legal()) {
            undo();
            to[0] = from[0];
            to[1] = from[1];
            to[2] = from[2];
            to[3] = 0;
            to += 4;
        } else {
            undo();
        }
    }
    set_first(0, moves);
    set_first(1, to);
    count = (to - moves) >> 2;
    return count;
}

/* Can a pawn take en passant, and its king allow it? */
static unsigned char passes(void)
{
    unsigned char *m = (unsigned char*)(firstlo[1] | firsthi[1] << 8), *end;
    unsigned char can = 0;

    if (ep == NONE) {
        return 0;
    }
    for (end = generate(m, 1); m != end && !can; m += 4) {
        if (m[2] == PASSANT) {
            make(m);
            can = legal();
            undo();
        }
    }
    return can;
}

/* All that makes two positions the same, in KEPTLEN bytes. */
static void pack(unsigned char* to)
{
    unsigned char r, c, at = 0;

    for (r = 0; r < 8; ++r) {
        for (c = 0; c < 4; ++c) {
            *to++ = board[at] << 4 | board[at + 1];
            at += 2;
        }
        at += 8;
    }
    to[0] = side << 4 | rights;
    to[1] = passes() ? ep : NONE;
}

static void remember(void)
{
    unsigned char now[KEPTLEN];

    sums[quiet] = score;
    pack(now);
    mm_stash(now, 1, KEPT + quiet * KEPTLEN, KEPTLEN);
}

/* How often this position was there before. */
static unsigned char seen(void)
{
    unsigned char now[KEPTLEN], then[KEPTLEN];
    unsigned char i, n = 0, packed = 0;

    for (i = quiet & 1; i < quiet; i += 2) {
        if (sums[i] == score) {
            if (!packed) {
                pack(now);
                packed = 1;
            }
            mm_fetch(then, 1, KEPT + i * KEPTLEN, KEPTLEN);
            n += memcmp(now, then, KEPTLEN) == 0;
        }
    }
    return n;
}

/* Too few pieces for a mate: two kings, and at most one knight or bishop. */
static unsigned char too_few(void)
{
    unsigned char i, k, n = 0;

    for (i = 0; i < 32; ++i) {
        if (where[i] != NONE) {
            k = board[where[i]] & 7;
            if (k == PAWN || k == ROOK || k == QUEEN) {
                return 0;
            }
            ++n;
        }
    }
    return n < 4;
}

/* List the moves, and see whether the game is over. */
static void look(void)
{
    if (count_moves() == 0) {
        state = check[0] ? MATE : STALEMATE;
    } else if (too_few()) {
        state = FEW;
    } else if (seen() > 1) {
        state = THRICE;
    } else if (quiet >= 100) {
        state = FIFTY;
    } else {
        state = moved >= LONGEST ? TOOLONG : PLAYING;
    }
}

/* A game goes on from what is on the board. */
static void begin(void)
{
    ply = 0;
    quiet = 0;
    moved = 0;
    weigh();
    set_first(1, moves);
    remember();
    look();
}

static void play_move(const unsigned char* m)
{
    unsigned char kept[LOGLEN];

    make(m);
    ply = 0;
    kept[0] = oldfrom[0];
    kept[1] = oldto[0];
    kept[2] = oldflag[0];
    kept[3] = taken[0];
    kept[4] = takenslot[0];
    kept[5] = oldrights[0];
    kept[6] = oldep[0];
    kept[7] = oldquiet[0];
    mm_stash(kept, 1, LOG + moved * LOGLEN, LOGLEN);
    ++moved;
    if (quiet == 0) {
        weigh();
    }
    remember();
    look();
}

static void load_move(unsigned n, unsigned char* kept)
{
    mm_fetch(kept, 1, LOG + n * LOGLEN, LOGLEN);
}

/* Undo the last move of the game, and nothing else. */
static void step_back(void)
{
    unsigned char kept[LOGLEN];

    load_move(--moved, kept);
    oldfrom[0] = kept[0];
    oldto[0] = kept[1];
    oldflag[0] = kept[2];
    taken[0] = kept[3];
    takenslot[0] = kept[4];
    oldrights[0] = kept[5];
    oldep[0] = kept[6];
    oldquiet[0] = kept[7];
    ply = 1;
    undo();
}

/* Take the last move back. Returns 0 when there is none. */
static unsigned char take_back(void)
{
    unsigned char kept[LOGLEN];
    unsigned char lost = quiet == 0, n;

    if (moved == 0) {
        return 0;
    }
    step_back();
    weigh();
    if (lost && quiet) {
        /* The positions before it were overwritten. Go back to the first of them, and
         * play from there again. */
        for (n = 0; quiet && moved; ++n) {
            step_back();
        }
        weigh();
        set_first(1, moves);
        remember();
        for (; n; --n) {
            load_move(moved, kept);
            make(kept);
            ply = 0;
            ++moved;
            remember();
        }
    }
    look();
    return 1;
}

static void clear_board(void)
{
    memset(board, 0, 128);
    memset(where, NONE, 32);
    pieces[0] = pieces[1] = 0;
    side = 0;
    rights = 15;
    ep = NONE;
}

/* Put a piece on an empty square. */
static void put(unsigned char at, unsigned char piece)
{
    unsigned char s = piece & SIDE, n;

    n = (piece & 7) == KING ? 0 : ++pieces[s != 0];
    if (s) {
        n += 16;
    }
    board[at] = piece;
    board[at + 8] = n;
    where[n] = at;
}

static void first_position(void)
{
    unsigned char c;

    clear_board();
    for (c = 0; c < 8; ++c) {
        put(SQUARE(c, 0), first_row[c]);
        put(SQUARE(c, 1), PAWN);
        put(SQUARE(c, 6), PAWN | SIDE);
        put(SQUARE(c, 7), first_row[c] | SIDE);
    }
    begin();
}

/* ---- moves as text ---- */

static const char letters[] = ".pnbrqk";

/* Write a move as e2e4 or e7e8q. */
static void write_move(const unsigned char* m, char* s)
{
    *s++ = 'a' + (m[0] & 7);
    *s++ = '1' + (m[0] >> 4);
    *s++ = 'a' + (m[1] & 7);
    *s++ = '1' + (m[1] >> 4);
    if (m[2] & PROMOTE) {
        *s++ = letters[m[2] & PROMOTE];
    }
    *s = 0;
}

/* The legal move from one square to another, or NULL. A pawn becomes kind. */
static unsigned char* find_move(unsigned char from, unsigned char to, unsigned char kind)
{
    unsigned char* m = moves;
    unsigned char i;

    for (i = 0; i < count; ++i, m += 4) {
        if (m[0] == from && m[1] == to && ((m[2] & PROMOTE) == 0 || (m[2] & PROMOTE) == kind)) {
            return m;
        }
    }
    return NULL;
}

/* Read a move that is legal here. Returns 0 when it is not one. */
static unsigned char read_move(const char* s, unsigned char* move)
{
    unsigned char i, v[4], kind = QUEEN;
    unsigned char* m;

    for (i = 0; i < 4; ++i) {
        v[i] = s[i] - (i & 1 ? '1' : 'a');
        if (v[i] > 7) {
            return 0;
        }
    }
    if (s[4]) {
        for (kind = KNIGHT; letters[kind] != s[4]; ++kind) {
            if (kind == QUEEN) {
                return 0;
            }
        }
        if (s[5]) {
            return 0;
        }
    }
    m = find_move(SQUARE(v[0], v[1]), SQUARE(v[2], v[3]), kind);
    if (m == NULL || (s[4] && !(m[2] & PROMOTE))) {
        return 0;
    }
    memcpy(move, m, 4);
    return 1;
}

/* ---- the opponent ---- */

#define JIFFY   17050
#define DEEPEST 16
#define ENOUGH  29000           /* values above it are mates */
#define EARLY   8               /* moves of a game with some chance in them */

static unsigned char best[4];   /* the move that it found, */
static int worth;               /* its value */
static unsigned char depth;     /* and how many moves ahead it looked */
static unsigned limit;          /* ticks that it may think */
static unsigned started;
static unsigned char chance;    /* the first moves differ from game to game */
static unsigned char seen_page; /* there is a page to be kept up while it thinks */

static unsigned ticks(void)
{
    unsigned char low = TMRCNT;

    return low | TMRCNTH << 8;
}

static void watch(void);

/* The search calls this every 8 ticks. */
static void pulse(void)
{
    if (ticks() - started >= limit) {
        stop = 1;
    }
    if (seen_page) {
        watch();
    }
}

/* The value of a move at the root, when low is what the best one has. */
static int try_move(const unsigned char* m, int low)
{
    unsigned char again;
    int v;

    make(m);
    again = seen() != 0;
    if (again || quiet >= 100) {
        v = 0;
    } else {
        v = -search(-32000, -low, depth - 1);
    }
    undo();
    return v;
}

/* Find a move for the side to move and put it in best. There is at least one. */
static void think(void)
{
    unsigned char i, k, at;
    unsigned char m[4];
    unsigned char* p;
    int v, top;

    started = ticks();
    stop = 0;
    nodes = 0;
    worth = 0;
    depth = 0;
    memcpy(best, moves, 4);
    if (count == 1) {
        return;
    }
    memset(goodfrom, NONE, PLIES);
    memset(goodto, NONE, PLIES);
    for (i = 0, p = moves + 3; i < count; ++i, p += 4) {
        *p = chance && moved < EARLY ? k_rnd() & 15 : 0;
    }
    for (depth = 1; depth <= DEEPEST; ++depth) {
        top = -32000;
        at = 0;
        for (i = 0, p = moves; i < count; ++i, p += 4) {
            v = try_move(p, top - p[3]);
            if (stop) {
                break;
            }
            if (v < ENOUGH && v > -ENOUGH) {
                v += p[3];
            }
            if (v > top) {
                top = v;
                at = i;
            }
        }
        if (top > -32000) {
            worth = top;
            p = moves + at * 4;         /* the best comes first the next time */
            memcpy(m, p, 4);
            for (; at; --at, p -= 4) {
                for (k = 0; k < 4; ++k) {
                    p[k] = p[k - 4];
                }
            }
            memcpy(moves, m, 4);
            memcpy(best, m, 4);
        }
        if (stop || worth > ENOUGH || worth < -ENOUGH || ticks() - started > limit >> 1) {
            break;
        }
    }
}

/* What is worked out once. */
static void set_up(void)
{
    static const unsigned char steps[16] = {
        0x01, 0xFF, 0x10, 0xF0, 0x0F, 0x11, 0xF1, 0xEF,
        0x0E, 0x12, 0x1F, 0x21, 0xF2, 0xEE, 0xE1, 0xDF
    };
    unsigned char d, i, at;

    for (d = 0; d < 8; ++d) {
        for (i = 0, at = 0x77; i < 7; ++i) {
            at += steps[d];
            line[at] = d + 1;
        }
        line[(0x77 + steps[d + 8]) & 0xFF] = 9;
    }
    memset(keeps, 15, 128);
    keeps[SQUARE(0, 0)] = 13;
    keeps[SQUARE(4, 0)] = 12;
    keeps[SQUARE(7, 0)] = 14;
    keeps[SQUARE(0, 7)] = 7;
    keeps[SQUARE(4, 7)] = 3;
    keeps[SQUARE(7, 7)] = 11;
    set_values();
    TMRPER = JIFFY;
    TMRCTL = TMRRUN;
}
