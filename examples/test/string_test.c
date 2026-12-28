/* string_test.c: the functions of <string.h> and <stdlib.h>. */

#include "../lib/test/test.h"
#include <stdlib.h>

static char buf[16];

static void copies_and_joins(void)
{
    strcpy(buf, "rail");
    strcat(buf, "road");
    STREQ(buf, "railroad");
    EQ(strlen(buf), 8);
    EQ(strlen(""), 0);
}

static void copies_so_many(void)
{
    memset(buf, 'x', 8);
    strncpy(buf, "ab", 4);
    EQ(buf[2], 0);
    EQ(buf[3], 0);
    EQ(buf[4], 'x');
    strncpy(buf, "abcdef", 3);
    EQ(buf[3], 0);
    EQ(buf[2], 'c');
}

static void compares(void)
{
    EQ(strcmp("same", "same"), 0);
    OK(strcmp("abc", "abd") < 0);
    OK(strcmp("abc", "ab") > 0);
    EQ(strncmp("abc", "abd", 2), 0);
    EQ(memcmp("a\0b", "a\0b", 3), 0);
    OK(memcmp("a\0c", "a\0b", 3) > 0);
}

static void finds(void)
{
    char* s = "a/b/c";

    EQ(strchr(s, '/') - s, 1);
    EQ(strrchr(s, '/') - s, 3);
    OK(strchr(s, 'x') == NULL);
    STREQ(strstr(s, "b/"), "b/c");
    OK(strstr(s, "bc") == NULL);
    EQ(strcspn(s, "bc"), 2);
}

static void reads_numbers(void)
{
    EQ(atoi("123"), 123);
    EQ(atoi("-45x"), -45);
    EQ(atoi("x"), 0);
}

static void gives_memory_back(void)
{
    char* a = malloc(100);
    char* b = malloc(100);

    OK(a != NULL && b != NULL);
    OK(b >= a + 100 || a >= b + 100);
    free(a);
    free(b);
    b = malloc(100);
    OK(b == a);
}

int main(void)
{
    RUN(copies_and_joins);
    RUN(copies_so_many);
    RUN(compares);
    RUN(finds);
    RUN(reads_numbers);
    RUN(gives_memory_back);
    return test_end();
}
