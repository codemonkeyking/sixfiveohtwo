# Design

## Context

`features/` has 29 files with 365 scenarios once the outlines are written out, and 1,480 lines of Go that run them and the c-testsuite. Godog takes 42 s in ten processes; the c-testsuite takes 38 s in one.

## Goals / Non-Goals

**Goals:** the same scenarios, steps and skip list on both hosts.

**Non-Goals:** new scenarios or step texts; shorter skip list.

## Decisions

### 1. Our own reader of feature files

ADR 0133 planned `cucumber`. It brings 148 packages, and runs scenarios as futures on one thread, while ours only compute: ten processes would be needed again. Its parser alone, `gherkin`, brings 64. Our files use a small part of the language: `Feature`, `Background`, `Scenario`, `Scenario Outline` with `Examples`, steps and doc strings. A reader of that part is about 150 lines and refuses any other line. While Go is here, parity compares it with the official parser that Godog uses.

### 2. Threads instead of processes

The Go steps change the working directory, so each scenario needs its own process. The Rust steps use absolute paths, so threads take the next scenario from a counter. A failure is a panic, which names the file, line, scenario and step.

### 3. Steps are a table

A pattern is the text of a step with `{d}` for a decimal number, `{x}` for hex digits, `{w}` for a word and `{s}` for text without quotes. A step that matches no pattern, or two, fails.

### 4. The shell boots when it is first needed

A session owns its computer and its root, so a scenario sets those up first. "Native build is on" after a command is an error.

### 5. Where it runs

The crate is optimized and counts for no coverage, as `examples`. In CI the `rust` job fetches the c-testsuite.

## Risks / Trade-offs

- [A reader of our own may read a file otherwise than Godog] → parity compares every step of every scenario.
- [A step that checks nothing would pass] → faults are put in on purpose, and the scenarios have to fail.
