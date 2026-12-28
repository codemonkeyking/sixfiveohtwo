# Spec Delta

## ADDED Requirements

### Requirement: The mouse places the cursor and scrolls
In a window a click with the left button MUST move the cursor of `vi` to the character there, or to the end of its line or the last line when there is none, in every mode. A click on the status row MUST do nothing. The wheel MUST move the view by the rows that it turned, up to the first and the last line, and the cursor only when its line would leave the view; it then keeps its column. In the middle of a command the mouse MUST end that command and change no text.

#### Scenario: Click
- **WHEN** the operator clicks column 2 of row 4 in a file of 40 lines
- **THEN** the cursor is on line 5, column 3

#### Scenario: Scroll past the cursor
- **GIVEN** the cursor is on line 1
- **WHEN** the wheel turns down by 5 rows
- **THEN** the first line on the screen is 6 and the cursor is on it
