# Spec Delta

## ADDED Requirements

### Requirement: Text in panels
After `text_panel(y, lines, paper)` of `<text.h>` has cleared that many lines from row `y` on, `text_line(n, s, color)` MUST make line `n` show only that text, and `text_right(n, s, color)` MUST write at its right end over what is there.

#### Scenario: A line is replaced
- **WHEN** line 0 is written twice, and then a text at its right end
- **THEN** it shows the second text on the left and the third on the right

### Requirement: Small letters
`text_small(x, y, s, color)` MUST write capital letters and digits of 3 by 5 pixels, 4 columns apart, over the picture. Small letters MUST look like capitals, and other characters MUST be blank.

#### Scenario: A name on a map
- **WHEN** a program writes `Ab-1` with `text_small`
- **THEN** the page has the pixels of `AB 1`, and the picture between them
