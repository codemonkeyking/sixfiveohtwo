# Spec Delta

## ADDED Requirements

### Requirement: Home and End are keys
The window and a terminal MUST send Home as `$01` and End as `$05`. In the window Ctrl+A and Ctrl+E MUST send the same bytes.

#### Scenario: Home
- **WHEN** the operator presses Home at the shell prompt
- **THEN** the program that reads keys gets `$01`
