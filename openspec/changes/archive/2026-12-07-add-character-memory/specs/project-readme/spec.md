# Spec Delta

## ADDED Requirements

### Requirement: README names the text page
The README MUST state that an 80×24 packed glyph-and-color page occupies `$0400`–`$12FF` and MUST name `text.js` as the host helpers for that page.

#### Scenario: Text page in the README
- **WHEN** a reader looks for where screen memory lives
- **THEN** the README names `$0400`–`$12FF` and `text.js`

## MODIFIED Requirements

### Requirement: README describes public layout
The README MUST name `index.js`, `monitor.js`, `cpu.js`, the `cpu/` instruction modules, and `text.js` as the public layout.

#### Scenario: Layout
- **WHEN** a reader looks for where code lives
- **THEN** the README names the session, monitor, processor entry, instruction modules, and text-page helpers
