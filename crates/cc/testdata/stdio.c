/* stdio.c: files through stdio over the OS syscalls, for the c-programs
 * feature. */

#include <stdio.h>
#include <string.h>

int main(void)
{
    char line[16];
    int moved;
    int n;
    FILE* f;

    f = fopen("t.txt", "w");
    fputs("abc\n", f);
    fclose(f);
    f = fopen("t.txt", "r");
    n = fread(line, 1, sizeof line - 1, f);
    fclose(f);
    line[n] = 0;
    printf("got %s", line);
    f = fopen("nope", "r");
    printf("%d %d\n", f == NULL, strcmp(line, "abc\n") == 0);
    f = fopen("v.txt", "w");
    fputs("r\n", f);
    fclose(f);
    moved = rename("v.txt", "w.txt");
    printf("ren %d %d\n", moved, rename("v.txt", "x.txt"));
    return 0;
}
