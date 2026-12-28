# 184. Start jobs without a runner again

Date: 2026-12-27

## Status

Accepted

## Context

Now and then GitHub has no macOS runner for the job `macos` ([ADR 0163](0163-macos-in-ci.md)). It cancels the job after 15 minutes without a step, and the run is red although nothing is wrong. That was so in three runs of 2026-12-27, two of them on `main`. Started again by hand on the same evening, two of the three jobs had a runner within two minutes; the third waited longer.

## Decision

- **A workflow of its own runs after the checks** and starts the failed jobs again when none of them had begun a step. `run_attempt` limits this to two more attempts.
- **When a job failed in a step, nothing starts again.** The run stays red anyway, and a flaky test shall not be hidden.
- **`scripts/rerun.sh` decides**, from lines with the conclusion, the number of steps and the name of each job, so that a test can ask it as it asks `gates.sh`.
- **It may write to the actions, so it runs the code of `main` only.** A `workflow_run` starts with the workflow and the checkout of the default branch, and takes nothing from the pull request but the number of the run.
- Rejected: `macos` only on `main`, as a break would show after the merge; an Intel runner, as the app is for arm64; and a runner of our own, which would run the code of strangers.

## Consequences

- It works from the moment it is on `main`, not in the pull request that adds it.
- A run without a runner is red for 15 minutes until the job starts again.
- GitHub may not report the end of an attempt that a workflow started. Then there is one more attempt and not two.
