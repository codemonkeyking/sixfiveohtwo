# shape.h

`#include <shape.h>` draws polygons and strokes from tables of small numbers ([ADR 0180](adr/0180-pictures-panels-and-outlines.md)). `lunar` draws its animals and its characters with it.

```c
#include <six.h>
#include <shape.h>

static const signed char roof[] = { -20, 0, 0, -15, 20, 0 };
static const unsigned char seven[] = { 4, 2, 20, 2,  20, 2, 10, 22,  255 };
const unsigned char* s;

shape_fill(roof, 3, 100, 80, 5);
for (s = seven; s; s = shape_stroke(s, 200, 50, 6)) {
}
```

| Function | What it does |
| --- | --- |
| `shape_fill(points, n, x, y, color)` | Fills a polygon of up to 16 points on the page of `BANKSEL`. A point is two signed bytes, right and down from `x`, `y`. Returns 0, or 255 for too many points |
| `shape_stroke(s, x, y, color)` | Draws one stroke of a brush of three pixels, from `s[0]`, `s[1]` to `s[2]`, `s[3]`, counted from `x`, `y` without a sign. Returns the place of the next stroke, or 0 when `s` is at the 255 that ends the table |
| `shape_size(sixteenths)` | How large the next ones are, from -128 to 127. 16 is as in the table, 32 twice as large, and -16 turned by half a circle. The brush stays the same |

`shape_stroke` draws one stroke at a time, so that a program can do something between two, such as play music.
