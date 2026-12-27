/* stdio.h for mcc (ADR 0086, 0090): console output and file streams, in stdio.asm. */

/* NULL is 0, known to the lexer (ADR 0093). */

struct mcfile;
typedef struct mcfile FILE;

int putchar(int c);
int puts(char* s);
int printf(char* fmt, ...);
int fprintf(FILE* f, char* fmt, ...);
int sprintf(char* buf, char* fmt, ...);
FILE* fopen(char* path, char* mode);
int fclose(FILE* f);
int fread(void* buf, int size, int n, FILE* f);
int fwrite(void* buf, int size, int n, FILE* f);
int fgetc(FILE* f);
char* fgets(char* s, int n, FILE* f);
int fputc(int c, FILE* f);
int fputs(char* s, FILE* f);
FILE* mcstdin(void);
FILE* mcstdout(void);
FILE* mcstderr(void);
int remove(char* path);
int rename(char* oldpath, char* newpath);
