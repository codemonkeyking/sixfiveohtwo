/* records.c - a list of structs, turned round and searched. */
#include <stdio.h>
#include <stdlib.h>

struct record {
    struct record* next;
    int key;
    unsigned char kind;
};

struct record pool[40];

struct record* turn(REGISTER struct record* p)
{
    REGISTER struct record* done = 0;
    REGISTER struct record* next;

    while (p != 0) {
        next = p->next;
        p->next = done;
        done = p;
        p = next;
    }
    return done;
}

int run(void)
{
    REGISTER struct record* p;
    struct record* first = 0;
    REGISTER int sum = 0;
    REGISTER unsigned char i;

    for (i = 0; i < 40; ++i) {
        p = &pool[i];
        p->next = first;
        p->key = i * 3;
        p->kind = i & 3;
        first = p;
    }
    first = turn(first);
    for (p = first; p != 0; p = p->next) {
        if (p->kind == 2 && p->key > 30) {
            sum += p->key;
        }
    }
    return sum;
}

int main(int argc, char* argv[])
{
    int times;
    int result = 0;

    for (times = argc > 1 ? atoi(argv[1]) : 1; times > 0; --times) {
        result = run();
    }
    printf("%d\n", result);
    return 0;
}
