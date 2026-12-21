# Tasks

## 1. Key path

- [x] 1.1 Map `fyne.KeyTab` to `0x09` in `KeyByte` (`internal/display/window/window.go`) and update its doc comment.
- [x] 1.2 Add a `KeyByte` unit test for Tab.

## 2. Tab in vi

- [x] 2.1 In `ins_key` (`examples/bin/vi.asm`), handle `$09`: return in replace mode; otherwise `colcalc`, then insert `4 - (COLN AND 3)` spaces with `insa`, stopping on carry.
- [x] 2.2 Check the cursor, `LINE`/dirty state, and redraw match what `ik_put` does for a typed character.

## 3. Verify and document

- [x] 3.1 Add vi scenarios under `features/` for Tab at column 0, mid-stop, on a stop, and in replace mode.
- [x] 3.2 Update the Edit card on `docs/deck/slides/vi.html` (and `viinside` if affected); fix the line count if it changes; republish the deck artifact with only the changed slides.
- [x] 3.3 Run `make test`, `make lint`, and `make bdd`.
