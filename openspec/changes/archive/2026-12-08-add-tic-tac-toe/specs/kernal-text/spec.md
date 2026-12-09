# Spec Delta

## ADDED Requirements

### Requirement: RND returns the next seed byte
JSR to `$FFE4` MUST update the 16-bit seed in `$0C` (low) and `$0D` (high) and leave a new 8-bit value in A. The same seed MUST yield the same A. It MUST NOT write glyph RAM, color RAM, or palette RAM.

#### Scenario: Known seed is deterministic
- **GIVEN** a computer
- **AND** memory `$0C` is `$01`
- **AND** memory `$0D` is `$00`
- **WHEN** the program JSRs `$FFE4` then RTS from `$0C00`
- **THEN** the accumulator equals the value produced from that seed
- **AND** memory `$0C`/`$0D` is not `$01`/`$00`
- **AND** memory `$0400` is `$00`
