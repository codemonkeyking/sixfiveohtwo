# Design

## Context

The shell (`rom/shell.asm`) splits a line into at most eight words. `cat` already scans its words for `>`, opens the target with `SYSOPEN` and writes through `SYSWRITE`, so it is the only command that can redirect. `/bin` programs print with CHROUT/COUT and read keys with RDKEY. The syscalls yield request codes 13–24 at `$93`. Code 25 is the monitor's bank lines (ADR 0067). `internal/computer` already serves one host device in the I/O page, the memory manager at `$D080`–`$D08A`, from `load` and `store` in `bank.go`. Before each prompt the shell closes every handle (`SYSCLOSE` with `FD` = `$FF`), and the host runs `fs.CloseAll()`.

## Goals / Non-Goals

**Goals:**
- Redirect any command without changing programs.
- Keep the four program file handles free while a command is redirected.
- No added cycles, and no main RAM taken from programs.

**Non-Goals:**
- Running two programs at once. Pipes run their stages one after another.
- `>>`, `2>`, and quoting.
- Redirecting the screen-drawing routines (CLS, PLOT, SCROLL, bitmap) or keys a program polls through `KEYLAT` (`$27`) instead of RDKEY.

## Decisions

**1. Redirection is a host-served port in the I/O page, not shell-only.**
`$D0A0` is status and the hold bit. Bit 7 means output is redirected and hold is off, bit 6 means input is redirected and hold is off, and bit 0 is hold. A store to `$D0A1` appends a byte to the output file. A load from `$D0A2` takes the next input byte. The host translates CR to LF on output, LF to CR on input, and returns `$04` at end of file. CHROUT, COUT and RDKEY each start with `BIT $D0A0` and branch to a short redirect path (`BMI` for output, `BVS` for input).
*Alternatives:* redirecting only in the shell would work for built-ins but not for `/bin` programs. A zero-page flag with a yield per byte costs RAM that programs can overwrite, and a yield on every character. The port follows the memory manager's pattern (ADR 0067).

**2. The port reaches the OS through an interface.**
`internal/computer` defines a small `StdIO` interface (`Status`, `Put`, `Get`, `SetHold`) and a setter. Without a mounted root, nothing is wired and the port reads `$00`. `internal/monitor` wires `internal/osfs` to it, which keeps the computer free of filesystem imports, as the AGENTS.md dependency-inversion rule requires.

**3. Redirect files live outside the four handles.**
`osfs` keeps one input and one output file of its own, buffered with `bufio`. A new shell-only request, code 27 (A = 0 for input, 1 for output, path at `PATHPTR`), opens one of them. `CloseAll` flushes and closes both and clears hold, so the existing close-everything call before each prompt, and the abort path, tear redirection down. There is no jump-table entry, because programs have no reason to set up their own redirection.

**4. `rm` uses a public syscall.**
`SYSREMOVE` at `$DA2A` follows `SYSLOAD` and yields request 26. `osfs.Remove` stats the target through `os.Root` (directory: `EISDIR`) and then calls `Root.Remove`.

**5. The host parses the line; the shell runs one stage at a time.**
After reading a line, the shell sends it to the host with request 27. The host splits it into words and stages at `|`, and checks the whole line before anything runs: a missing path after `<` or `>`, a repeated operator in one stage, an empty stage, or a `<` after the first stage or a `>` before the last. It opens the first stage's files, then writes that stage's command, without the redirect words, back into `LINE` and its length into `COUNT`. A line with no operators is left as typed. The shell splits and runs `LINE` as before, so `ARGBUF` and `ARGPTR` never show the redirect words. The pipeline lives in Go, so a program in an early stage cannot overwrite the later stages by writing to the shell's line buffer or zero page. `cat`'s own `>` scan is removed; `cat > file` becomes "no source, so copy standard input". While reading typed lines, `cat` sets the hold bit so the echo reaches the screen and only the finished line goes to the file.

**6. `more` is a built-in that counts rows.**
It reads files through `SYSOPEN`/`SYSREAD`, or standard input through RDKEY until `$04`. It tracks the column to count wrapped rows. After 23 rows it sets hold, prints `--More--` on the bottom row, reads a key with RDKEY, erases the prompt, and clears hold. When status bit 7 is set (output redirected), it never pauses.

**7. Pipes run stage by stage through a host temporary file.**
The host gives each stage but the last a new pipe file as output and each stage but the first the previous stage's pipe file as input. It creates pipe files with `os.CreateTemp` in the system temp directory, outside the mounted root, so `ls` never shows them and a program cannot open them by path. Every return to the prompt first sends request 28 ("stage done"): the host flushes and closes the stage's files and program handles, keeps the pipe file it just wrote as the next stage's input and deletes the one before it. If another stage follows, it opens that stage's files and writes its command into `LINE`, and the shell runs it without printing a prompt; otherwise `COUNT` is 0. When a stage cannot start (an `SYSEXEC` error) the host ends the pipeline and its redirects at once, so the error reaches the screen and later stages do not run. Ctrl+C reaches the abort path, whose close-all ends the pipeline and deletes any pipe file left.
*Alternatives:* an in-memory host buffer would work the same way, but a temporary file has no size limit to choose and matches how MS-DOS did it. Running stages concurrently would need two programs in one 64KiB address space and a scheduler, which this machine does not have.

**8. A new ADR.**
ADR 0068 records the port addresses, the hold bit, request codes 26 (remove), 27 (parse a line) and 28 (stage done), the handle rule, and how pipes run.

## Risks / Trade-offs

- [Kernal ROM may lack room for three checks plus redirect paths] → measure the free bytes first. If the kernal is full, keep only the `BIT`/branch in each routine and put the paths in free ROM after the monitor extension.
- [A program that loops on RDKEY without handling Ctrl+D spins at end of file] → document it. Ctrl+C still stops the program.
- [Full-screen programs such as `vi` would write their drawing into a redirected file] → document that full-screen programs should not be redirected.
- [Rebuilding `ARGBUF` collapses runs of spaces in the argument text] → acceptable, since the shell already splits on spaces.
- [The eight-word line limit caps pipelines; `a | b | c` already uses five words] → acceptable for now. Raising the word limit is a separate change.
- [A first stage that reads the keyboard, such as `cat | more`, waits for typed lines before `more` shows anything, because the stages do not overlap] → expected with sequential pipes; document it.

## Migration Plan

Nothing to migrate. Existing `cat > file` and `cat a > b` behave the same. Programs that do not redirect see a port that reads `$00`.
