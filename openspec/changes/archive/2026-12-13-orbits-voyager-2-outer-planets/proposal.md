## Why

The orbits example shows the inner planets Mercury and Venus, which crowd within 26 px of the Sun, and stops at Saturn. Voyager 2 is the only probe that visited all four giant planets, so flying it through Uranus and Neptune shows the whole Grand Tour in one picture.

## What Changes

- Remove Mercury and Venus: their disks, colors, phases, and steps.
- Add Uranus (19.19 AU, 84.01 yr) and Neptune (30.07 AU, 164.8 yr) as circular orbits at real periods, with half-alpha disks.
- Rescale the square-root map from `31·√r` to `17·√r` px so Neptune's whole orbit fits (Earth 17, Mars 21, Jupiter 39, Saturn 52, Uranus 74, Neptune 93).
- **BREAKING:** Replace Voyager 1 with Voyager 2, launched 1977-08-20 from Earth. Planet longitudes move to that epoch.
- Voyager 2 flies by Sun gravity with fitted patched-conic turns at Jupiter (1979-07-09, 1.89 yr), Saturn (1981-08-26, 4.02 yr), Uranus (1986-01-24, 8.43 yr), and Neptune (1989-08-25, 12.01 yr). It then coasts out of the system.
- Fit the launch velocity and the four turns with `TestOrbitsFit`, and retune Earth's step so a year stays about one minute.
- Update README, `docs/kernal.md`, and the `examples` and `next` deck slides.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `three-body-orbits`: bodies, distance scale, Voyager 2's launch and four encounters, the outbound speed after Neptune, gravity assists at four planets, and the half-alpha planet list.

## Impact

- `examples/orbits.asm`: planet tables, scale constants, phase widths for Uranus and Neptune, flyby loop over four planets, fitted constant block.
- `internal/computer/orbits_model_test.go` and `computer_test.go`: reference model, fit, and orbits scenarios.
- `README.md`, `docs/kernal.md`, `docs/deck/slides/{examples,next}.html`. No kernal, CPU, or ADR change.
