# 170. A program is built again after an edit of what it includes

Date: 2026-12-27

## Status

Accepted

## Context

In native mode the shell runs `name.img` when it is not older than its source ([ADR 0100](0100-native-exec-build.md)). It knew nothing of headers and includes, so after an edit of `h.h` the old program ran. A build that stopped in `cpp` was worse: it left a part of `.name.i`, newer than the source, and the next build went on from there.

## Decision

- **`cpp -d` and `asm -d` leave a list beside the source**, `.name.d`: a file on each line, and a dot as the last line. `cc` and `run` give them this option. `asm` gets it only for a source in assembly, as the list of a C program comes from `cpp`.
- **A name is written before the file is opened**, so a header that is missing is in the list. Names start at the directory of the source, because the current directory can be another one the next time.
- **A program is old** when a file of its list is newer or missing, or when the list has no dot, which means that the build stopped. The shell checks this through the host (`fresh_image`), and `cc -u` and `run` check it for the first stage. The others follow when it runs.
- **`<x.h>` lists `x.h`, `x.asm` and `x.def`** of `/lib/mcc`, so an edit of a library counts too.
- **`stat` finds what `open` finds.** The system includes under `/include` could be opened but had no time.
- **An image without a list counts as before.** It comes from an older version of the tools.

Rejected: reading the names from the `#line` lines of `.name.i`, which is up to 100 KB that `cc` would have to go through each time, and does not exist for a source in assembly; and make's format for the list, which would need more code to read.

## Consequences

- `crt.asm` and the other files that `mcc` adds by itself are not in the list. After an edit of one, remove the image.
- Times are whole seconds, so an edit in the second of the build is still missed.
- With four files open inside one another there is no handle left to note a `<x.h>`, so it is left out.
- A version of the app that comes with a new image replaces the old one, even if the user has changed a header of it.
