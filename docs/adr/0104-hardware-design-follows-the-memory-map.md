# 104. The hardware design follows the memory map

Date: 2026-12-21

## Status

Accepted

## Context

[ADR 0103](0103-hardware-design.md) checked the memory map against real chips and found nothing to move. Backlog item 14 then queued a revision: the I/O page moves to `$0800`–`$09FF`, programs start at `$0A00`, and ROM starts at `$D000` (monitor extension `$D000`–`$D8FF`, OS shell `$D900`–`$EFFF`). The hardware design described the old addresses, and would drift again at every later change.

## Decision

- [docs/hardware.md](../hardware.md) now describes the revised map, and says the simulator keeps the old one until item 14 is built. It lists today's and the revised ranges side by side.
- The select equations, the I/O slot table and the memory manager's write gate follow the revised map. The slot addresses ADR 0103 gave (`$D090`, `$D0D0`, `$D0E0`, `$D0F0`) become `$0890`, `$08D0`, `$08E0` and `$08F0`, on the assumption that registers keep their low bytes within the 512-byte page.
- **Any change to ROM, RAM, I/O-page or bank ranges updates `docs/hardware.md` and the hardware slides in the same change.** `AGENTS.md` carries the rule.

## Consequences

- A map change costs one more document, and a proposal for it names the hardware design in its tasks.
- The design can be ahead of the simulator while a revision is queued. The "Today and revised" table in `docs/hardware.md` is the place to see the gap.
- The assumption about low bytes is open until item 14 is proposed.
