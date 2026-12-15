## Context

The I/O page `$D000`–`$D0FF` holds soft switches, BANKSEL, the memory manager (`$D080`–`$D08B`), and the standard-I/O port (`$D0A0`–`$D0A2`). Loads and stores reach devices through `mapLoad`/`mapStore` in `internal/computer/bank.go`; `stdio.go` is the pattern for a small device.

## Goals / Non-Goals

**Goals:** wall-clock date and time as consistent bytes; testable without the real clock.
**Non-Goals:** setting the time, time zones other than host local, alarms, sub-second values, any link to the cycle clock or WAIT.

## Decisions

- **Snapshot by store to `$D0B0`.** A load that latched would make the first read special and break `BIT`/`LDA` use; a store is explicit and costs one instruction. Rejected: seconds-last read ordering (fragile at rollover).
- **Binary fields, year as two bytes.** No BCD, so programs use the 6502 arithmetic and the kernal math as is. Local time, because the program has the user's day in mind.
- **Injectable source.** `Computer` gets a `Now func() time.Time` defaulting to `time.Now`; tests set a fixed time. The processor package does not change.
- **Address `$D0B0`–`$D0B7`.** Next free block after `$D0A2`. Added to `IsDevice` if that function lists store-side registers, so ROM-write guards treat it like the others.
- Names `RTCSNAP`, `RTCYEARL`, `RTCYEARH`, `RTCMONTH`, `RTCDAY`, `RTCHOUR`, `RTCMIN`, `RTCSEC` in `include/kernal.asm` (four or more characters, ADR 0074).

## Risks / Trade-offs

- A program that forgets the store reads zeros; documented in the include comments.
- Reading the host clock in `Computer` makes boot-independent runs non-deterministic; tests and BDD use the injected source.
