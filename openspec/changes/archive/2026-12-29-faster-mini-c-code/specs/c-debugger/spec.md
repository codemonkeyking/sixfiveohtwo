# Spec Delta

## ADDED Requirements

### Requirement: Register variables are shown
The debugger MUST show the value of a `register` variable like that of any other variable in scope, both in the function that is stopped and in the functions that called it.

#### Scenario: In the function that is stopped
- **WHEN** the program stops where `register int i` is 3
- **THEN** `print i` gives `i = 3`

#### Scenario: In a caller
- **WHEN** the program stops in a function with a `register` variable of its own, called by one whose `register int i` is 3
- **THEN** an editor that asks for the variables of the caller gets 3 for `i`
