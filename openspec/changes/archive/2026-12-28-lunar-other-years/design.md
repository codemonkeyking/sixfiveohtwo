# Design

## Context

Only `draw_goat`, the character `sheep` in `couplet` and one `say` in `draw_square` depend on the year. The image has 24 KB of the 45 KB from `$0A00` to `$BAFF`, before its zeroed data. The square is drawn once, behind closed doors, so the animal costs nothing in a pass. The clock is `RTCSNAP` and its fields; `Show::with_args` gives a test its date and arguments.

## Goals / Non-Goals

**Goals:** the goat of 2027 stays the same picture, pixel for pixel.

**Non-Goals:** computing the calendar; other tunes, colors or elements (the "fire horse") for each year; changing the wishes in the couplet.

## Decisions

- **Rule for the year.** The festival lasts until the Lantern Festival, day 15, so a card is still right then. After it the next year is the useful one. Taking the calendar year instead would show an old card from March to December.
- **A byte for each date.** The new year falls between January 21 and February 20, so the table has days after January 20. The table ends at 2060, which is 35 bytes. A calculation needs the moon and the sun, far more code than it saves.
- **Where the dates are from.** The Chinese calendar of the system's ICU gave them while planning (list below). The tables of the Hong Kong Observatory are the second source, checked before the table is written.
- **Animals are data.** `animals.h` has a list of shapes for each: polygon, oval, filled oval, disc or box, in gold or red, with signed bytes around the center as `shape_fill` takes them. One routine draws a list and calls `play()` between shapes. Twelve functions like `draw_goat` would each repeat calls with five arguments, which are long in mini-C. The goat moves into a list first, with a test that its pixels stay.
- **Characters** are strokes as before, simplified like the others: 鼠牛虎兔龙蛇马羊猴鸡狗猪.
- **Greeting.** "2027 Year of the Goat" and below it "Lunar New Year: Feb 6 - 20", the days of the festival. The second line has at most 30 characters; one of 32 touched the string of the lanterns.
- **Tests.** The choice of the year is a function of year, month and day, tested in C with `make tdd`. Pictures, arguments and messages are tested from Rust. Whether an animal looks like one is judged from screenshots.

Dates (month/day): 2026 2/17, 2027 2/6, 2028 1/26, 2029 2/13, 2030 2/3, 2031 1/23, 2032 2/11, 2033 1/31, 2034 2/19, 2035 2/8, 2036 1/28, 2037 2/15, 2038 2/4, 2039 1/24, 2040 2/12, 2041 2/1, 2042 1/22, 2043 2/10, 2044 1/30, 2045 2/17, 2046 2/6, 2047 1/26, 2048 2/14, 2049 2/2, 2050 1/23, 2051 2/11, 2052 2/1, 2053 2/19, 2054 2/8, 2055 1/28, 2056 2/15, 2057 2/4, 2058 1/24, 2059 2/12, 2060 2/2.

## Risks / Trade-offs

- [An animal cannot be told from another at 100 pixels] → each has one feature that is exaggerated (ears, snout, comb, tail, stripes), and all twelve are looked at side by side.
- [A shape list draws outside the disc or over the couplet] → a test compares the pixels outside the disc between years; only the greeting and the first character may differ.
- [After 2060 the card stops] → the message names the years it knows, and the table takes one byte a year.
