# Spec Delta

## ADDED Requirements

### Requirement: A queued line may be hidden
The shell MUST run a queued line that starts with a space without showing it.

#### Scenario: The stages of cc
- **WHEN** `cc hi.c` queues its stages
- **THEN** none of their commands is shown
