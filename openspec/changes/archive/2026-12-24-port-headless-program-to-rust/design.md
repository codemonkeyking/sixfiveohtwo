# Design

## Context

`cmd/go65` and `internal/movie` are 1,100 lines of Go with 2,600 lines of tests. About a third of `cmd/go65` serves the window.

## Goals / Non-Goals

**Goals:** a program that can take the Go program's place for every run without a window; a `Launch` that step 7 can add a window to.

**Non-Goals:** new options, other texts, a stand-in for the window.

## Decisions

### 1. The library runs, `main` connects

`crates/go65` has a library and a small `main.rs`. `Launch::parse` turns arguments into a launch, and `Launch::run` takes a `System` with the input, the output, the environment, the clock's sleep and the recorder, so tests replace those. It returns the computer as the run left it.

### 2. Options are parsed as Go's `flag` package does

A table of the options gives both the parser and the help. `--name`, `-name=value`, `0x` numbers and the error texts stay. Rejected: `clap`, whose syntax and help differ.

### 3. Sound and picture are shared

The devices own the renderer's listener, the renderer owns its outputs, and the launch has to finish both. `Shared<T>` is an `Rc<RefCell<T>>` that is an output or a listener if its content is one. The picture is drawn for the video only when `Devices::picture` moved.

### 4. Signals and pipes

`signal-hook` keeps the default action of Ctrl+C while no shell program runs, and sets a flag while one does. A closed standard output ends the program with SIGPIPE, as Go's runtime does. Every write is flushed, because Go does not buffer.

### 5. Screenshots

`png` writes the file. Colors are divided by their alpha first, as Go's encoder does, so the decoded pixels are equal.

### 6. Parity runs the programs

`internal/parity/runs` starts both programs with equal copies of a directory and compares exit code, output, error text, WAV bytes, decoded screenshots, files, and what ffmpeg got. It is its own fake ffmpeg. One Go program is enough here, as nothing has to be generated twice, and it goes with Go in step 9. The Go program links the window, so the `rust` job in CI installs Fyne's headers as the others do. Rejected: a build tag without the window, which would compare another program than the one shipped.

## Risks / Trade-offs

- [Keys that wait while a program polls come from a thread, at a time that varies] → runs that poll get their keys before, or none, and end by `-cycles`.
- [Real time] → recorded runs with piped input are not paced, and others get a high `-hz`; nothing compared reads the clock.
