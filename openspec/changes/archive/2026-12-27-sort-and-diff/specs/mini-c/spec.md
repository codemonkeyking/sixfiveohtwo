# Spec Delta

## ADDED Requirements

### Requirement: Blocks from standard input are text
`fread` from `stdin` MUST give a new line for each return, as `fgetc` does.

#### Scenario: Lines from a pipe
- **WHEN** a program reads two lines from a pipe with one `fread`
- **THEN** both end with a new line
