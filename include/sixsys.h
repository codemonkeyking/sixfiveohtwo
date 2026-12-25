/* sixsys.h: the few six.h functions the compiler tools use (ADR 0123), so
 * that mcc can build them without the kernal bindings. Include this or six.h,
 * not both. */

#ifndef SIXSYS_H
#define SIXSYS_H

unsigned char __fastcall__ mm_stash(const void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char __fastcall__ mm_fetch(void* main, unsigned char bank, unsigned off, unsigned len);

/* six_stat writes the file's modification time to buf as 4 bytes, least
 * significant first, in seconds. It returns 0, or -1 when there is no such file. */
int six_stat(const char* path, unsigned char* buf);

/* six_queue adds a command line (79 characters at most) for the shell to run
 * when this program returns. It returns 0, or -1 when the queue is full. */
int six_queue(const char* line);

#endif
