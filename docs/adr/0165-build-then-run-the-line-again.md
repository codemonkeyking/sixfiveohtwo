# 165. After a native build the shell runs the typed command again

Date: 2026-12-27

## Status

Accepted

## Context

In native mode a program that is not built yet, or whose source is newer, is built by lines in the shell's queue ([ADR 0100](0100-native-exec-build.md)). The last line was the image with the arguments. By then the pipe and the redirects of the command were gone, so `prog > file` wrote to the screen the first time and to the file from then on.

## Decision

- **The shell queues two lines**: `run -l path`, and the command as it was typed. `run` takes the second out of the queue, queues the stages, and puts it back behind them. The image is there by then, so the command runs as any other, and opens its pipe and redirects itself. The shell drops what is left of the pipe before that.
- **The shell keeps each command as it was typed**, after quotes are read and before variables and wildcards, in bank 1 at `$FB00`, which was free. It no longer copies the arguments for `run`, which made the room for this: the shell has 10 bytes free in its resident part and 13 in the second.
- **After eight builds in a row it stops with `cannot build`.** The time of a source may lie in the future, and then the image is never new enough. The count starts again at every prompt and every line of a script.
- `run path args`, typed by hand, works as before.

Rejected: handing the redirects to `run`, which would have to open them for a program that it does not start; and building before the line is taken apart, which needs a look at every command of every line.

## Consequences

- A command before the program in a pipe runs twice when the program has to be built. For `rm x | prog` that means an error message the second time.
- The echoed last line is the command, not the path of the image.
- A command of more than 79 characters cannot be queued. It stops with `arguments too long`, as before.
