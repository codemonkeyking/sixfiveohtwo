# Design

## Context

`osfs`, `tty`, `monitor` and `cc` are 2,900 lines of Go with 9,300 lines of tests. In Go they call each other through function fields: the file system draws with the session's processor in the middle of a store to `FILE_CMD`.

## Goals / Non-Goals

**Goals:** a session that step 6 can put options around.

**Non-Goals:** changing a syscall, the shell, or a message.

## Decisions

### 1. A store gets the whole processor

A write to `/dev/stdout` runs COUT, and `/dev/random` runs RND, both in the middle of the store that asked. `Bus::store` therefore becomes a function that gets the `Cpu` with its bus instead of the core alone. The file port takes its host out for the length of a command and passes the processor on. Rejected: running the routine after the instruction, which moves cycles and interrupts; a second processor with swapped memory, which allocates for each call.

### 2. The file system knows no session

`Fs::read` and `Fs::write` get a `Console` with three methods, for a character on the screen, a key and a random byte. Its defaults are what Go does without the function fields. The session's adapter implements it with the processor of the store.

### 3. `cap-std` instead of `os.Root`

It opens every path component below a directory handle and refuses links that lead out, as `os.Root` does. Rejected: checking paths ourselves, which races with changes; `openat2`, which only Linux has.

### 4. What the session shares

The devices own their services and must be `'static`, so the root, the output and the keys are in `Rc<RefCell<…>>`, shared by the session and its two adapters. The session owns the computer. Callbacks that need the machine get it as an argument.

### 5. Keys

`Keys` has `poll` and `wait`. The terminal's version reads in a thread and sends keys through a channel, as Go does with a goroutine.

### 6. C

`cc` runs cc65 with `std::process`. Cache files have Go's names and format, so both hosts share a cache directory. `sha2` makes the names. The patterns that check cc65's report are written out by hand.

### 7. Parity

`sessiontrace` in both languages: random file operations on copies of a root made by the program itself; loads of good and bad programs; monitor sessions; shell sessions on a root with `examples/bin`; and C compiles with a shared cache when cc65 is built. Times of files are set, and the clock is fixed.

## Risks / Trade-offs

- [`cap-std` words or numbers an error differently] → the random operations compare every error number, and the tests cover links.
- [A borrow of the shared root while a routine runs] → the hold bit answers `STD_STAT` without asking the root, and tests write to `/dev/stdout` under a redirect.
- [Long C tests] → a crate of their own, `crates/examples`, optimized and without coverage.
