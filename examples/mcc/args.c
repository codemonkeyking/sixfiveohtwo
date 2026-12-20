/* args.c: main(argc, argv) (ADR 0090). Run `./mcc/args.asm one two`. */
#include <stdio.h>

int main(int argc, char* argv[])
{
    int i;

    printf("argc %d\n", argc);
    for (i = 0; i < argc; i++) {
        printf("%s\n", argv[i]);
    }
    return 0;
}
