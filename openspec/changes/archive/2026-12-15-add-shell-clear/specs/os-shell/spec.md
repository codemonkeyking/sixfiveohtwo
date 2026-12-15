## ADDED Requirements

### Requirement: clear blanks the screen
`clear` MUST set palette slot 0 to opaque black and slot 15 to opaque white, MUST restore the hires palette slots 16-255 to their boot gray ramp (slot `i` is `i i i FF`), blank the text page, and show the next prompt on row 0 in white (15) on black (0). Later prompts MUST use the shell color again. While output is redirected to a file or a pipe, `clear` MUST write nothing and leave the screen and palette unchanged.

#### Scenario: Clear after output
- **GIVEN** the screen shows the output of `ls`
- **WHEN** the operator enters `clear`
- **THEN** the screen is blank except for the prompt `/$ ` on row 0

#### Scenario: Redirected clear
- **WHEN** the operator enters `clear > out.txt`
- **THEN** `out.txt` is empty
- **AND** the screen is not cleared

#### Scenario: Colors reset
- **GIVEN** a program redefined palette slots 0 and 15
- **WHEN** the operator enters `clear`
- **THEN** slot 0 is `00 00 00 FF`, slot 15 is `FF FF FF FF`, and slot 200 is `C8 C8 C8 FF`
- **AND** the prompt on row 0 uses color `$F0`
