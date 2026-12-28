# pics.h

`#include <pics.h>` draws pictures of 16×16 pixels on the hires pages, for games with much that moves ([ADR 0180](adr/0180-pictures-panels-and-outlines.md)). `lunar` and `rails` use it.

```c
#include <six.h>
#include <pics.h>

pic_load(0, art, 0x30);         /* as it is */
pic_load(1, art, 0x31);         /* and mirrored */
pic_put(0, 100, 80);
```

| Function | What it does |
| --- | --- |
| `pic_load(n, packed, attr)` | Makes picture `n` from 128 bytes with two pixels each, as for `k_sprput`. `attr` is that of `k_sprdraw`: the palette row in the high half, 1 for mirrored, 2 for upside down |
| `pic_put(n, x, y)` | Draws picture `n` on the page of `BANKSEL`. Color 0 of the sprite is see-through, and the edges of the page cut the picture |
| `pic_tall(n, x, y, rows)` | Draws the first row of picture `n` again and again, `rows` high: a pole, a rope, a wall |

`k_sprdraw` works out each row when it draws. A picture has its colors and its direction already, so `pic_put` gives the memory manager one command. The price is memory: 256 bytes for each picture in bank 1, from `$4000` on, and a picture of its own for each palette row and direction. There is room for 110 below the fonts of [`<text.h>`](text-h.md), and pictures over 63 lie where `ls` keeps its names, which is free while a program runs.

`k_sprturn` keeps its turned sprites up to `$77FF`, so a program that uses more than the first 14 of those must begin with a higher `n`: turned sprite `t` ends at `$3000 + 288 * (t + 1)`.
