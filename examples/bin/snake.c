/* snake.c: a text-mode snake game in C through six.h (ADR 0071).
 *
 * Run it from the OS shell as `snake`. Steer with the arrow keys or
 * WASD, eat the * to grow, and stay off the # walls and your own body.
 * The first key starts the game. Return plays again after GAME OVER, and
 * Esc or q returns to the shell.
 *
 * Each tick moves one cell, shows it with k_frame(), then waits with
 * k_wait() and takes a key at a second k_frame(). The host sleeps off the
 * wait inside that second k_frame(), after the move is already on screen,
 * so the player never sees a stale page and a key pressed during the wait
 * turns the next step. The wait starts at 8 jiffies
 * (1/60 s each) and drops by one for every 5 foods, down to 3. Text
 * cells are about twice as tall as wide, so a vertical move waits twice
 * as long, which keeps the speed on screen even.
 *
 * Food plays a note and a crash makes noise, on voice 1 of the sound device
 * (ADR 0121).
 *
 * The game keeps its own grid and a ring of body cells, so it never
 * reads the screen back. The text page is 80x24: the score is on row 0,
 * the walls are on rows 1 and 23 and columns 0 and 79. */

#include <six.h>

#define COLS     80
#define ROWS     24
#define RING     2048           /* more than the 78x21 cells inside the walls */
#define START_X  40
#define START_Y  12
#define SLOW     8
#define FAST     3

#define EMPTY    0
#define SOLID    1              /* wall or body */
#define FOOD     2

/* PACKCOL colors: (foreground << 4) | background, on the default palette. */
#define C_WALL   0x70
#define C_BODY   0xA0
#define C_HEAD   0xF0
#define C_FOOD   0x90
#define C_TEXT   0xB0

#define FADE     0x07           /* SNDAD: up at once, gone in a quarter second */
#define EATEN    1552           /* the period of E5, 659 Hz */
#define CRASH    4000

#define KEY_ESC  0x1B
#define KEY_RET  0x0D

static unsigned char grid[ROWS][COLS];
static unsigned char ringx[RING];
static unsigned char ringy[RING];
static unsigned head;           /* ring index of the head */
static unsigned tail;           /* ring index of the tail */
static unsigned char hx, hy;    /* head cell */
static signed char dx, dy;      /* heading */
static signed char ldx, ldy;    /* direction of the last move */
static unsigned score;
static unsigned char delay;     /* jiffies per tick */

/* Write ch in color at column x, row y. */
static void cell(unsigned char x, unsigned char y, char ch, unsigned char color)
{
    k_plot(x, y);
    k_setcol(color);
    k_chrout(ch);
}

/* Start a sound that fades by itself: a note for food, noise for a crash.
 * Another call cuts it off. */
static void sound(unsigned char wave, unsigned period)
{
    SNDCTL = wave;
    SNDPER = period;
    SNDAD = FADE;
    SNDSR = 0;
    SNDCTL = wave | SNDGATE;
}

/* Write n in decimal at the cursor. */
static void number(unsigned n)
{
    char digits[5];
    unsigned char i = 0;
    do {
        digits[i++] = (char)('0' + n % 10);
        n /= 10;
    } while (n);
    while (i) {
        k_chrout(digits[--i]);
    }
}

static void draw_score(void)
{
    k_plot(0, 0);
    k_setcol(C_TEXT);
    k_print("SCORE ");
    number(score);
}

static void put_food(void)
{
    unsigned char x, y;
    do {
        x = (unsigned char)(k_rnd() % 78 + 1);
        y = (unsigned char)(k_rnd() % 21 + 2);
    } while (grid[y][x] != EMPTY);
    grid[y][x] = FOOD;
    cell(x, y, '*', C_FOOD);
}

/* Blank page: score, walls, and a three-cell snake facing right. */
static void new_game(void)
{
    unsigned char i;

    k_mfill(grid, EMPTY, sizeof grid);
    k_cls();
    score = 0;
    delay = SLOW;
    draw_score();
    for (i = 0; i < COLS; ++i) {
        grid[1][i] = grid[ROWS - 1][i] = SOLID;
        cell(i, 1, '#', C_WALL);
        cell(i, ROWS - 1, '#', C_WALL);
    }
    for (i = 2; i < ROWS - 1; ++i) {
        grid[i][0] = grid[i][COLS - 1] = SOLID;
        cell(0, i, '#', C_WALL);
        cell(COLS - 1, i, '#', C_WALL);
    }
    for (i = 0; i < 3; ++i) {
        ringx[i] = START_X - 2 + i;
        ringy[i] = START_Y;
        grid[START_Y][START_X - 2 + i] = SOLID;
        cell(START_X - 2 + i, START_Y, i == 2 ? '@' : 'o', i == 2 ? C_HEAD : C_BODY);
    }
    tail = 0;
    head = 2;
    hx = START_X;
    hy = START_Y;
    dx = ldx = 1;
    dy = ldy = 0;
}

/* Turn on a steering key unless it reverses the heading. Returns 1 for a
 * quit key. */
static unsigned char steer(unsigned char key)
{
    signed char nx = 0, ny = 0;

    switch (key) {
    case KEY_ESC:
    case 'q':
        return 1;
    case 0x08:
    case 'a':
        nx = -1;
        break;
    case 0x15:
    case 'd':
        nx = 1;
        break;
    case 0x10:
    case 'w':
        ny = -1;
        break;
    case 0x0E:
    case 's':
        ny = 1;
        break;
    default:
        return 0;
    }
    if (nx != -ldx || ny != -ldy) {
        dx = nx;
        dy = ny;
    }
    return 0;
}

/* Take the key latched at the last k_frame(). Returns 1 for a quit key. */
static unsigned char take_key(void)
{
    unsigned char key = KEYLAT & 0x7F;
    KEYLAT = 0;
    return steer(key);
}

/* Move one cell. Returns 0 when the head hits a wall or the body. */
static unsigned char step(void)
{
    unsigned char nx = hx + dx;
    unsigned char ny = hy + dy;
    unsigned char ate = grid[ny][nx] == FOOD;

    if (!ate) {
        /* The tail leaves first, so the head may take its cell. */
        unsigned char tx = ringx[tail];
        unsigned char ty = ringy[tail];
        grid[ty][tx] = EMPTY;
        cell(tx, ty, ' ', C_TEXT);
        tail = (tail + 1) & (RING - 1);
    }
    if (grid[ny][nx] == SOLID) {
        return 0;
    }
    ldx = dx;
    ldy = dy;
    cell(hx, hy, 'o', C_BODY);
    head = (head + 1) & (RING - 1);
    ringx[head] = nx;
    ringy[head] = ny;
    hx = nx;
    hy = ny;
    grid[ny][nx] = SOLID;
    cell(nx, ny, '@', C_HEAD);
    if (ate) {
        ++score;
        sound(SNDPUL, EATEN);
        draw_score();
        if (score % 5 == 0 && delay > FAST) {
            --delay;
        }
        put_food();
    }
    return 1;
}

int main(void)
{
    unsigned char key;
    unsigned frames;

    k_text();
    for (;;) {
        new_game();
        KEYLAT = 0;
        /* The first key starts the game; the frames waited seed the food. */
        frames = 0;
        while (!(KEYLAT & 0x80)) {
            k_frame();
            ++frames;
        }
        RNDSEED = frames;
        key = KEYLAT & 0x7F;
        KEYLAT = 0;
        if (steer(key)) {
            break;
        }
        put_food();
        for (;;) {
            /* Show the move just made, then wait. The host sleeps off the
             * wait at the next k_frame(), so the player sees every move
             * as it happens and a key pressed during the wait turns the
             * very next step. */
            k_frame();
            if (take_key()) {
                k_cls();
                return 0;
            }
            k_wait(dy ? delay * 2 : delay);
            k_frame();
            if (take_key()) {
                k_cls();
                return 0;
            }
            if (!step()) {
                break;
            }
        }
        k_plot(0, 0);
        k_setcol(C_TEXT);
        draw_score();
        sound(SNDNOI, CRASH);
        k_print("  GAME OVER");
        do {
            key = k_rdkey();
            if (key == KEY_ESC || key == 'q') {
                k_cls();
                return 0;
            }
        } while (key != KEY_RET);
    }
    k_cls();
    return 0;
}
