/* stdlib.h for mcc (ADR 0090, ADR 0166): exit, numbers and the heap, in stdlib.asm. */

void exit(int status);
int atoi(char* s);
void* malloc(unsigned n);
void* calloc(unsigned n, unsigned size);
void free(void* p);
