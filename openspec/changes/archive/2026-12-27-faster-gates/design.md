# Design

- Rejected: link-time optimization over all crates and one codegen unit. It gained nothing (33 to 34.7 seconds).
- Rejected: images of the C examples that stay from run to run. A key would have to hold the tools, the sources and the emulator itself, and what changes most is one of those. Within a run they are shared already.
- The backlog also said that the first stage of `cc` runs twice after a build. It does not: `cc -u` and a program that is run by its name start no stage again. A command before a program in a pipe does run twice when the program has to be built, as ADR 0165 says.
