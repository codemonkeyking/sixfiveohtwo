/* structs.c: struct, union, member access and struct assignment (ADR 0089). */
#include <stdio.h>

struct point {
    int x;
    int y;
};

struct rect {
    struct point a;
    struct point b;
    char tag;
};

union word {
    int whole;
    char part[2];
};

struct point origin = {1, 2};

int area(struct rect *r)
{
    return (r->b.x - r->a.x) * (r->b.y - r->a.y);
}

void move(struct point *p, int dx, int dy)
{
    p->x += dx;
    p->y += dy;
}

int main(void)
{
    struct point p = {3, 4};
    struct point q;
    struct rect r = {{0, 0}, {5, 4}, 'r'};
    union word w;

    q = p;
    q.x = 9;
    move(&p, 10, 20);
    printf("points %d %d %d %d\n", p.x, p.y, q.x, q.y);
    printf("origin %d %d\n", origin.x, origin.y);
    printf("rect %d %c %d\n", area(&r), r.tag, (int)sizeof(struct rect));
    w.whole = 0x1234;
    printf("union %d %d %d\n", w.part[0], w.part[1], (int)sizeof(union word));
    return 0;
}
