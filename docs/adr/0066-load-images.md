# 66. Memory images carry a 2-byte load address

Date: 2026-12-13

## Status

Accepted

The monitor's `L` and `S` commands were removed by [ADR 0082](0082-minimal-monitor-without-file-commands.md).

## Context

The monitor's `S` wrote raw memory images with no header, and `L addr path` loaded them at an address the operator had to remember (ADR 0010). The OS shell (ADR 0065) runs binaries whose first two bytes are their little-endian load address, and `mon path` loads the same format. An image saved with `S` could not run from the shell or load with `mon`.

## Decision

- `S start.end path` writes `start` as two little-endian bytes, then the range.
- `L path` loads an image at the address in its first two bytes and prints that address as `$XXXX`. `L addr path` loads the bytes at `addr` instead. The ROM passes the arguments to the host, which treats a leading hex word followed by a path as the address.
- A file shorter than three bytes is refused with `not a load image: path`. The firmware-range refusal is unchanged.

## Consequences

- One binary format across `S`, `L`, `/bin` programs, paths run from the shell, and `mon path`.
- Raw images saved before this change no longer load with `L`; add the two address bytes in front of them.
- A path whose first word looks like hex (`L abc def`) is read as an address and a path; `L abc` alone is a path.
