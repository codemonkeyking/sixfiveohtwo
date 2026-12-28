# text.h

`#include <text.h>` writes text on the hires pages, 26 times as fast as `k_hchar` ([ADR 0179](adr/0179-fast-hires-text.md)). `rails` writes with it.

```c
#include <six.h>
#include <text.h>

text_load();
text_paper(0);
text_put(8, 4, "Score 100", 15);
```

| Function | What it does |
| --- | --- |
| `text_load()` | Prepares the font. Call it once before the others, and again after a change of a glyph in bank 1. It takes a sixth of a second |
| `text_put(x, y, s, color)` | Writes a string on the page of `BANKSEL`, with its top left corner at any `x` and `y`. A character that does not fit in the row whole is left out, and so is everything when `y` is over 192 |
| `text_paper(color)` | From now on text covers what is below it with this color |
| `text_over()` | From now on text leaves the picture between its letters, as at the start |
| `text_keys(color)` | From now on what stands in braces has this color, and the braces do not show: `"{M}ove"`. 0 writes braces again |
| `text_width(s)` | How many pixels wide a string is, without the braces of keys. `320 - text_width(s)` is where one starts that ends at the right edge |

A line of 40 characters takes about 5,500 cycles, a third of a tick. A change of the paper, or over a picture of the color, takes about 200 more. A program that writes in many colors is quickest on paper, where the color of the text costs nothing.

The library uses `$AE00`–`$DDFF` of bank 1, and colors 254 and 255 cannot be the paper or the color of a text. Do not call it from an interrupt handler.
