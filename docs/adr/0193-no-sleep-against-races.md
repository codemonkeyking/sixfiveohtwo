# 193. No sleep against a race

Date: 2026-12-28

## Status

Accepted

## Context

Tests of `six -debug` slept for 200 or 300 ms so that the shell had time to read a line, and then went on as if it had. They passed on a fast computer and failed in CI, where the session itself took longer to start. A longer sleep only makes that rarer, and every run pays for it. The same change had a sleep between two looks at the keyboard in the code of the monitor, which made each key late.

## Decision

- **Be certain rather than assume.** A test or a program goes on when it knows that something is so, not when it probably is.
- **No sleep makes one thread wait for another, neither in tests nor in the code.** A sleep says how long something takes, which nobody knows. What is waited for has to say that it has happened.
- **Wait for the event**: a channel, a `Condvar`, the end of a thread, or a read that blocks. If the code tells nothing, give it something to tell, as `Screen::read_for` does with the keys of a window.
- **Where there is no event, ask for the state** until it is right, with questions that wait for their answer. The tests of the editor read the length of the shell's line this way.
- **Do not guess at what others leave free.** The tests of the editor picked a free port, let it go, and hoped that nobody took it before `six` did. Now they open the port and hand it over (`System::listen`).
- **A limit of time only makes a test fail.** It is far longer than any run needs, and no test passes because it ran out.
- **A sleep stays right where time is the purpose**: the clock that paces the machine, and tests of that clock.

Rejected: longer sleeps, and running a failed test again. Both hide the race.

## Consequences

- Looking for what was assumed found an error: a pause that came before the program ran was lost, though the editor was told that it had worked. Now the program stops at its first line.
- To show that a test has no race, delay the other side and run it. With a session that starts 400 ms late and keys that come 300 ms late the old test failed each time, as in CI.
- Older tests of `clock`, `keyboard`, `monitor`, `serial`, `six`, `speaker` and `window` still sleep or wait for a time to pass. They change when somebody works on them; new ones are not written like that.
