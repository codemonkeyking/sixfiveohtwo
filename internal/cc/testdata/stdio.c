/* stdio.c: files through stdio over the OS syscalls, for the c-programs
 * feature. */

#include <errno.h>
#include <stdio.h>
#include <stdlib.h>

int main(void)
{
    char line[16];
    char* heap;
    FILE* f = fopen("t.txt", "w");
    fputs("abc\n", f);
    fclose(f);
    f = fopen("t.txt", "r");
    fgets(line, sizeof line, f);
    fclose(f);
    printf("got %s", line);
    heap = malloc(1000);
    f = fopen("nope", "r");
    printf("%d %d %d %d\n", f == NULL, errno == ENOENT, _oserror, heap != NULL);
    free(heap);
    return 0;
}
