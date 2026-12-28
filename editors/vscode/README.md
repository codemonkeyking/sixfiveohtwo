# Debugging from Visual Studio Code

This extension debugs C and assembly programs that run in the window of `six` ([ADR 0192](../../docs/adr/0192-an-editor-debugs-a-program.md)). It has no build step and no packages.

1. `make vscode` links this directory into `~/.vscode/extensions`. Then restart the editor, or run `Developer: Reload Window`.
2. `make debug` opens the shell in a window, with `examples/` as its root, and waits for the editor at port 4711. It is `six -root examples -debug :4711`.
3. Open a program below the root, such as `examples/mcc/structs.c`, click beside a line to set a breakpoint, and press F5.

The program runs in the window, as if its name had been typed into the shell. The shell must be at its prompt.

`launch.json` can have more:

```json
{
  "type": "six",
  "request": "launch",
  "name": "wc",
  "program": "${workspaceFolder}/examples/bin/wc.asm",
  "args": ["hello.c"],
  "stopOnEntry": true,
  "port": 4711
}
```

`args` can also be one line, as in the shell, with `<`, `>` and wildcards.

- Breakpoints work in every `.c`, `.h` and `.asm` file of the program. One on a line without code moves to the next line that has some.
- Variables, Watch and hovers show C variables. Structs, arrays and pointers to structs open. An expression can have `*`, `&`, `[n]`, `.` and `->`.
- The registers are a scope of their own, and the memory of a variable can be opened.
- Pause, or Ctrl+C in the window, stops the program where it is. Ctrl+C at a stop ends it.
- To stop debugging ends the program, and the shell prompts again.
- `six` can only be reached from this computer.
