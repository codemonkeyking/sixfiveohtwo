/* shape.h (ADR 0180): polygons and strokes from tables of small numbers, in
 * shape.asm. docs/shape-h.md describes it. */

void shape_size(signed char sixteenths);
unsigned char shape_fill(const signed char* points, unsigned char n, int x, int y, unsigned char color);
const unsigned char* shape_stroke(const unsigned char* s, int x, int y, unsigned char color);
