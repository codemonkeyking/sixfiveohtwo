/* six.h (ADR 0123): the kernal, hires, sprite, sound and memory manager
 * functions. docs/six-h.md describes each. The code is in six.asm. The names of
 * the registers are macros, which cpp reads from six.def. */

void k_text(void);
void k_graph(void);
void k_bcls(void);
void k_bcopy(void);
void k_cls(void);
void k_scroll(void);
void k_rscroll(void);
void k_chrout(char c);
void k_cout(char c);
void k_plot(unsigned char x, unsigned char y);
void k_setcol(unsigned char packed);
unsigned char k_getcol(void);
void k_setpal(unsigned char slot, const unsigned char* rgba);
void k_getpal(unsigned char slot, unsigned char* rgba);
unsigned char k_rnd(void);
unsigned char k_rdkey(void);
void k_wait(unsigned char jiffies);
void k_frame(void);
void k_hplot(unsigned x, unsigned char y, unsigned char color);
void k_hline(unsigned x, unsigned char y, const void* src, unsigned len);
void k_hchar(unsigned x, unsigned char y, char c);
void k_line(unsigned x0, unsigned char y0, unsigned x1, unsigned char y1, unsigned char color);
void k_wrap(const char* s, unsigned char x, unsigned char y, unsigned char lastcol);
void k_print(const char* s);
void k_printn(const void* buf, unsigned len);
void k_mcopy(void* dst, const void* src, unsigned len);
void k_mfill(void* dst, unsigned char value, unsigned len);
void k_foval(unsigned x, unsigned char y, unsigned char rx, unsigned char ry, unsigned char color);
void k_oval(int x, unsigned char y, unsigned char rx, unsigned char ry, unsigned char color);
void k_rect(int x0, unsigned char y0, int x1, unsigned char y1, unsigned char color);
void k_frect(int x0, unsigned char y0, int x1, unsigned char y1, unsigned char color);
void k_poly(const int* pts, unsigned char n, unsigned char color);
unsigned char k_fpoly(const int* pts, unsigned char n, unsigned char color);
unsigned char k_sprput(unsigned char n, const void* src);
unsigned char k_sprplot(unsigned char n, unsigned char x, unsigned char y, unsigned char color);
unsigned char k_sprdraw(unsigned char n, int x, int y, unsigned char attr);
unsigned char k_sprturn(unsigned char n, unsigned char pic, unsigned char angle);
unsigned char k_trndraw(unsigned char pic, int x, int y, unsigned char attr);
unsigned long k_umul(unsigned a, unsigned b);
long k_smul(int a, int b);
unsigned k_udiv(unsigned long n, unsigned d, unsigned* rem);
int k_sdiv(long n, int d, int* rem);
unsigned k_usqrt(unsigned n);
unsigned char k_wavplay(const char* path);
void k_wavstop(void);
unsigned char mm_stash(const void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fetch(void* main, unsigned char bank, unsigned off, unsigned len);
unsigned char mm_fill(unsigned char bank, unsigned off, unsigned len, unsigned char value);
unsigned char mm_move(unsigned char bank, unsigned src, unsigned dst, unsigned len);
unsigned char mm_copy(unsigned char bank, unsigned src, unsigned char dbank, unsigned dst, unsigned len);
unsigned char mm_rect(unsigned char bank, unsigned off, unsigned stride, unsigned char dbank, unsigned dst, unsigned dstride, unsigned width, unsigned char rows);
unsigned char mm_rectkey(unsigned char bank, unsigned off, unsigned stride, unsigned char dbank, unsigned dst, unsigned dstride, unsigned width, unsigned char rows, unsigned char key);

/* File times and the shell's queue, as in sixsys.h. */
int six_stat(const char* path, unsigned char* buf);
int six_queue(const char* line);
int six_chain(const char* path, const char* line);
