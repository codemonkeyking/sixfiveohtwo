# 192. An editor debugs a program: `six -debug`

Date: 2026-12-28

## Status

Accepted

## Context

`dbx` debugs a program in the shell ([ADR 0191](0191-a-debugger-for-c.md)). An editor shows the source, the variables and the calls at once. Visual Studio Code and others talk to a debugger in the [Debug Adapter Protocol](https://microsoft.github.io/debug-adapter-protocol/): JSON messages over a pipe or a TCP port.

## Decision

- **`six -root dir -debug :4711` answers it.** The program runs in the window of the session, with the core of `dbx`, the crate `debug`. The crate `dap` has the messages.
- **A launch types the command into the shell**, once the editor has set its breakpoints. The shell's loader then reads the image with known lines instead of building the program. So arguments, redirects and `$?` are those of any command. It needs the shell at its prompt, and says so if it is not there.
- **At a stop the program stays in the machine**, and the host waits for the editor. Nothing is swapped, so also a program on the text screen can be debugged.
- **JSON is a module of our own**, some 300 lines. The messages are small, and a dependency is only for what the standard library cannot do ([ADR 0142](0142-rust-is-the-only-host.md)). Rejected: `serde_json`, for the little that is needed of it.
- **Only this computer can connect.** The port is bound to `127.0.0.1`, and a value with a host is an error. A web page in a browser can still send bytes there, so a connection that does not begin with `Content-Length:` is closed without an answer, and nothing runs. A message has at most 1 MB.
- **One editor at a time.** One that is lost or leaves ends the program that it launched.
- **The extension in `editors/vscode`** only tells the editor the port. It has no build step and starts nothing, as the window belongs to `six`.

## Consequences

- With `-debug`, the session looks for a message every 10 ms while it waits for a key, and at each slice of a program. Without it nothing changes.
- A program that waits for the serial line does not notice a pause until a byte comes.
- Any program of this computer that speaks the protocol can run programs of the root. They can do what the user of the shell can: read and write files in the root.
- A path with a space or a quote cannot be launched, as it is typed into the shell.
- Conditional breakpoints, changing variables and steps by instruction are missing. The monitor has the last ones ([ADR 0187](0187-debugger-in-the-monitor.md)).
