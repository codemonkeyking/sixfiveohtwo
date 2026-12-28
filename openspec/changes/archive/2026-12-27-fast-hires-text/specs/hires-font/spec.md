# Spec Delta

## ADDED Requirements

### Requirement: C programs write fast text with text.h
After `text_load`, `text_put(x, y, s, color)` of `<text.h>` MUST write a string on the page of `BANKSEL` with the pixels that `HCHAR` draws, over the picture, or after `text_paper(color)` on that color. Colors 254 and 255 are excepted. A character that does not fit in its row whole, and a text that starts below row 192, MUST be left out.

#### Scenario: The same pixels
- **WHEN** all characters are written with `text_put` on one page and with `k_hchar` on the other
- **THEN** the pages are equal, on paper and over a picture

### Requirement: Fast text is fast
`text_put` MUST write a line of 40 characters on paper in at most 5,600 cycles, a third of a tick.

#### Scenario: A line
- **WHEN** the timer counts the cycles of a line of 40 characters
- **THEN** they are fewer than 5,600

### Requirement: Keys in a text stand out
After `text_keys(color)`, what stands in braces MUST have that color, and the braces MUST not show, neither on the page nor in `text_width`.

#### Scenario: A key
- **WHEN** `{M}ove` is written after `text_keys(4)`
- **THEN** the page has `Move` with the `M` in color 4
