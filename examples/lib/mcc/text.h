/* text.h (ADR 0179): fast text on the hires pages, in text.asm.
 * docs/text-h.md describes it. */

void text_load(void);
void text_paper(unsigned char color);
void text_over(void);
void text_keys(unsigned char color);
void text_put(unsigned x, unsigned char y, const char* s, unsigned char color);
unsigned text_width(const char* s);

/* Panels (ADR 0180), and letters of three columns and five rows. */
void text_panel(unsigned char y, unsigned char lines, unsigned char paper);
void text_line(unsigned char n, const char* s, unsigned char color);
void text_right(unsigned char n, const char* s, unsigned char color);
void text_small(unsigned x, unsigned char y, const char* s, unsigned char color);
