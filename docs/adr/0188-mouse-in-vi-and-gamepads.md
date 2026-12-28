# 188. The mouse in vi, and gamepads

Date: 2026-12-27

## Status

Accepted

## Context

The mouse port ([ADR 0157](0157-joystick-and-mouse.md)) is for programs that look at it in each frame. `vi` waits for a key, and in a wait the machine stands still. The port knew nothing of a wheel. ADR 0157 left gamepads out, as they need a dependency; the owner has asked for them since.

## Decision

- **`MOUWHL` (`$08EB`) counts the rows that the wheel turned**, down with more than 0, until a store clears it. Parts of a row, as a trackpad gives, add up in the host.
- **`MOUTYPED` in `MOUCTL` (`$08EC`) has the mouse type a key**, `$1D`, which no key of the window gives. It wakes a program where it already waits, so `vi` draws no more often than before. Only one is typed until the program clears `MOUHIT` or `MOUWHL`: a wheel that turns fast cannot fill the queue. Rejected: a loop in `vi` that looks at the port in each frame.
- **In `vi` a click places the cursor and the wheel scrolls**, also in insert mode. The cursor stays where it is until its line leaves the screen. In the middle of a command the mouse ends that command, and in the line after `:` it does nothing. An insertion with a click in it cannot be repeated with `.`.
- **Gamepads come through `gilrs` 0.11.2**, which knows what the buttons of most of them are. The left stick or the cross are the directions, and the four buttons on the right fire. They share `JOYSTK` with the keys, and type nothing. A stick counts from half of its way.
- **Only on macOS**, for which the app is. On Linux `gilrs` needs `libudev` to build, which would be one more thing to install for everyone. Rejected: Apple's GameController framework, which needs `unsafe`.
- **A thread waits for the gamepad** as long as the window is open. A gamepad that is taken away releases all. One still counts when the window is not in front, as it tells of its releases.

## Consequences

- In a terminal nothing changes: the port reads `$00` there.
- `vi` has no dragging and no selection.
- 10 more packages are in `Cargo.lock`; on macOS six of them are built.
- The mapping from buttons to bits has tests, but no gamepad was at hand when this was written, so nobody has played with one yet.
