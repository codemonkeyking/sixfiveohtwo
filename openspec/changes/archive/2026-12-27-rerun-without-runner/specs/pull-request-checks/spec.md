# Spec Delta

## ADDED Requirements

### Requirement: Jobs without a runner start again
When a run of the checks fails and no job that failed had begun a step, its failed jobs MUST be started again, at most twice for a run. When a job failed after it began, nothing MUST be started again. What decides this MUST be the code of `main`, not of the pull request.

#### Scenario: No macOS runner
- **WHEN** `macos` is cancelled without a step and the other jobs pass
- **THEN** `macos` starts again and the others do not

#### Scenario: A test fails too
- **WHEN** `test` fails in a step and `macos` got no runner
- **THEN** nothing starts again
