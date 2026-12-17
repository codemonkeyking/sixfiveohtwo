# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

1. **Sprites in bank 1.** "create operations to write to a sprite, a sprite is a 16x16 so 256 bytes per sprite" this will be in bank 1 memory. "Allow a draw sprite operation"
2. **Sprite rotation.** Rotate a sprite and provide the result as a rendered image. The rotated image has to stay inside the sprite's size. A 16x16 sprite rotated by a non-right angle spills past its square (the diagonal is about 22.6 px), so the size may need to grow to 24x24, or 576 bytes. Depends on item 1.
3. **Double hi-res.** "a double hi-res at 640x400 mode". 640×400 at 8 bpp is 256 000 bytes, four times a 64KiB aux bank, so the mode needs a pixel depth or bank layout decision (for example 4 bpp is 128 000 bytes, still two banks), and the second hires page, the alpha blend, and HPLOT/HLINE/BCOPY need a plan for it.
4. **Headless go65.** "support a headless mode for the go65 so that the window doesn't need to be displayed when perform headless testing". A launch option that runs the machine without opening the Fyne window, so output can be read from the terminal or a file. Pairs with the `/dev` devices change (`add-dev-std-devices`), and would lift the AGENTS.md limit that `go65` launches cannot be used to look things up while proposing.
