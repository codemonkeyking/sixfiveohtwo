# 202. Rules for a model railroad

Date: 2026-12-29

## Status

Accepted

## Context

The DCC port ([ADR 0201](0201-a-port-to-a-model-railroad.md)) tells what is new on a model railroad. The owner asked for a program that shows it and answers with rules, as [JMRI](https://www.jmri.org/) does on large computers.

## Decision

- **`tower` has the page, the keys and the rules**, and no part of a packet. It is in mini-C.
- **A rule is a line of text**: `when`, a condition, `then`, an action, and perhaps `after` and a time.
- **It sends only with `-s`**, for that run. One function stores to the command register.
- **The power is what the port tells.** On a line with packets it means that they come: idle ones come all the time, so a second without any is a track without power.
- **Two guards against circles.** What `tower` moved itself sets off no rule, and a rule that is carried out eight times in ten seconds is switched off.
- **Space stops everything**: first the engines, with the packet that stops them all, then the outputs of turnouts. What waited is dropped.
- **The page is drawn a row at a time**, with the track, the clock and the keys looked at in between. The whole page took 0.3 seconds.

Rejected: rules that wait as a whole, which would hold up those after them.

## Consequences

- `tower` sees the turnouts that it moves itself without hearing them.
- The program is no safety device, and `docs/c.md` says so.
- The tests need no railroad: they put packets on the line and read what comes back.
