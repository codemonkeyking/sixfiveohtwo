# picture-library Specification

## Purpose

Pictures, polygons and strokes that C programs draw on the hires pages with `<pics.h>` and `<shape.h>`.

## Requirements

### Requirement: Pictures are drawn at once
`pic_load(n, packed, attr)` of `<pics.h>` MUST make picture `n` from a packed sprite, and `pic_put(n, x, y)` MUST draw on the page of `BANKSEL` what `k_sprdraw` draws from the same sprite and attributes, also where an edge of the page cuts it.

#### Scenario: The same pixels
- **WHEN** a sprite is drawn in all four directions, and across all four edges, with `pic_put` on one page and `k_sprdraw` on the other
- **THEN** the pages are equal

### Requirement: A row as tall as needed
`pic_tall(n, x, y, rows)` MUST draw the first row of picture `n` in each of so many rows, cut at the edges of the page.

#### Scenario: A pole
- **WHEN** a picture is drawn 60 rows high from row 180 on
- **THEN** its first row is in rows 180 to 199

### Requirement: Polygons from tables of bytes
`shape_fill(points, n, x, y, color)` of `<shape.h>` MUST fill the polygon that `k_fpoly` fills for the same points moved by `x` and `y`, after a multiplication by the size of `shape_size` in sixteenths. For more than 16 points it MUST return 255 and draw nothing.

#### Scenario: Larger and turned
- **WHEN** a polygon is drawn in size 32 and in size -24
- **THEN** it is twice as large, and one and a half times as large and turned by half a circle

### Requirement: Strokes from a table
`shape_stroke(s, x, y, color)` MUST draw one stroke three pixels wide between two places of a table, and return the place of the next one, or 0 at the 255 of its end.

#### Scenario: A character
- **WHEN** a program calls it until it returns 0
- **THEN** the page has all strokes of the table
