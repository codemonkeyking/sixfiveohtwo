/* pics.h (ADR 0180): pictures of 16 by 16 pixels that are drawn at once, in
 * pics.asm. docs/pics-h.md describes it. */

void pic_load(unsigned char n, const void* packed, unsigned char attr);
void pic_put(unsigned char n, int x, int y);
void pic_tall(unsigned char n, int x, int y, unsigned char rows);
