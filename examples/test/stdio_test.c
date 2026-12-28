/* stdio_test.c: formats and files of <stdio.h>. */

#include "../lib/test/test.h"

#define PATH ".stdio_test"

static char buf[40];

static void formats(void)
{
    sprintf(buf, "%d %u %x %c%%", -5, 65535u, 255, 'z');
    STREQ(buf, "-5 65535 ff z%");
    sprintf(buf, "[%5d][%05d]", 42, 42);
    STREQ(buf, "[   42][00042]");
    sprintf(buf, "[%4s][%s]", "ab", "ab");
    STREQ(buf, "[  ab][ab]");
}

static void writes_and_reads_a_file(void)
{
    FILE* f = fopen(PATH, "w");

    OK(f != NULL);
    fputs("one\n", f);
    fprintf(f, "%d\n", 2);
    EQ(fclose(f), 0);
    f = fopen(PATH, "a");
    fputc('x', f);
    fclose(f);

    f = fopen(PATH, "r");
    STREQ(fgets(buf, 40, f), "one\n");
    EQ(fgetc(f), '2');
    EQ(fread(buf, 1, 10, f), 2);
    EQ(buf[1], 'x');
    EQ(fgetc(f), -1);
    fclose(f);
}

static void a_file_goes_away(void)
{
    EQ(remove(PATH), 0);
    OK(fopen(PATH, "r") == NULL);
    OK(remove(PATH) != 0);
}

int main(void)
{
    RUN(formats);
    RUN(writes_and_reads_a_file);
    RUN(a_file_goes_away);
    return test_end();
}
