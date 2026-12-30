# railroad-tower Specification

## Purpose

`tower` shows what happens on a model railroad behind the DCC port, and answers with rules that its owner writes.

## Requirements

### Requirement: What is shown
The page MUST show the power of the track, up to 32 turnouts with their state, the last seven events with the newest at the end, the number of errors, and whether `tower` sends. The power MUST be what the port tells. On a line with packets the track MUST count as having power while they come, and as having none after a second without any.

#### Scenario: A turnout
- **WHEN** turnout 12 is thrown
- **THEN** the page shows turnout 12 as thrown, and the power as on

#### Scenario: Silence
- **GIVEN** a line with packets, and the power is shown as on
- **WHEN** no packet comes for a second
- **THEN** the page shows the power as off

### Requirement: A file of rules
`tower file` MUST read one rule a line, `when` a condition `then` an action, without regard to case, and skip empty lines and those that begin with `#`. A line that is no rule MUST end the program with its number and what is wrong. It takes up to 64 rules.

#### Scenario: A word that is wrong
- **GIVEN** the third line is `when turnout 12 open then stop`
- **WHEN** the operator enters `tower yard.rules`
- **THEN** it prints `yard.rules:3: a turnout is thrown or closed`, and ends with status 1

### Requirement: Conditions and actions
A condition MUST be `turnout n thrown|closed` or `power on|off`, and an action `turnout n thrown|closed`, `stop` for all engines, or `show "text"`. Rules with the same condition MUST be carried out in the order of the file. The output of a turnout MUST go off a tenth of a second after it went on.

#### Scenario: One after the other
- **GIVEN** `when turnout 12 thrown then turnout 13 closed` and `when turnout 12 thrown then show "Branch line"`, with `-s`
- **WHEN** turnout 12 is thrown
- **THEN** turnout 13 is closed, and the page shows `Branch line`

### Requirement: An action that comes later
Any action MAY end with `after t`, and MUST then be carried out `t` seconds after its condition, from 0.1 to 60 in steps of 0.1. Everything else MUST go on meanwhile. Up to 16 actions can wait; one more MUST be dropped, and the page MUST say so.

#### Scenario: Five seconds later
- **GIVEN** `when turnout 12 thrown then turnout 13 closed after 5`, with `-s`
- **WHEN** turnout 12 is thrown
- **THEN** turnout 13 is closed after five seconds

### Requirement: Nothing is sent without -s
Without `-s`, `tower` MUST NOT send anything, whatever rules and keys say. It MUST show what it would have sent, marked as not sent.

#### Scenario: Only watching
- **GIVEN** `tower yard.rules` with a rule for turnout 12
- **WHEN** turnout 12 is thrown and then the space bar is pressed
- **THEN** the line has got nothing, and the page shows the action as not sent

### Requirement: Rules do not run in circles
A turnout that `tower` moved itself MUST change what is shown but MUST NOT set off a rule. A rule that is carried out eight times within ten seconds MUST be switched off, and the page MUST name its line.

#### Scenario: A device that answers back
- **GIVEN** something on the railroad moves turnout 5 whenever turnout 13 moves, and rules move turnout 13 whenever turnout 5 moves
- **WHEN** turnout 5 is thrown
- **THEN** a rule is switched off after its eighth time

### Requirement: A key stops everything
The space bar MUST switch off all rules and drop what waits. With `-s` it MUST first stop all engines, and then switch off the outputs of turnouts that are on. `g` MUST switch the rules on again and MUST NOT start an engine.

#### Scenario: Stop
- **GIVEN** `tower -s yard.rules`
- **WHEN** the space bar is pressed
- **THEN** the line gets `00 71 71`, and no rule is carried out until `g`

### Requirement: The railroad is missing or ends
Without a line `tower` MUST say to start six with `-dcc`, and end with status 1. When nobody is connected the page MUST say so, and an action that could not be sent MUST be shown as refused. `q` MUST leave at any time, switch outputs off, and put the page of the shell back.

#### Scenario: No line
- **WHEN** the operator enters `tower` in a session without `-dcc`
- **THEN** it prints `tower: no railroad; start six with -dcc`
