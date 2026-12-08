# Spec Delta

## MODIFIED Requirements

### Requirement: Kernal text occupies $F800–$FFEF
The map MUST reserve `$F800`–`$FFEF` for kernal text routines. Text-aware user programs MUST still load at `$0C00`. Cursor column `$24`, row `$25`, and packed color `$26` MUST be the kernal zero-page slots. SCROLL MUST be named at `$FFEA`. PLOT MUST be named at `$FFED`. RSCROLL MUST be named at `$FFD5`.

#### Scenario: Program origin stays $0C00
- **WHEN** a reader looks at the memory map
- **THEN** `$0C00` is named for programs and `$F800` is named for kernal text
- **AND** `$FFEA` is named for SCROLL
- **AND** `$FFED` is named for PLOT
- **AND** `$FFD5` is named for RSCROLL
