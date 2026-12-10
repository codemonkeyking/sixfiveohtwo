# Spec Delta

## ADDED Requirements

### Requirement: Go callers import the processor package
Go session, monitor, and tests MUST create a processor and execute bytes through the public Go processor package. Instruction-family packages MUST NOT become that entry point. Node callers MUST still import `cpu.js`.

#### Scenario: Go imports
- **WHEN** a Go test or the Go monitor creates a processor or executes bytes
- **THEN** it imports those operations from the public processor package

#### Scenario: Node imports remain
- **WHEN** the Node session, monitor, unit tests, or step definitions create a processor
- **THEN** they import those operations from `cpu.js`
