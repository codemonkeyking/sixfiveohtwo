# Spec Delta

## MODIFIED Requirements

### Requirement: Cited sources are credited in the repo
Each source the audit finds to require attribution MUST be credited where it is used, and in a top-level `NOTICE` file when its license requires a notice.

#### Scenario: Font credit
- **WHEN** `crates/text/src/font.rs` is opened
- **THEN** its header names the font's author, license, and URL
