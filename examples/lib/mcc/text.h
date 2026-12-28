/* text.h (ADR 0179): fast text on the hires pages, in text.asm.
 * docs/text-h.md describes it. */

void text_load(void);
void text_paper(unsigned char color);
void text_over(void);
void text_keys(unsigned char color);
void text_put(unsigned x, unsigned char y, const char* s, unsigned char color);
unsigned text_width(const char* s);
