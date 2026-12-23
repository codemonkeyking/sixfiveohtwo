/* go65sys.h for mcc (ADR 0123): the bank copies, file times and the shell's
 * queue, in go65sys.asm. The compiler tools use it in place of go65.h, which
 * declares these too and would add every kernal binding. */

unsigned char mm_stash(const void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fetch(void* main, unsigned char bank, unsigned off, unsigned len);

/* go65_stat writes the file's modification time to buf as 4 bytes, least
 * significant first, in seconds. It returns 0, or -1 when there is no such file. */
int go65_stat(const char* path, unsigned char* buf);

/* go65_queue adds a command line (79 characters at most) for the shell to run
 * when this program returns. It returns 0, or -1 when the queue is full. */
int go65_queue(const char* line);
