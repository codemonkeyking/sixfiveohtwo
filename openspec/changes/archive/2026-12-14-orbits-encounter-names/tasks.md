# Tasks

## 1. Four-digit year

- [x] 1.1 Change `date` in `examples/orbits.asm` to compute `1977 + MTHI + carry` as 16 bits and draw `YYYY-MM`, starting at x = 256; drop the mod-100 wrap and the two-digit constants
- [x] 1.2 Update `TestOrbitsShowsMissionDate` for `1977-08`, `1980-01`, and `2000-08`, with the seven-character width

## 2. Launch and encounter labels

- [x] 2.1 Add the five-entry name table, the 16-byte label buffer, and `ENCNEW`, `CLRLO`, `CLRHI` as program data; set `ENCNEW` to 5 at start and to `PK + 1` in `fbturn`
- [x] 2.2 After `date` each frame, build `<name> YYYY-MM` from the date digits, draw it at (8, 188) on page 2 with an opaque background, and store the clear time `(MTHI + 1):MTLO`
- [x] 2.3 Each frame, once `MTHI:MTLO` reaches the clear time, draw a blank label and set `CLRHI` to 0
- [x] 2.4 Test the `Launch 1977-08` label on the first frame, and that it is gone at 1 year
- [x] 2.5 Test that each flyby draws its name and the date shown in the lower right, with no pixel left from the earlier label, and that it clears one year later
- [x] 2.6 Test that the four names are drawn once each, in order, over a run to 12.5 years

## 3. Docs and checks

- [x] 3.1 Update the `orbits` card on `docs/deck/slides/examples.html` and the header comment in `examples/orbits.asm`
- [x] 3.2 Run `make test`, `make lint`, and `make bdd`, and check `TestOrbitsFrameFitsOneMinuteYear` still passes
