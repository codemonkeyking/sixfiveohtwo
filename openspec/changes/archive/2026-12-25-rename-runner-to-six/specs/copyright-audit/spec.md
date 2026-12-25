# Spec Delta

## MODIFIED Requirements

### Requirement: The audit covers the named sources
The audit MUST cover the 8×8 font table, the masswerk cycle counts, the NMOS decimal-mode behavior, the Apple II, IIe, IIgs and C64 names and addresses, the pinned cc65 build and the `six` C runtime, the functional test ROM, the orbital data and its model, and text copied into docs and the deck. It MUST state any source it could not verify.

#### Scenario: A source cannot be verified
- **WHEN** a source cannot be checked offline or has no findable license
- **THEN** the report says so and recommends a rewrite or removal
