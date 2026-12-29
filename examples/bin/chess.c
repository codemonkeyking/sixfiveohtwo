/* chess.c - chess against the machine (ADR 0196).
 *
 * chess draws the board in hires: the arrows and Return, or the mouse, choose a piece
 * and where it goes. chess -t is the same game on the text page, where a move is typed
 * as e2e4, or e7e8n for a knight. N begins a new game, S changes sides, U takes a move
 * back, L sets the level, Space has the machine move at once and Q quits; on the text
 * page these need Return too, but for Space and Q while the machine thinks.
 *
 * The rules and the opponent are in ../lib/chess/game.h, with the moves and the search
 * in assembly. */
#include <stdio.h>
#include <string.h>
#include <six.h>
#include <text.h>

#include "../lib/chess/game.h"

/* ---- what both boards share ---- */

/* How a square is marked, which decides its color. */
#define MOVED   2               /* the last move */
#define TARGET  4               /* the chosen piece can go there */
#define CHOSEN  6
#define CURSOR  64              /* and more: the cursor is on it */

static unsigned char hires;     /* which board */
static unsigned char person;    /* the side of the person, at the bottom */
static unsigned char level = 2;
static unsigned char quit;
static unsigned char cursor = SQUARE(4, 1);
static unsigned char chosen = NONE;
static unsigned char shown[128];        /* the piece on each square of the page, */
static unsigned char marked[128];       /* and how it is marked */
static unsigned spent[2];       /* seconds that each side has used, */
static unsigned part;           /* ticks of the next one, */
static unsigned last;           /* and the tick that was counted last */
static char wide[16];           /* a line of the panel */

#define COLUMN  42              /* of the panel on the text page */
#define PANELX  200             /* and on the hires page */

/* The colors of texts on both pages. */
#define INK     30
#define DIM     31
#define KEYS    32
#define ALARM   33
static const unsigned char inks[4] = { 0xF0, 0x70, 0xE0, 0x90 };

/* Write a line of the panel, 15 characters and nothing behind them. */
static void say(unsigned char row, const char* s, unsigned char color)
{
    unsigned char i, n = 0;

    for (i = 0; s[i]; ++i) {
        if (s[i] != '{' && s[i] != '}') {
            ++n;
        }
    }
    if (hires) {
        text_put(PANELX, row * 8, s, color);
        for (i = 0; n < 15; ++n) {
            wide[i++] = ' ';
        }
        wide[i] = 0;
        text_put(PANELX + 8 * (15 - i), row * 8, wide, color);
        return;
    }
    k_plot(COLUMN, row);
    k_setcol(inks[color - INK]);
    for (; *s; ++s) {
        if (*s == '{') {
            k_setcol(inks[KEYS - INK]);
        } else if (*s == '}') {
            k_setcol(inks[color - INK]);
        } else {
            k_chrout(*s);
        }
    }
    for (; n < 15; ++n) {
        k_chrout(' ');
    }
}

#define R_LEVEL 2
#define R_TIMES 4
#define R_STATE 7
#define R_LIST  10
#define LISTED  7
#define R_KEYS  18
#define R_ASK   23

static void show_time(unsigned char black)
{
    char s[16];
    unsigned minutes = spent[black] / 60;

    sprintf(s, "%c%s %3u:%02u", state == PLAYING && (side != 0) == black ? '>' : ' ',
            black ? "BLACK" : "WHITE", minutes, spent[black] - minutes * 60);
    say(R_TIMES + black, s, INK);
}

/* Count the time of the side to move. */
static void run_clock(void)
{
    unsigned now = ticks();
    unsigned char black = side != 0;

    if (state != PLAYING) {
        last = now;
        return;
    }
    part += now - last;
    last = now;
    if (part >= 60) {
        while (part >= 60) {
            part -= 60;
            ++spent[black];
        }
        show_time(black);
    }
}

static void show_level(void)
{
    char s[16];

    sprintf(s, "LEVEL %d", level);
    say(R_LEVEL, s, INK);
}

static void show_state(unsigned char thinking)
{
    static const char* const ends[7] = {
        "", "CHECKMATE", "DRAW", "DRAW", "DRAW", "DRAW", "DRAW"
    };
    static const char* const why[7] = {
        "", "", "STALEMATE", "REPETITION", "50 MOVES", "TOO FEW PIECES", "600 MOVES"
    };

    if (state == PLAYING) {
        say(R_STATE, check[0] ? "CHECK" : "", ALARM);
        say(R_STATE + 1, thinking ? "THINKING" : "YOUR MOVE", INK);
    } else {
        say(R_STATE, ends[state], ALARM);
        say(R_STATE + 1, state == MATE ? side ? "WHITE WINS" : "BLACK WINS" : why[state], INK);
    }
}

/* The last moves, two in a line. */
static void show_moves(void)
{
    char s[24];
    unsigned char kept[LOGLEN];
    unsigned n = (moved + 1) >> 1;      /* lines in all */
    unsigned char i;

    n = n > LISTED ? n - LISTED : 0;
    for (i = 0; i < LISTED; ++i, ++n) {
        s[0] = 0;
        if (2 * n < moved) {
            sprintf(s, n < 99 ? "%u. " : "%u.", n + 1);
            load_move(2 * n, kept);
            write_move(kept, s + strlen(s));
            if (2 * n + 1 < moved) {
                strcat(s, " ");
                load_move(2 * n + 1, kept);
                write_move(kept, s + strlen(s));
            }
        }
        say(R_LIST + i, s, INK);
    }
}

static void show_keys(void)
{
    say(0, "CHESS", KEYS);
    say(R_KEYS, "{N}ew    {S}ides", DIM);
    say(R_KEYS + 1, "{U}ndo   {L}evel", DIM);
    say(R_KEYS + 2, "{Q}uit", DIM);
    say(R_KEYS + 3, "{Space} move now", DIM);
}

/* A question or an answer in the last line. */
static void ask(const char* s)
{
    say(R_ASK, s, ALARM);
}

/* ---- the board in hires ---- */

#include "../lib/chess/pieces.h"

#define WIDTH   320
#define TILE    24              /* pixels of a square */
#define DRAWN   (24 * 24)       /* bytes of a piece in bank 1, */
#define ART     0x4000u         /* from here on: 6 white ones, then 6 black */

/* Colors: two for the squares, and two more for each way to mark them. */
#define GROUND  16
#define EDGE    24
#define BODY    25              /* white, its light, black, its light */
#define PAPER   29
#define FRAME   34
#define COLORS  19

static const unsigned char colors[COLORS][4] = {
    { 214, 196, 160, 255 }, { 152, 112, 76, 255 },
    { 206, 200, 104, 255 }, { 158, 142, 50, 255 },
    { 150, 196, 150, 255 }, { 92, 134, 88, 255 },
    { 130, 178, 214, 255 }, { 78, 122, 168, 255 },
    { 14, 14, 20, 255 },
    { 250, 248, 240, 255 }, { 255, 255, 255, 255 },
    { 44, 44, 56, 255 }, { 120, 122, 146, 255 },
    { 20, 24, 34, 255 }, { 226, 228, 234, 255 }, { 138, 146, 164, 255 },
    { 255, 196, 84, 255 }, { 255, 120, 96, 255 }, { 232, 60, 60, 255 }
};

/* Keep the drawings in bank 1, a byte for a pixel, for both sides. */
static void load_pieces(void)
{
    const char* s;
    unsigned char pixels[TILE];
    unsigned char black, i, c;
    unsigned to = ART;
    unsigned n;

    for (black = 0; black < 2; ++black) {
        s = pieces_art;
        for (n = 0; n < 6 * TILE; ++n) {
            for (i = 0; i < TILE; ++i) {
                c = *s++;
                pixels[i] = c == '.' ? 0 : c == '1' ? EDGE : BODY - '2' + 2 * black + c;
            }
            mm_stash(pixels, 1, to, TILE);
            to += TILE;
        }
    }
}

/* Where column c and row r of the page are on the board, and the other way round. */
static unsigned char turned(unsigned char at)
{
    return person ? at ^ 0x07 : at ^ 0x70;
}

static void draw_tile(unsigned char at, unsigned char mark)
{
    unsigned char on = turned(at), p = board[at];
    unsigned char x = (on & 7) * TILE, y = (on >> 4) * TILE;
    unsigned from;

    k_frect(x, y, x + TILE - 1, y + TILE - 1,
            GROUND + (mark & 7) + (((at ^ at >> 4) & 1) == 0));
    if (p) {
        from = ART + ((p & 7) - 1) * DRAWN;
        if (p & SIDE) {
            from += 6 * DRAWN;
        }
        mm_rectkey(1, from, TILE, 2, y * WIDTH + x, WIDTH, TILE, TILE, 0);
    }
    if (mark & CURSOR) {
        k_rect(x, y, x + TILE - 1, y + TILE - 1, FRAME);
        k_rect(x + 1, y + 1, x + TILE - 2, y + TILE - 2, FRAME);
    }
}

/* ---- the board as text ---- */

#define BOARDX  4
#define BOARDY  2

/* Squares of four columns and two rows. Colors by mark: light and dark. */
static const unsigned char grounds[8] = { 6, 3, 5, 5, 6, 3, 6, 3 };

static void draw_cell(unsigned char at, unsigned char mark)
{
    unsigned char on = turned(at), p = board[at];
    unsigned char x = BOARDX + (on & 7) * 4, y = BOARDY + (on >> 4) * 2;
    unsigned char c = letters[p & 7];

    k_setcol((p & SIDE ? 0x00 : 0xF0) | grounds[(mark & 7) + (((at ^ at >> 4) & 1) == 0)]);
    k_plot(x, y);
    k_print("    ");
    k_plot(x, y + 1);
    k_print("    ");
    if (p) {
        k_plot(x + 1, y);
        k_chrout(p & SIDE ? c : c - 32);
    }
}

/* ---- either board ---- */

/* Show each square that is not as the page has it. */
static void show_board(void)
{
    unsigned char marks[128];
    unsigned char kept[LOGLEN];
    unsigned char at, i;
    const unsigned char* m;

    memset(marks, 0, 128);
    if (moved) {
        load_move(moved - 1, kept);
        marks[kept[0]] = marks[kept[1]] = MOVED;
    }
    if (chosen != NONE) {
        for (i = 0, m = moves; i < count; ++i, m += 4) {
            if (m[0] == chosen) {
                marks[m[1]] = TARGET;
            }
        }
        marks[chosen] = CHOSEN;
    }
    if (hires) {
        marks[cursor] |= CURSOR;
    }
    for (at = 0; at < 120; ++at) {
        if (!(at & 8) && (shown[at] != board[at] || marked[at] != marks[at])) {
            shown[at] = board[at];
            marked[at] = marks[at];
            if (hires) {
                draw_tile(at, marks[at]);
            } else {
                draw_cell(at, marks[at]);
            }
        }
    }
}

/* The letters and digits at the edges, and all squares anew. */
static void show_edges(void)
{
    unsigned char i;
    char s[2];

    memset(shown, NONE, 128);
    s[1] = 0;
    if (!hires) {
        k_setcol(inks[1]);
    }
    for (i = 0; i < 8; ++i) {
        s[0] = person ? '1' + i : '8' - i;
        if (hires) {
            k_frect(192, i * TILE, 199, i * TILE + TILE - 1, PAPER);
            text_small(194, i * TILE + 10, s, DIM);
        } else {
            k_plot(BOARDX - 2, BOARDY + 2 * i);
            k_chrout(s[0]);
        }
        s[0] = person ? 'h' - i : 'a' + i;
        if (hires) {
            k_frect(i * TILE, 192, i * TILE + TILE - 1, 199, PAPER);
            text_small(i * TILE + 11, 194, s, DIM);
        } else {
            k_plot(BOARDX + 1 + 4 * i, BOARDY + 16);
            k_chrout(s[0]);
        }
    }
}

static void show_game(unsigned char thinking)
{
    show_board();
    show_level();
    show_time(0);
    show_time(1);
    show_state(thinking);
    show_moves();
}

/* ---- keys ---- */

#define K_LEFT  0x08            /* also Backspace */
#define K_DOWN  0x0E
#define K_UP    0x10
#define K_RIGHT 0x15
#define K_RET   0x0D
#define K_ESC   0x1B
#define K_DEL   0x7F
#define CLICK   0x01            /* the mouse, at cursor */

/* The key that the last frame brought, or 0. */
static unsigned char take_key(void)
{
    unsigned char k = KEYLAT;

    KEYLAT = 0;
    if (!(k & 0x80)) {
        return 0;
    }
    k &= 0x7F;
    return k >= 'A' && k <= 'Z' ? k + 32 : k;
}

/* While the machine thinks: the clocks, Space and q. */
static void watch(void)
{
    unsigned char k;

    run_clock();
    k_frame();
    k = take_key();
    if (k == ' ') {
        stop = 1;
    } else if (k == 'q') {
        stop = 1;
        quit = 1;
    }
}

/* Wait for a key or a click on the board. */
static unsigned char wait_key(void)
{
    unsigned char k, x, y;

    for (;;) {
        k_frame();
        k = take_key();
        if (k) {
            return k;
        }
        if (hires && MOUHIT) {
            k = MOUHIT;
            x = MOUX < 192 ? (unsigned char)MOUX / TILE : 8;
            y = MOUY / TILE;
            MOUHIT = 0;
            if ((k & MOULEFT) && x < 8 && y < 8) {
                cursor = turned(SQUARE(x, y));
                return CLICK;
            }
        }
        run_clock();
        TMRHALT = 0;            /* until the next tick */
        TMRSTAT = 0;
    }
}

/* ---- what the person does ---- */

static unsigned char typed_move[4];

/* Ask which piece a pawn becomes. Returns its kind, or 0. */
static unsigned char ask_piece(void)
{
    unsigned char k, kind;

    ask("{Q} {R} {B} or {N}?");
    k = wait_key();
    ask("");
    for (kind = KNIGHT; kind <= QUEEN; ++kind) {
        if (letters[kind] == k) {
            return kind;
        }
    }
    return 0;
}

/* The square at the cursor is chosen. Returns 1 when that makes a move. */
static unsigned char choose(void)
{
    unsigned char* m;
    unsigned char kind = QUEEN;

    if (state != PLAYING) {
        return 0;
    }
    if (chosen != NONE) {
        m = find_move(chosen, cursor, QUEEN);
        if (m) {
            if (m[2] & PROMOTE) {
                kind = ask_piece();
            }
            m = kind ? find_move(chosen, cursor, kind) : NULL;
            chosen = NONE;
            if (m) {
                memcpy(typed_move, m, 4);
                return 1;
            }
            show_board();
            return 0;
        }
    }
    if (chosen != cursor && board[cursor] && (board[cursor] & SIDE) == side) {
        chosen = cursor;
    } else {
        chosen = NONE;
    }
    show_board();
    return 0;
}

/* Hires: a key that is not for the board, or 1 for a move. */
static unsigned char point(void)
{
    unsigned char k, on;

    for (;;) {
        k = wait_key();
        ask("");
        on = turned(cursor);
        switch (k) {
        case K_LEFT:
            on = (on & 0x70) | ((on - 1) & 7);
            break;
        case K_RIGHT:
            on = (on & 0x70) | ((on + 1) & 7);
            break;
        case K_UP:
            on = (on - 16) & 0x77;
            break;
        case K_DOWN:
            on = (on + 16) & 0x77;
            break;
        case K_ESC:
            chosen = NONE;
            break;
        case CLICK:
        case K_RET:
            if (choose()) {
                return 1;
            }
            on = turned(cursor);
            break;
        default:
            return k;
        }
        cursor = turned(on);
        show_board();
    }
}

#define TYPED   8               /* characters in a line */
static char typed[TYPED + 1];

/* Text: a line that is not for the board, as its first character, or 1 for a move. */
static unsigned char type(void)
{
    unsigned char k, n = 0;
    char s[24];

    for (;;) {
        typed[n] = 0;
        k_setcol(inks[0]);
        k_plot(BOARDX, 21);
        k_print("Move: ");
        k_print(typed);
        k_print("_");
        k_print("        " + n);
        k = wait_key();
        if (k == K_RET) {
            if (n == 0) {
                continue;
            }
            k_plot(BOARDX, 21);
            k_print("Move:          ");
            ask("");
            if (state == PLAYING && read_move(typed, typed_move)) {
                return 1;
            }
            if (typed[1] == 0 && strchr("nsuq", typed[0])) {
                return typed[0];
            }
            if (typed[0] == 'l' && (typed[1] == 0 || typed[2] == 0)) {
                return 'l';
            }
            sprintf(s, "No: %s", typed);
            ask(s);
            n = 0;
        } else if (k == K_LEFT || k == K_DEL) {
            n -= n != 0;
        } else if (k == K_ESC) {
            n = 0;
        } else if (k > ' ' && k < 0x7F && n < TYPED) {
            typed[n++] = k;
        }
    }
}

static void new_game(void)
{
    chosen = NONE;
    first_position();
    spent[0] = spent[1] = part = 0;
}

/* Take back the last move of the person, and what came after it. */
static void take_turn_back(void)
{
    unsigned char n = side == person ? 2 : 1;

    if (moved >= n) {
        while (n--) {
            take_back();
        }
    }
}

static void set_level(void)
{
    unsigned char k = 0;

    if (!hires) {
        k = typed[1];
    }
    if (!k) {
        ask("Level, {1} to {6}?");
        k = wait_key();
        ask("");
    }
    if (k >= '1' && k <= '6') {
        level = k - '0';
    }
}

/* Let the person move or give a command. */
static void turn(void)
{
    unsigned char k = hires ? point() : type();

    if (k == 1) {
        play_move(typed_move);
        return;
    }
    chosen = NONE;
    switch (k) {
    case 'q':
        quit = 1;
        break;
    case 'n':
        if (moved && state == PLAYING) {
            ask("New game? {Y}/{N}");
            k = wait_key();
            ask("");
            if (k != 'y') {
                break;
            }
        }
        new_game();
        break;
    case 's':
        person ^= SIDE;
        show_edges();
        break;
    case 'u':
        take_turn_back();
        break;
    case 'l':
        set_level();
        break;
    }
}

static const unsigned seconds[6] = { 2, 5, 15, 45, 120, 300 };

static void play(void)
{
    unsigned char seeded = 0;

    while (!quit) {
        if (state != PLAYING || side == person) {
            show_game(0);
            turn();
            continue;
        }
        show_game(1);
        if (!seeded) {                  /* by when the person did something first */
            seeded = 1;
            RNDSEED = (RNDSEED ^ ticks() * 40503u) | 1;
            k_rnd();
        }
        limit = seconds[level - 1] * 60;
        think();
        run_clock();
        if (!quit) {
            play_move(best);
        }
    }
}

static void open_hires(void)
{
    unsigned char i;

    for (i = 0; i < COLORS; ++i) {
        k_setpal(GROUND + i, colors[i]);
    }
    text_load();
    text_keys(KEYS);
    load_pieces();
    BANKSEL = 2;
    mm_fill(2, 0, 64000u, PAPER);
    text_paper(PAPER);
    MOUHIT = 0;
}

static void open_page(void)
{
    set_up();
    chance = 1;
    seen_page = 1;
    KEYLAT = 0;
    if (hires) {
        open_hires();
    } else {
        k_text();
        k_setcol(inks[0]);
        k_cls();
    }
    show_keys();
    show_edges();
    last = ticks();
    if (hires) {
        k_graph();
    }
}

int main(int argc, char* argv[])
{
    unsigned char color = k_getcol();

    hires = argc < 2;
    if (argc > 2 || (argc == 2 && strcmp(argv[1], "-t"))) {
        printf("chess: %s\nusage: chess [-t]\n", argv[argc - 1]);
        return 1;
    }
    open_page();
    new_game();
    play();
    TMRCTL = 0;
    KEYLAT = 0;
    k_text();
    k_setcol(color);
    k_cls();
    return 0;
}
