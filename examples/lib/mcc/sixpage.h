/* sixpage.h: the functions of six.h that a large program with a hires page needs
 * most, from the same library. mcc takes 254 functions in a program, and six.h
 * declares 55 of them. Include one or the other. */

void k_text(void);
void k_graph(void);
void k_cls(void);
void k_setcol(unsigned char packed);
unsigned char k_getcol(void);
void k_setpal(unsigned char slot, const unsigned char* rgba);
void k_wait(unsigned char jiffies);
void k_frame(void);
unsigned char mm_stash(const void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fetch(void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fill(unsigned char bank, unsigned off, unsigned len, unsigned char value);
unsigned char mm_move(unsigned char bank, unsigned src, unsigned dst, unsigned len);
