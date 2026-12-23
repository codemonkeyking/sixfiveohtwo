/* pointers.c: *, &, indexing, pointer arithmetic, and sizeof (ADR 0088). */
#include <stdio.h>

void swap(int* a, int* b)
{
    int t = *a;
    *a = *b;
    *b = t;
}

int length(char* s)
{
    int n = 0;
    while (*s++) {
        n++;
    }
    return n;
}

int main(void)
{
    int x = 1;
    int y = 2;
    swap(&x, &y);
    printf("swap %d %d\n", x, y);

    char* s = "hello";
    printf("index %c %c %c\n", s[1], s[4], "world"[0]);
    printf("length %d\n", length(s));

    int v;
    int* a = &v;
    int* b = a + 3;
    printf("diff %d\n", (int)(b - a));
    char* t = s + 2;
    printf("chars %d %c\n", (int)(t - s), *t);
    printf("order %d %d\n", a < b, b <= a);

    *a = 7;
    *a += 5;
    (*a)++;
    printf("through %d %d\n", v, *a);

    char c = 255;
    c++;
    printf("wrap %d\n", c);

    printf("sizeof %d %d %d %d\n", (int)sizeof(int), (int)sizeof(char), (int)sizeof(char*), (int)sizeof v);
    int n = 4;
    printf("noeffect %d %d\n", (int)sizeof(n++), n);
    return 0;
}
