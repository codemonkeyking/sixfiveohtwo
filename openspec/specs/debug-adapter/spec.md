# debug-adapter Specification

## Purpose

Lets an editor debug a program that runs in the machine, through the Debug Adapter Protocol, with the same lines, calls and variables as `dbx`.

## Requirements

### Requirement: six waits for an editor
`six -root dir -debug :port` MUST accept one debugger at a time on that TCP port, and MUST be reachable from this computer only. The session MUST work as without the option while none is connected.

#### Scenario: Another address
- **WHEN** the value of `-debug` names a host
- **THEN** `six` ends with an error that has the value

#### Scenario: Without a root
- **WHEN** `-debug` is given without `-root`
- **THEN** `six` ends with an error that names both options

#### Scenario: A port in use
- **WHEN** the port cannot be opened
- **THEN** `six` ends with an error before anything runs

### Requirement: Only debuggers are answered
A connection whose first bytes are not a message of the protocol, such as a request of a web page, MUST be closed without an effect on the machine. A message over 1 MB MUST close it too.

#### Scenario: A web page
- **WHEN** the connection sends `POST / HTTP/1.1`
- **THEN** it is closed, and nothing has run

### Requirement: The editor starts a program
A launch request MUST name a `.c` or `.asm` file in the root, and MAY have arguments and ask for a stop at the entry. The program MUST run in the session at the prompt of the shell, once the editor has set its breakpoints.

#### Scenario: Launch
- **WHEN** the editor launches `prog.c` with a breakpoint on line 12
- **THEN** the window shows the program, and the editor is told of a stop at line 12

#### Scenario: Outside the root
- **WHEN** the file is not in the root, or does not compile
- **THEN** the request fails with the reason

#### Scenario: The shell is busy
- **WHEN** another program runs in the session
- **THEN** the request fails and says so

### Requirement: Breakpoints from the editor
The editor MUST be able to set breakpoints in every `.c` and `.asm` file of the program, before and while it runs. The answer MUST give the line where each really is.

#### Scenario: A line without code
- **WHEN** a breakpoint is set on a comment
- **THEN** the answer has the next line that has code

#### Scenario: A file that is not in the program
- **WHEN** a breakpoint is in such a file
- **THEN** the answer says that it is not verified

### Requirement: The editor controls the program
Continue, next, step in, step out and pause MUST work as `cont`, `next`, `step` and Ctrl+C do in `dbx`. Step out MUST stop after the return of the function. In an `.asm` file a step MUST be one line of it.

#### Scenario: Step out
- **WHEN** the program is stopped in `add` and the editor steps out
- **THEN** it stops in the caller

#### Scenario: Pause
- **WHEN** the editor pauses a program that waits for a key
- **THEN** it is told of a stop, and of the line

#### Scenario: Pause before the program runs
- **WHEN** the editor asks for a pause after the launch, before the program runs
- **THEN** the program stops at its first line

### Requirement: The editor sees the state
At a stop the editor MUST get the calls with files and lines, the local variables of each call, the globals, the registers, and any part of main memory. Structs, arrays and pointers MUST open step by step.

#### Scenario: Locals of a caller
- **WHEN** the editor asks for the variables of the second call
- **THEN** it gets those of the caller

#### Scenario: Reading memory
- **WHEN** the editor reads memory at a stop
- **THEN** it gets the bytes, and no device notices

### Requirement: The end of a debugging session
When the program ends, the editor MUST be told its exit status. When the editor disconnects, or the connection is lost, the program that it launched MUST be stopped, and the shell MUST prompt.

#### Scenario: The editor is closed at a stop
- **WHEN** the connection ends while the program is stopped
- **THEN** the shell prompts, and another editor can connect

#### Scenario: The window is closed
- **WHEN** the window is closed at a stop
- **THEN** `six` ends

### Requirement: An extension for Visual Studio Code
The repository MUST have an extension that adds a debugger of type `six` for C and assembly files, with a launch configuration of a program, arguments and a port. It MUST need no build step and no packages.

#### Scenario: Install and debug
- **WHEN** the extension is installed as its README says and `six` waits at the port
- **THEN** F5 on a C file of the root stops at its breakpoint
