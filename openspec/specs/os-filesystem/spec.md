# os-filesystem Specification

## Purpose

Gives 6502 code a Linux-style view of one mounted host directory: absolute and relative paths, a current directory, and a small syscall table for files and directories.

## Requirements

### Requirement: The mounted directory is the root
With `six -root dir`, `/` MUST be the host directory `dir`. Absolute paths MUST start at `/`. Relative paths MUST start at the current directory. `.` and `..` MUST work, and `..` at `/` MUST stay at `/`. No path, `..` or symlink included, MUST reach a host file outside `dir`, except that an `.asm` file in `dir` MAY `.include` files in the system include directory (`include/`, or `$SIX_INCLUDE`). An include of any other file outside `dir` MUST fail.

#### Scenario: Parent of the root stays at the root
- **GIVEN** a shell on a mounted root
- **WHEN** the operator enters `cd ../../..` and then `ls`
- **THEN** the listing shows the root's entries

#### Scenario: A symlink cannot escape the root
- **GIVEN** a mounted root holding a symlink `out` that points outside it
- **WHEN** the operator enters `cat out`
- **THEN** the shell prints an error
- **AND** nothing outside the root is read

#### Scenario: A C include cannot escape the root
- **GIVEN** a mounted root holding `main.c` that includes `"link.h"`, a symlink to a file outside
- **WHEN** the operator enters `./main.c`
- **THEN** the shell prints that `link.h` is outside the mounted root
- **AND** nothing from that file is printed or loaded

### Requirement: The shell ROM exports a syscall jump table
The shell ROM MUST begin with a jump table of syscalls that `/bin` programs can call with JSR: `open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `exec`, `screen`, `load`, `remove`, and `rename`. Each call MUST take its path from a NUL-terminated string at a zero-page pointer and MUST return with carry clear on success, or with carry set and an error code in A. `include/os.asm` MUST name every entry and its zero-page arguments.

#### Scenario: A program reads a file through the syscalls
- **GIVEN** a mounted root holding `note.txt` with the text `hi`
- **AND** a `/bin` program that opens `note.txt`, reads into the I/O buffer, and prints the bytes with COUT
- **WHEN** the operator runs that program
- **THEN** the screen shows `hi`

#### Scenario: An existing program runs unchanged
- **GIVEN** a program built before this change that writes a file with `open`, `write` and `close`
- **WHEN** it runs under the shell
- **THEN** the file holds the same bytes and every call returns the same error code as before

### Requirement: Open files are read and written in 256-byte blocks
`open` MUST return a handle for reading, writing (create or truncate), or appending. `read` MUST copy up to 256 bytes into the I/O buffer at `$0400` and report the count, with 0 at end of file. `write` MUST write the given count from `$0400`. `close` MUST release the handle. At least four handles MUST be open at once. All handles MUST close when the shell starts a new command line.

#### Scenario: Read reports end of file
- **GIVEN** an open handle on a 300-byte file
- **WHEN** a program calls `read` three times
- **THEN** the counts are 256, 44, and 0

### Requirement: readdir lists one entry per call
`readdir` on an open directory handle MUST return the next entry's name in the I/O buffer, a directory flag, and its size in three bytes. It MUST report end of directory when there are no more entries. Entries MUST come in name order.

#### Scenario: Directory entries in order
- **GIVEN** a directory holding `b.txt` and `a/`
- **WHEN** a program reads it with `readdir` until the end
- **THEN** it sees `a` (a directory), then `b.txt`, then the end

### Requirement: The current directory lives in the host
`chdir` MUST change the current directory only when the target is a directory inside the root. `getcwd` MUST write the absolute path of the current directory, starting with `/`, as a NUL-terminated string.

#### Scenario: chdir into a file fails
- **GIVEN** a mounted root holding the file `a.txt`
- **WHEN** a program calls `chdir` with `a.txt`
- **THEN** carry is set
- **AND** `getcwd` still returns `/`

### Requirement: remove deletes one file
The `remove` syscall MUST delete the file named at the path pointer, resolved from the current directory inside the mounted root. A directory MUST fail with `EISDIR` and stay. A missing file MUST fail with `ENOENT`. A path outside the root MUST fail with `EACCES`.

#### Scenario: A program removes a file
- **GIVEN** a root holding `tmp.txt`
- **WHEN** a `/bin` program calls `remove` with the path `tmp.txt`
- **THEN** carry is clear and the host file `tmp.txt` no longer exists

#### Scenario: remove refuses a directory
- **GIVEN** a root holding the directory `bin`
- **WHEN** a program calls `remove` with the path `bin`
- **THEN** carry is set, A holds `EISDIR`, and `bin` still exists

### Requirement: rename moves one file or directory
The `rename` syscall MUST move the file or directory named at the path pointer to the NUL-terminated path in the I/O buffer. Both paths MUST resolve from the current directory inside the mounted root. When the destination is an existing directory, the source MUST move into it and keep its last name. When the destination is an existing file, a file source MUST replace it.

#### Scenario: A program renames a file
- **GIVEN** a root holding `a.txt` with the text `hi`
- **WHEN** a `/bin` program calls `rename` with `a.txt` at the path pointer and `b.txt` in the I/O buffer
- **THEN** carry is clear, `a.txt` no longer exists, and `b.txt` holds `hi`

#### Scenario: rename moves into a directory
- **GIVEN** a root holding `a.txt` and the directory `docs`
- **WHEN** a program calls `rename` with `a.txt` and `docs`
- **THEN** carry is clear and `docs/a.txt` exists

### Requirement: rename fails without changing anything
`rename` MUST fail and leave both paths unchanged when the source is missing (`ENOENT`), when a directory would replace a file (`EISDIR`), when either path is outside the root or under `/dev` (`EACCES`), or when a directory would move into itself (`EACCES`).

#### Scenario: rename reports a missing source
- **WHEN** a program calls `rename` with `nope` and `b.txt`
- **THEN** carry is set, A holds `ENOENT`, and `b.txt` is not created

#### Scenario: rename refuses a path outside the root
- **GIVEN** a root holding `a.txt`
- **WHEN** a program calls `rename` with `a.txt` and `/dev/x`
- **THEN** carry is set, A holds `EACCES`, and `a.txt` still exists

#### Scenario: rename refuses to move a directory into itself
- **GIVEN** a root holding the directory `docs`
- **WHEN** a program calls `rename` with `docs` and `docs/sub`
- **THEN** carry is set, A holds `EACCES`, and `docs` is unchanged

### Requirement: /dev holds the standard streams
The OS file system MUST provide `/dev/stdin`, `/dev/stdout`, and `/dev/stderr` whatever the mounted root holds. `readdir` of `/dev` MUST list those three names as files of size 0. `mkdir`, `remove`, and write-opening `/dev` or a device not listed MUST fail.

#### Scenario: Listing /dev
- **WHEN** the shell runs `ls /dev`
- **THEN** it lists `stdin`, `stdout`, and `stderr`

### Requirement: stdout and stderr are write-only
Opening `/dev/stdout` or `/dev/stderr` for read MUST fail, and opening `/dev/stdin` for write MUST fail. Writing to `/dev/stdout` MUST append to the current redirect file or pipe when output is redirected, and MUST draw on the screen otherwise. Writing to `/dev/stderr` MUST always draw on the screen.

#### Scenario: A program writes its own output
- **GIVEN** a program that opens `/dev/stdout`, writes `hi`, and closes it
- **WHEN** it runs as `prog > out.txt`
- **THEN** `out.txt` holds `hi` and the screen does not

#### Scenario: stderr bypasses redirection
- **GIVEN** a program that writes `oops` to `/dev/stderr`
- **WHEN** it runs as `prog > out.txt`
- **THEN** the screen shows `oops` and `out.txt` does not hold it

### Requirement: stdin reads the current input
Reading `/dev/stdin` MUST return the redirect file or pipe's bytes, LF as Return, and 0 bytes at its end. Without redirected input it MUST return 0 bytes at once.

#### Scenario: Reading a redirected file
- **GIVEN** `in.txt` holds `ab`
- **WHEN** a program reads `/dev/stdin` and runs as `prog < in.txt`
- **THEN** it reads `ab` and then end of file

### Requirement: Redirecting to a stream leaves it unchanged
`> /dev/stdout`, `> /dev/stderr`, and `< /dev/stdin` MUST succeed and MUST leave output or input as it was. Any other redirect to or from a `/dev` name MUST fail before a program runs.

#### Scenario: Output to stdout
- **WHEN** the shell runs `cat a > /dev/stdout`
- **THEN** the bytes of `a` appear on the screen

### Requirement: A load cannot overwrite OS memory
Loading an `.asm` file, a compiled C program, or a load image from the root MUST fail with the message `writes OS memory at $xxxx` when it would change any byte below `$0A00` (zero page, the stack, and the OS buffers), and MUST leave memory unchanged. The monitor's own `A`, `L` and deposit commands are not limited by this.

#### Scenario: Origin in zero page
- **GIVEN** a file `zp.asm` that starts at `$00A0`
- **WHEN** the shell loads it
- **THEN** the load fails with `writes OS memory at $00A0`
- **AND** memory is unchanged

#### Scenario: Origin at the program base
- **GIVEN** a file that starts at `$0A00`
- **WHEN** the shell loads it
- **THEN** the load succeeds

### Requirement: Loading a program stashes its overlays
Loading an `.asm` program that has overlay segments MUST write each segment from 0 to 5 to the overlay store in aux memory before the program runs, and leave segments 6 to 31 in the image. A load that fails MUST leave main memory and the store unchanged.

#### Scenario: A program with overlays runs
- **GIVEN** a mounted root with an overlay program
- **WHEN** the operator runs it
- **THEN** its output appears

#### Scenario: A failed load leaves the store alone
- **GIVEN** an overlay program that writes firmware
- **WHEN** the operator runs it
- **THEN** the shell reports `writes firmware`
- **AND** the overlay store is unchanged

### Requirement: stat returns a modification time
The jump table MUST gain `SYSSTAT`, which takes a path at `PATHPTR` and MUST return the file's modification time as four bytes of seconds, least significant first, at `IOBUF`, plus its size and directory flag in `SIZE` and `DFLAG`. It MUST return carry set with `ENOENT` when the path does not exist. Earlier slots MUST keep their addresses.

#### Scenario: Newer file
- **GIVEN** `a.i` written after `a.c`
- **WHEN** a program calls `SYSSTAT` for each
- **THEN** the time for `a.i` is greater than the time for `a.c`

#### Scenario: Missing file
- **WHEN** a program calls `SYSSTAT` on a path that does not exist
- **THEN** carry is set and A is `ENOENT`

### Requirement: /dev holds null, zero, tty, rtc and random
The OS file system MUST provide `/dev/null`, `/dev/zero`, `/dev/tty`, `/dev/rtc`, `/dev/random` and `/dev/serial` whatever the mounted root holds. `readdir` of `/dev` MUST list them as files of size 0 after the standard streams.

#### Scenario: Listing /dev
- **WHEN** the shell runs `ls /dev`
- **THEN** it lists `stdin`, `stdout`, `stderr`, `null`, `zero`, `tty`, `rtc`, `random` and `serial`

### Requirement: null discards and zero supplies zeros
Reading `/dev/null` MUST return 0 bytes at once. Reading `/dev/zero` MUST fill the whole buffer with `$00`. Writing to either MUST succeed and store nothing.

#### Scenario: Reading zero
- **WHEN** a program reads 16 bytes from `/dev/zero`
- **THEN** it gets 16 bytes of `$00`

#### Scenario: Writing null
- **WHEN** a program writes 5 bytes to `/dev/null`
- **THEN** the write succeeds and nothing appears on the screen or in a redirect file

### Requirement: tty writes to the screen
Writing to `/dev/tty` MUST draw on the screen even when output is redirected. Reading `/dev/tty` MUST return typed keys from the keyboard, CR as Return, waiting until at least one key is ready and returning the keys ready up to the buffer size. It MUST return 0 bytes when keyboard input ends or Ctrl+C is pressed, and when no keyboard is attached. Reading it MUST NOT depend on redirected input.

#### Scenario: tty bypasses redirection
- **GIVEN** a program that writes `hi` to `/dev/tty`
- **WHEN** it runs as `prog > out.txt`
- **THEN** `hi` appears on the screen and `out.txt` stays empty

#### Scenario: tty returns typed keys
- **GIVEN** a program that reads `/dev/tty` and the user types `a` then Return
- **WHEN** the program reads
- **THEN** it receives `a` and `$0D`

#### Scenario: tty ignores redirected input
- **GIVEN** a program that reads `/dev/tty` and runs as `prog < in.txt`
- **WHEN** the user types `x`
- **THEN** the read returns `x`, not bytes of `in.txt`

#### Scenario: Keyboard input ends
- **GIVEN** host input is exhausted
- **WHEN** a program reads `/dev/tty`
- **THEN** the read returns 0 bytes

### Requirement: rtc and random are read-only
Reading `/dev/rtc` MUST return the local time as `YYYY-MM-DD HH:MM:SS` and LF, captured when the device was opened, and 0 bytes after that. Reading `/dev/random` MUST return bytes produced by the kernal `RND`. Opening either for write MUST fail with `EACCES`.

#### Scenario: Reading the time
- **WHEN** a program opens `/dev/rtc` and reads 32 bytes
- **THEN** it gets 20 bytes matching `YYYY-MM-DD HH:MM:SS` and LF

#### Scenario: Writing random
- **WHEN** a program opens `/dev/random` for write
- **THEN** the open fails with `EACCES`

### Requirement: Redirects accept /dev/null
`> /dev/null` MUST discard the program's output and `< /dev/null` MUST give it empty input. Redirects to or from the other new devices MUST fail before a program runs.

#### Scenario: Discarding output
- **WHEN** the shell runs `cat a > /dev/null`
- **THEN** nothing is printed and no file is created

### Requirement: A C include stays in the root
For a `.c` file `..` in an include MUST stop at the root, and an include that is a symlink out of it MUST be reported as outside the mounted root before anything of it is read.

#### Scenario: Parents of the root in an include
- **GIVEN** a mounted root holding `x.h` and a `main.c` that includes `"../../x.h"`
- **WHEN** the operator enters `./main.c`
- **THEN** the include reads `/x.h`

### Requirement: The file calls use the file device
The file calls (`open`, `read`, `write`, `close`, `readdir`, `chdir`, `mkdir`, `getcwd`, `remove`, `rename`, `stat`) MUST run through the file device and keep their zero-page arguments, buffers and error codes.

#### Scenario: A file is opened
- **WHEN** a program calls `open` with the path of a file
- **THEN** the call goes through the file device
- **AND** it returns with carry clear

### Requirement: The host serves the calls that start programs
`exec`, `load`, `screen` and `queue` MUST still be served by the host through a request code.

#### Scenario: A program is loaded
- **WHEN** a program calls `load`
- **THEN** the host gets the request code of `load`
