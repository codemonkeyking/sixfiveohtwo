/* go65.h for mcc (ADR 0090): the memory manager, in go65.asm. The cc65 header
 * of the same name has far more; mcc's own source needs only these. */

unsigned char mm_stash(void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fetch(void* main, unsigned char bank, unsigned off, unsigned len);
