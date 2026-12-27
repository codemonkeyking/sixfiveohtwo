## ADDED Requirements

### Requirement: A chosen start
A person MAY choose a milepost of the railroad's track as the start of new track. The way MUST then start there and be of new pieces only, also to a place that the railroad has, and the next one MUST start where the last one ended.

#### Scenario: A loop is closed
- **GIVEN** a railroad with track between two mileposts
- **WHEN** the person chooses one as the start and builds to the other
- **THEN** a second way of new pieces joins them

### Requirement: Keys
What the panel says about keys MUST show those that can be used in a color that nothing else in the panel has. In the line of a person's turn, moving, building and choosing a start MUST have it only where they can be done.

#### Scenario: No track there
- **GIVEN** the cursor is on land that the railroad has no track to
- **WHEN** the panel is shown
- **THEN** the key to build has the color, and those to move and to choose a start do not
