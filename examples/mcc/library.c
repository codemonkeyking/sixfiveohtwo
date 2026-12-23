/* library.c: string.h, stdlib.h, file streams, sprintf, field widths and the
 * memory manager (ADR 0090). It writes and removes out.txt and new.txt in the
 * current directory. */
#include <stdio.h>
#include <string.h>
#include <stdlib.h>
#include <go65.h>

int main(void)
{
    char buf[40];
    char big[10];
    FILE* f;
    int n;

    printf("widths %02X %04X %2d %4d|%5s|%c|%3c|%x|%X\n", 10, 10, 300, -5, "ab", 122, 65, 255, 255);

    strcpy(buf, "ab");
    strcat(buf, "cd");
    printf("%s %d %d %d %d\n", buf, strlen(buf), strcmp("ab", "ac") < 0, (int)(strchr(buf, 'c') - buf), (int)(strstr(buf, "bc") - buf));
    printf("none %d %d\n", strcmp("b", "a") > 0, strstr(buf, "zz") == 0);
    memset(big, 'x', 4);
    big[4] = 0;
    memcpy(big + 1, "yz", 2);
    printf("mem %s\n", big);
    sprintf(buf, "%s-%04X", "id", 255);
    printf("sprintf %s %d\n", buf, strlen(buf));

    f = fopen("out.txt", "w");
    fprintf(f, "n=%d\n", 42);
    fputs("two", f);
    fputc('!', f);
    fclose(f);
    f = fopen("out.txt", "r");
    n = fread(buf, 1, 30, f);
    fclose(f);
    buf[n] = 0;
    printf("read %d [%s]\n", n, buf);
    rename("out.txt", "new.txt");
    printf("renamed %d\n", fopen("out.txt", "r") == NULL);
    printf("removed %d\n", remove("new.txt"));
    printf("missing %d\n", fopen("nosuch.txt", "r") == NULL);

    strcpy(buf, "bank");
    mm_stash(buf, 2, 0, 5);
    memset(buf, 0, 10);
    mm_fetch(buf, 2, 0, 5);
    printf("bank %s\n", buf);
    printf("before exit\n");
    exit(0);
    printf("after exit\n");
    return 0;
}
