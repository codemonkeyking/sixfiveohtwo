# Spec Delta

## ADDED Requirements

### Requirement: Both hosts pass the same features
Every scenario under `features/` MUST pass on the Go host and on the Rust host. A step that a runner does not know MUST fail its scenario.

#### Scenario: All features
- **WHEN** `make bdd` and `make rust` run
- **THEN** both run the same number of scenarios and exit with 0

#### Scenario: Failing step
- **WHEN** a step does not hold on the Rust host
- **THEN** `make rust` exits non-zero and names the file, the scenario and the step

### Requirement: Both runners read the features alike
The two runners MUST take the same scenarios, steps and doc strings from the feature files.

#### Scenario: Outline
- **GIVEN** a scenario outline with a background and an example whose cell holds `\n`
- **WHEN** both runners read it
- **THEN** both have the same steps with the same text

#### Scenario: Unknown line
- **WHEN** a feature file holds a line that the Rust runner does not know
- **THEN** the run fails and names the file and the line
