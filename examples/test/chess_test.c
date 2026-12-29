/* chess_test.c: the rules and the opponent of chess, ../lib/chess/game.h. The counts of moves are
 * from https://www.chessprogramming.org/Perft_Results. */

#include <string.h>
#include <six.h>
#include "../lib/chess/game.h"
#include "../lib/test/test.h"

#define AT(c, r) SQUARE(c, (r) - 1)
#define A 0
#define B 1
#define C 2
#define D 3
#define E 4
#define F 5
#define G 6
#define H 7

/* The game shows its page here while the machine thinks. */
static void watch(void)
{
}

static const char kinds[] = ".PNBRQK..pnbrqk";

static const char start[] = "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq -";
static const char kiwi[] = "r3k2r/p1ppqpb1/bn2pnp1/3PN3/1p2P3/2N2Q1p/PPPBBPPP/R3K2R w KQkq -";
static const char third[] = "8/2p5/3p4/KP5r/1R3p1k/8/4P1P1/8 w - -";
static const char fourth[] = "r3k2r/Pppp1ppp/1b3nbN/nP6/BBP1P3/q4N2/Pp1P2PP/R2Q1RK1 w kq -";
static const char fifth[] = "rnbq1k1r/pp1Pbppp/2p5/8/2B5/8/PPP1NnPP/RNBQK2R w KQ -";
static const char sixth[] = "r4rk1/1pp1qppp/p1np1n2/2b1p1B1/2B1P1b1/P1NP1N2/1PP1QPPP/R4RK1 w - -";

/* Set up a position written as FEN, but for the two numbers at its end. */
static void fen(const char* s)
{
    unsigned char c = 0, r = 7;

    clear_board();
    for (; *s != ' '; ++s) {
        if (*s == '/') {
            --r;
            c = 0;
        } else if (*s < '9') {
            c += *s - '0';
        } else {
            put(SQUARE(c, r), strchr(kinds, *s) - kinds);
            ++c;
        }
    }
    side = s[1] == 'w' ? 0 : SIDE;
    rights = 0;
    for (s += 3; *s != ' '; ++s) {
        rights |= *s == 'K' ? 1 : *s == 'Q' ? 2 : *s == 'k' ? 4 : *s == 'q' ? 8 : 0;
    }
    ep = s[1] == '-' ? NONE : SQUARE(s[1] - 'a', s[2] - '1');
    begin();
}

static unsigned char before[128];
static unsigned char homes[32];

static void note(void)
{
    memcpy(before, board, 128);
    memcpy(homes, where, 32);
}

/* The board is as it was noted, and the lists of pieces fit it. The numbers right of
 * empty squares mean nothing. */
static void same(void)
{
    unsigned char i, n = 0;

    for (i = 0; i < 120; ++i) {
        n += (i & 8) == 0 && before[i] != board[i];
    }
    EQ(n, 0);
    EQ(memcmp(homes, where, 32), 0);
    for (i = 0; i < 32; ++i) {
        n += where[i] != NONE && board[where[i] + 8] != i;
    }
    EQ(n, 0);
}

/* Count all sequences of moves, and check that each leaves the value right. */
static unsigned long perft(unsigned char depth, unsigned char* at)
{
    unsigned char* end = generate(at, 0);
    unsigned long n = 0;
    int kept;

    for (; at != end; at += 4) {
        make(at);
        if (legal()) {
            if (depth > 1) {
                n += perft(depth - 1, end);
            } else {
                ++n;
                if ((n & 63) == 0) {
                    kept = score;
                    count_up();
                    EQ(score, kept);
                }
            }
        }
        undo();
    }
    return n;
}

static void counts(const char* position, unsigned char depth, unsigned long want)
{
    unsigned long n;
    int kept;
    unsigned char r;

    fen(position);
    kept = score;
    r = rights;
    note();
    n = perft(depth, moves);
    if (n != want) {
        printf("# %s depth %d: %lu, not %lu\n", position, depth, n, want);
    }
    OK(n == want);
    same();
    EQ(score, kept);
    EQ(rights, r);
    EQ(ply, 0);
}

static void counts_from_the_start(void)
{
    counts(start, 1, 20);
    counts(start, 2, 400);
    counts(start, 3, 8902);
}

static void counts_elsewhere(void)
{
    counts(kiwi, 1, 48);
    counts(kiwi, 2, 2039);
    counts(third, 1, 14);
    counts(third, 2, 191);
    counts(third, 3, 2812);
    counts(fourth, 1, 6);
    counts(fourth, 2, 264);
    counts(fourth, 3, 9467);
    counts(fifth, 1, 44);
    counts(fifth, 2, 1486);
    counts(sixth, 1, 46);
    counts(sixth, 2, 2079);
}

static void squares_are_attacked(void)
{
    fen("4k3/8/8/3p4/8/2N5/1P6/R3K2Q w - -");
    OK(attacked(AT(D, 5), 0));           /* by the knight, and by the queen */
    OK(attacked(AT(A, 8), 0));           /* along the column */
    OK(attacked(AT(B, 1), 0));
    OK(attacked(AT(A, 3), 0));           /* by the pawn */
    OK(!attacked(AT(B, 3), 0));          /* not in front of it */
    OK(attacked(AT(C, 4), SIDE));        /* a black pawn takes downward */
    OK(attacked(AT(E, 4), SIDE));
    OK(!attacked(AT(C, 6), SIDE));
    OK(attacked(AT(E, 7), SIDE));        /* by the king */
    OK(!attacked(AT(E, 6), SIDE));
    OK(attacked(AT(H, 8), 0));
    OK(!attacked(AT(B, 4), SIDE));
    fen("4k3/8/8/8/8/P7/8/R3K2B w - -");
    OK(!attacked(AT(A, 4), 0));          /* the rook is behind the pawn */
    OK(attacked(AT(A, 8), 0));           /* the bishop goes all the way */
}

/* Play a move written as e2e4 or e7e8n. Returns 0 when it is not legal. */
static unsigned char go(const char* s)
{
    unsigned char m[4];

    if (!read_move(s, m)) {
        return 0;
    }
    play_move(m);
    return 1;
}

static void all(const char* s)
{
    char m[6];
    unsigned char i;

    while (*s) {
        for (i = 0; *s && *s != ' '; ++s) {
            m[i++] = *s;
        }
        m[i] = 0;
        OK(go(m));
        while (*s == ' ') {
            ++s;
        }
    }
}

static void castling(void)
{
    fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq -");
    OK(go("e1g1"));
    EQ(board[AT(G, 1)], KING);
    EQ(board[AT(F, 1)], ROOK);
    EQ(board[AT(H, 1)], 0);
    EQ(rights, 12);
    OK(!go("e8g8"));   /* the rook on f1 attacks f8 */
    OK(go("e8c8"));
    EQ(board[AT(D, 8)], ROOK | SIDE);
    EQ(board[AT(A, 8)], 0);
    fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq -");
    all("h1h2 a8a7 h2h1 a7a8");         /* they are back, but have moved */
    OK(!go("e1g1"));
    OK(go("e1c1"));
    OK(!go("e8c8"));
    fen("4k3/8/8/8/8/8/4r3/R3K2R w KQ -");
    OK(!go("e1g1"));                    /* in check */
    fen("1r2k3/8/8/8/8/8/8/R3K3 w Q -");
    OK(go("e1c1"));                     /* the rook may pass an attacked square */
    fen("4k3/8/8/8/8/8/8/RN2K1NR w KQ -");
    OK(!go("e1c1"));
    OK(!go("e1g1"));
}

static void en_passant(void)
{
    fen("4k3/3p4/8/4P3/8/8/8/4K3 b - -");
    OK(go("d7d5"));
    OK(go("e5d6"));
    EQ(board[AT(D, 6)], PAWN);
    EQ(board[AT(D, 5)], 0);
    fen("4k3/3p4/8/4P3/8/8/8/4K3 b - -");
    all("d7d5 e1e2 e8e7");
    OK(!go("e5d6"));
    fen("4k3/8/8/K2Pp2r/8/8/8/8 w - e6");
    OK(!go("d5e6"));                    /* both pawns leave the row of the king */
}

static void promotion(void)
{
    fen("8/4P2k/8/8/8/8/8/4K3 w - -");
    OK(go("e7e8n"));
    EQ(board[AT(E, 8)], KNIGHT);
    fen("8/4P2k/8/8/8/8/8/4K3 w - -");
    OK(go("e7e8"));
    EQ(board[AT(E, 8)], QUEEN);
    OK(take_back());
    EQ(board[AT(E, 7)], PAWN);
    OK(!go("e7e8k"));
}

static void pins(void)
{
    fen("4r2k/8/8/8/8/4N3/8/4K3 w - -");
    OK(!go("e3d5"));
    EQ(board[AT(E, 3)], KNIGHT);
    OK(go("e1d1"));
}

static void ends(void)
{
    fen(start);
    all("f2f3 e7e5 g2g4 d8h4");
    EQ(state, MATE);
    fen("7k/5Q2/8/8/8/8/8/K7 b - -");
    EQ(state, STALEMATE);
    fen("7k/8/8/8/8/8/8/KB6 w - -");
    EQ(state, FEW);
    fen("7k/8/8/8/8/8/8/KBN5 w - -");
    EQ(state, PLAYING);
    fen("6nk/8/8/8/8/8/8/KN6 w - -");
    EQ(state, PLAYING);
    fen("7k/7p/8/8/8/8/8/K7 w - -");
    EQ(state, PLAYING);
}

static void repetition(void)
{
    fen(start);
    all("g1f3 g8f6 f3g1 f6g8 g1f3 g8f6 f3g1");
    EQ(state, PLAYING);
    all("f6g8");
    EQ(state, THRICE);
    fen("r3k2r/8/8/8/8/8/8/R3K2R w KQkq -");
    all("h1h2 h8h7 h2h1 h7h8");         /* here the first time without two rights */
    all("h1h2 h8h7 h2h1 h7h8");
    EQ(state, PLAYING);
    all("h1h2 h8h7 h2h1 h7h8");
    EQ(state, THRICE);
    fen("4k3/3p4/8/4P3/8/8/8/4K3 b - -");
    all("d7d5 e1e2 e8e7 e2e1 e7e8");    /* e5d6 was possible the first time */
    all("e1e2 e8e7 e2e1 e7e8");
    EQ(state, PLAYING);
    all("e1e2 e8e7");
    EQ(state, THRICE);
}

static void fifty_moves(void)
{
    fen("7k/8/8/8/8/8/R7/K7 w - -");
    quiet = 98;
    OK(go("a2b2"));
    EQ(state, PLAYING);
    OK(go("h8g8"));
    EQ(state, FIFTY);
    fen("7k/8/6K1/8/8/8/R7/8 w - -");
    quiet = 99;
    OK(go("a2a8"));
    EQ(state, MATE);
    fen("7k/8/8/8/8/8/P7/K7 w - -");
    quiet = 99;
    OK(go("a2a3"));
    EQ(state, PLAYING);
    EQ(quiet, 0);
}

static void the_longest_game(void)
{
    fen("7k/8/8/8/8/8/R7/K7 b - -");
    moved = LONGEST - 1;
    OK(go("h8g8"));
    EQ(state, TOOLONG);
}

static void taking_back(void)
{
    int kept;

    fen(start);
    OK(!take_back());
    kept = score;
    note();
    all("e2e4 d7d5 e4d5 d8d5 b1c3 d5e5");
    OK(!go("a2a3"));
    all("f1e2");
    while (take_back()) {
    }
    EQ(moved, 0);
    same();
    EQ(score, kept);
    EQ(rights, 15);
    all("f2f3 e7e5 g2g4 d8h4");
    EQ(state, MATE);
    OK(take_back());
    EQ(state, PLAYING);
    OK(go("d8h4"));
    EQ(state, MATE);
}

/* The same after a capture is taken back: the third time is still found. */
static void taking_back_keeps_repetitions(void)
{
    fen("7k/8/8/3p4/8/2N5/8/K7 w - -");
    all("a1a2 h8h7 a2a1 h7h8 a1a2 h8h7 c3d5");
    EQ(quiet, 0);
    OK(take_back());
    EQ(quiet, 6);
    all("a2a1 h7h8");
    EQ(state, THRICE);
}

/* ---- the opponent ---- */

static void values_are_fair(void)
{
    int one;

    fen(start);
    EQ(score, 0);
    fen("4k3/pp6/2n5/8/8/8/PPP2PP1/R3K3 w - -");
    one = score;
    OK(one > 0);
    fen("r3k3/ppp2pp1/8/8/8/2N5/PP6/4K3 b - -");
    EQ(score, 0 - one);
}

/* A capture by a piece worth more, which the other side can take back. */
static unsigned char risky(const unsigned char* m)
{
    unsigned char by = board[m[0]] & 7, what = board[m[1]] & 7;

    return what && by > what && !(by == BISHOP && what == KNIGHT) && attacked(m[1], side ^ SIDE);
}

/* The same search without pruning, order or haste. */
static int plain(unsigned char left, unsigned char calm, unsigned char* at)
{
    unsigned char *end, n = 0, only = 0, was;
    int best, v;

    was = attacked(where[side * 2], side ^ SIDE);
    v = side ? -score : score;
    if (ply >= 24) {
        return v;
    }
    best = -30000;
    if (left == 0) {
        if (calm >= 8) {
            return v;
        }
        if (!was) {
            only = 1;
            best = v;
        }
    }
    end = generate(at, only);
    for (; at != end; at += 4) {
        if (only && risky(at)) {
            continue;
        }
        make(at);
        if (legal()) {
            ++n;
            v = -plain(left ? left - 1 : 0, left ? 0 : calm + 1, end);
            if (v > best) {
                best = v;
            }
        }
        undo();
    }
    if (n == 0 && !only) {
        return was ? ply - 30000 : 0;
    }
    return best;
}

static void agrees(const char* position, unsigned char depth)
{
    int want;

    fen(position);
    ply = 0;
    set_first(0, moves);
    want = plain(depth, 0, moves);
    limit = 60000u;
    started = ticks();
    stop = 0;
    EQ(search(-32000, 32000, depth), want);
    EQ(ply, 0);
}

static void pruning_changes_no_value(void)
{
    agrees(third, 1);
    agrees(third, 2);
    agrees("4k3/pp3p2/2n5/3p4/8/2P2N2/PP3P2/4K3 w - -", 2);
    agrees("4k3/P6p/8/8/3r4/8/1B4P1/4K3 b - -", 2);
    agrees("r5k1/5ppp/8/8/8/8/5PPP/R5K1 w - -", 2);
    agrees("6k1/5ppp/8/8/8/8/5PPP/R5K1 w - -", 2);
}

/* What the machine plays, as text. */
static const char* answer(const char* position, unsigned ticks)
{
    static char s[6];

    fen(position);
    note();
    limit = ticks;
    think();
    EQ(ply, 0);
    same();
    write_move(best, s);
    return s;
}

static void it_mates(void)
{
    STREQ(answer("6k1/5ppp/8/8/8/8/5PPP/R5K1 w - -", 120), "a1a8");
    STREQ(answer("r5k1/5ppp/8/8/8/8/5PPP/6K1 b - -", 120), "a8a1");
    STREQ(answer("7k/8/5K2/8/8/8/8/6R1 b - -", 120), "h8h7");
    /* In two: the king steps up and the rook mates. */
    fen("7k/8/5K2/8/8/8/8/6R1 w - -");
    limit = 1200;
    think();
    EQ(worth, 30000 - 3);
}

static void it_takes_what_is_free(void)
{
    STREQ(answer("4k3/8/8/3q4/8/2N5/8/4K3 w - -", 120), "c3d5");
    STREQ(answer("4k3/8/2n5/8/3Q4/8/8/4K3 b - -", 120), "c6d4");
    OK(strcmp(answer("4k3/2p5/3p4/8/8/3Q4/8/4K3 w - -", 120), "d3d6"));
}

static void it_avoids_a_draw_when_ahead(void)
{
    answer("7k/8/6K1/8/8/8/8/5Q2 w - -", 120);
    play_move(best);
    OK(state != STALEMATE);
    fen("7k/8/8/8/8/8/6PP/K6R w - -");
    all("a1a2 h8h7 a2a1 h7h8 a1a2 h8h7 a2a1 h7h8");
    EQ(state, THRICE);
    OK(take_back());
    OK(take_back());                    /* a2a1 lets the other side repeat */
    state = PLAYING;
    limit = 60;
    think();
    play_move(best);
    EQ(state, PLAYING);
}

static void it_keeps_time(void)
{
    unsigned from;

    fen(kiwi);
    limit = 300;
    from = ticks();
    think();
    from = ticks() - from;
    OK(from <= 330);
    OK(from >= 100);
    OK(count_moves() == 48);
    fen("k7/8/1K6/8/8/8/8/7R b - -");  /* one move */
    limit = 18000;
    from = ticks();
    think();
    OK(ticks() - from < 60);
}

static void it_plays_by_chance_at_first(void)
{
    char s[6], first[6];
    unsigned char i, differ = 0;

    chance = 1;
    for (i = 0; i < 8; ++i) {
        fen("rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq -");
        RNDSEED = i * 7001u + 1;
        limit = 40;
        think();
        write_move(best, s);
        if (i == 0) {
            strcpy(first, s);
        }
        differ |= strcmp(first, s) != 0;
    }
    chance = 0;
    OK(differ);
}

int main(void)
{
    set_up();
    chance = 0;
    RUN(squares_are_attacked);
    RUN(castling);
    RUN(en_passant);
    RUN(promotion);
    RUN(pins);
    RUN(counts_from_the_start);
    RUN(counts_elsewhere);
    RUN(ends);
    RUN(repetition);
    RUN(fifty_moves);
    RUN(the_longest_game);
    RUN(taking_back);
    RUN(taking_back_keeps_repetitions);
    RUN(values_are_fair);
    RUN(pruning_changes_no_value);
    RUN(it_mates);
    RUN(it_takes_what_is_free);
    RUN(it_avoids_a_draw_when_ahead);
    RUN(it_keeps_time);
    RUN(it_plays_by_chance_at_first);
    TMRCTL = 0;
    return test_end();
}
