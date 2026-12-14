## 1. Reference model and fit

- [x] 1.1 In `internal/computer/orbits_model_test.go`, drop Mercury and Venus, add Uranus and Neptune (radius, 16-bit-fraction steps, start phases at 1977-08-20), and make the flyby loop cover four planets
- [x] 1.2 Extend `TestOrbitsFit` to fit the launch velocity and the Jupiter, Saturn, Uranus and Neptune turns in the order from the design, and print the constant block
- [x] 1.3 Run `ORBITS_FIT=1` and record encounter years and the post-Neptune speed; if a window cannot be met, adjust the spec as the design says

## 2. orbits.asm

- [x] 2.1 Remove Mercury and Venus; change the scale constants to 17/21/39/52/74/93 and `VSCALE` to 17; update the header comments
- [x] 2.2 Add Uranus and Neptune: color, SETPAL alpha `$80`, disk radius, 16-bit-fraction phase and step, draw call
- [x] 2.3 Replace the Jupiter/Saturn flyby code with a loop over a four-planet table; paste the fitted constants
- [x] 2.4 Retune Earth's and every planet's step so a year is about one minute; update the step comments

## 3. Tests

- [x] 3.1 Update `internal/computer/computer_test.go` and the model-based tests for the spec scenarios: inner planets gone, four encounters, Neptune on screen, outbound speed, no pixel jump, trail coverage, frame cost, one turn per planet, slow-planet periods
- [x] 3.2 Keep the `examples/orbits.asm` coverage and frame-cycle test bounds true after the retime

## 4. Docs

- [x] 4.1 Update the `orbits` rows in `README.md` and `docs/kernal.md`
- [x] 4.2 Update `docs/deck/slides/examples.html` and `next.html` (Voyager 2, Uranus and Neptune); check `glance` counts. Do not republish the deck without asking

## 5. Verify

- [x] 5.1 Run `make test`, `make lint`, and `make bdd`
