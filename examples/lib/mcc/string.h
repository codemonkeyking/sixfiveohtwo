/* string.h for mcc (ADR 0090): the string and memory functions, in string.asm. */

int strlen(char* s);
char* strcpy(char* dst, char* src);
char* strcat(char* dst, char* src);
int strcmp(char* a, char* b);
int strncmp(char* a, char* b, unsigned n);
char* strncpy(char* dst, char* src, unsigned n);
char* strrchr(char* s, int c);
char* strchr(char* s, int c);
char* strstr(char* hay, char* needle);
void* memcpy(void* dst, void* src, unsigned n);
int memcmp(void* a, void* b, unsigned n);
unsigned strcspn(char* s, char* set);
void* memchr(void* p, int c, unsigned n);
void* memset(void* p, int c, unsigned n);
