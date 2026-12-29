# Tasks

## 1. The year

- [x] 1.1 Compare the dates in design.md with the Hong Kong Observatory's tables for 2026–2060, and note the source in a comment at the table; done when all 35 agree or a difference is explained
- [x] 1.2 `examples/test/lunar_test.c`: failing tests of the year for a date (before, first day, day 15, day 16, a leap year, before and after the table) and of the animal for a year; see them fail with `make tdd T=test/lunar_test.c`
- [x] 1.3 The table and the choice of the year in `lunar.c`; 1.2 passes

## 2. The goat as data

- [x] 2.1 A test in `crates/examples/tests/all/lunar.rs` that pins the pixels of the disc of 2027, green with `draw_goat`
- [x] 2.2 `examples/lib/lunar/animals.h` with the goat as a list of shapes, and the routine that draws a list; 2.1 stays green

## 3. The other eleven

- [x] 3.1 Failing tests: the cards of 2026 to 2037 have twelve different discs and first characters, with the same pixels elsewhere below the greeting
- [x] 3.2 Eleven characters as strokes, and the couplet by the year; the character part of 3.1 passes
- [x] 3.3 Rat, ox, tiger, rabbit, dragon and snake; look at each with `six -headless -screenshot`
- [x] 3.4 Horse, monkey, rooster, dog and pig; look at all twelve side by side; 3.1 passes

## 4. Greeting and argument

- [x] 4.1 Failing Rust tests: `2030` as an argument shows another card than the clock's; `2061`, `goat`, two arguments and a clock at 2060-12-24 print the value, return 1 and leave the text page and the sound alone
- [x] 4.2 The greeting with date and animal, and the argument; 4.1 passes, and a screenshot of 2029, the longest, shows the text clear of the lanterns' string
- [x] 4.3 `README.md`, `docs/c.md` and the head comment of `lunar.c` describe the years and the argument; `lunar 2030` runs as written there
- [x] 4.4 The greeting shows the days of the festival, as "Feb 6 - 20" or "Jan 26 - Feb 9"; tests in `lunar_test.c` first, and screenshots of 2027 and 2053, the longest

## 5. Together

- [x] 5.1 ADR 0198 (rule for the year, table, animals as data) and its row in `docs/adr/README.md`; the purpose in `openspec/specs/lunar-new-year-card/spec.md` no longer says 2027
- [x] 5.2 Slides `examples`, `next` and the ADR count on `glance`; publish the changed files and check the published version
- [x] 5.3 `make check` passes, with the tests of tunes, passes and keys unchanged
