/* sixsys.h for mcc (ADR 0123): the bank copies, file times and the shell's
 * queue, in sixsys.asm. The compiler tools use it in place of six.h, which
 * declares these too and would add every kernal binding. */

unsigned char mm_stash(const void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fetch(void* main, unsigned char bank, unsigned off, unsigned len);

/* six_stat writes the file's modification time to buf as 4 bytes, least
 * significant first, in seconds. It returns 0, or -1 when there is no such file. */
int six_stat(const char* path, unsigned char* buf);

/* six_queue adds a command line (79 characters at most) for the shell to run
 * when this program returns. It returns 0, or -1 when the queue is full. */
int six_queue(const char* line);

/* six_chain ends this program and starts the image at path in its place, with
 * line as the words of its command, at most 254 characters; a \001 is a space
 * inside a word. The shell sees one program, and the status of the second. It
 * returns only when it cannot load the image, always -1, with all files closed. */
int six_chain(const char* path, const char* line);
