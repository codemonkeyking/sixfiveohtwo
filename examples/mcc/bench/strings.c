/* strings.c - copying, comparing and searching text through pointers. */
#include <stdio.h>
#include <stdlib.h>

char text[80];

void copy(REGISTER char* to, REGISTER const char* from)
{
    while ((*to++ = *from++) != 0) {
    }
}

int compare(REGISTER const char* a, REGISTER const char* b)
{
    while (*a != 0 && *a == *b) {
        ++a;
        ++b;
    }
    return *a - *b;
}

int count(REGISTER const char* p, REGISTER char what)
{
    REGISTER int n = 0;

    for (; *p != 0; ++p) {
        if (*p == what || (*p >= 'A' && *p <= 'Z' && *p + 32 == what)) {
            ++n;
        }
    }
    return n;
}

int run(void)
{
    const char* from = "The quick brown fox jumps over the lazy dog and runs away";

    copy(text, from);
    text[56] = 'z';
    return count(text, 'o') * 100 + count(text, 't') * 10 + (compare(text, from) > 0);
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
