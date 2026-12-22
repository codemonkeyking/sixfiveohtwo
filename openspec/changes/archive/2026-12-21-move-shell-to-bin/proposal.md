# Proposal

## Why

The shell takes 4.7 KB of ROM (`$D900`–`$E773`, plus the loader at `$EA00`–`$EDF1`), about 3 KB of it prompt, built-ins, pipeline parser, queue and line editor. ROM has 1,106 bytes free and every window is nearly full. Moving that code to a `/bin/sh` image in RAM frees about 3 KB of ROM and makes the shell replaceable like `vi`, `make` and `cc`.

## What Changes

- ROM keeps the `$D900` syscall jump table and stubs, `sys_queue`, the image loader, and a boot stub. The boot stub loads `/bin/sh` (an image, else `/bin/sh.asm`) into a reserved region and jumps to it.
- The prompt, built-ins, pipeline parser, queue runner and line editor move to `examples/bin/sh.asm`, assembled to `$BB00`–`$C7FF` (3,328 bytes), resident while programs run. Programs return to it with RTS as today.
- `$BB00`–`$C7FF` is reserved: the loader, the host assembler and `go65.cfg` refuse program writes there. Only the boot load of `/bin/sh` may write it.
- The `mcc` overlay window shrinks from `$7800`–`$C7FF` (20 KB) to `$7800`–`$B7FF` (16 KB); segments are at most 16 KB and the store has six 16 KB slots (four in bank 3, two in bank 2 from `$8000`). `mcc` and `cpp` give up RAM to fit below `$BB00`; a new ROM entry `SYSCLEAR` ($D936) carries the `clear` built-in's palette and screen reset.
- With `-root` and no loadable `/bin/sh`, boot prints `no /bin/sh` (or the load error) and starts the hex monitor. There is no ROM fallback shell. The monitor's `X`/`Q` return to the shell only while it is loaded.
- The ROM entries `SHELL` `$D91E`, `SHABORT` `$D921` and `SHWARM` `$D924` stay at their addresses and jump into the resident shell's own table at `$BB00`.
- ADR, memory map, hardware design, deck, and `docs/os.md` updated.

## Capabilities

### New Capabilities

### Modified Capabilities
- `os-shell`: the shell is a program the machine loads at boot; the monitor is the fallback.
- `firmware-rom`: the ROM holds the syscall table, loader and boot stub, not the shell.
- `mini-c`: overlay segments are at most 16 KB.
- `overlay-images`: the loader's segment limit is 16 KB and the shell region is refused.

## Impact

`rom/shell.asm` (split), new `examples/bin/sh.asm`, `rom/firmware.go`, `internal/osfs`, `internal/monitor`, test helpers that mount a root, `features/`, `examples/lib/mcc/crt.asm`, `internal/assemble` (`OverlayBase`), `lib/go65/go65.cfg`, `tools/cc65/go65/go65.cfg`, docs and deck. **BREAKING:** a root with no `/bin/sh` boots to the monitor; programs may not use `$BB00`–`$CFFF`'s lower part; mcc segments are 16 KB.
