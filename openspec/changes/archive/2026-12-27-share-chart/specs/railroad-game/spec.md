# Spec Delta

## ADDED Requirements

### Requirement: A chart of the shares
The page of the shares MUST show a chart with the price of each railroad at the start of every turn, as a line in its color that ends at a mark for the price of now. Leaving the page MUST show the map again.

#### Scenario: The price of now
- **GIVEN** a railroad has kept the money of a delivery in this turn
- **WHEN** a person opens the page of the shares
- **THEN** the line of that railroad ends one step lower
