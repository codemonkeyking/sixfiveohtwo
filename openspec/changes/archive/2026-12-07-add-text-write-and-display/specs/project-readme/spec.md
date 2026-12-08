# Spec Delta

## ADDED Requirements

### Requirement: README names the display and Lorem example
The README MUST name `display.js` as the terminal formatter for the text page and MUST name `examples/lorem.js` as a colored Lorem Ipsum sample.

#### Scenario: Display and example in the README
- **WHEN** a reader looks for how to see the text page
- **THEN** the README names `display.js` and `examples/lorem.js`

### Requirement: README or docs show the memory map
The project MUST document the 64KiB layout, glyphs `$0400`–`$0B7F`, color indices `$D800`–`$DF7F`, and the RGBA table `$E000`–`$E03F`.

#### Scenario: Memory map is documented
- **WHEN** a reader looks for where RAM regions live
- **THEN** `docs/memory-map.md` names `$0400`–`$0B7F`, `$D800`–`$DF7F`, and `$E000`

## MODIFIED Requirements

### Requirement: README describes public layout
The README MUST name `index.js`, `monitor.js`, `cpu.js`, the `cpu/` instruction modules, `text.js`, and `display.js` as the public layout.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the session, monitor, processor entry, instruction modules, text-page helpers, and display formatter
