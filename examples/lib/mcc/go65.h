/* go65.h for mcc (ADR 0090): the memory manager, in go65.asm. The cc65 header
 * of the same name has far more; mcc's own source needs only these. */

unsigned char mm_stash(void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fetch(void* main, unsigned char bank, unsigned off, unsigned len);

/* go65_stat writes the file's modification time to buf as 4 bytes, least
 * significant first, in seconds. It returns 0, or -1 when there is no such file. */
int go65_stat(char* path, unsigned char* buf);

/* go65_queue adds a command line (79 characters at most) for the shell to run
 * when this program returns. It returns 0, or -1 when the queue is full. */
int go65_queue(char* line);
