# Proposal backlog

Queued requests for `/openspec-propose`. None of these has been planned or built. Start one by running `/openspec-propose` with its request, then remove it from this list when its change is created.

## Priority

What unblocks other items or is itself unblocked comes first, then the least complex. The sizes are estimates, made before any planning. Update this table when an item is added or removed.

| Order | Item | Size | Why here |
|---|---|---|---|
| 1 | item 2, serial or network port | Large | Ready: the ROM has 829 bytes free (ADR 0153); low priority, may be deferred |
| 2 | item 3, prebuilt ROM images | Medium | Last: it freezes the ROM layout, so everything that changes the ROM comes before it |

## Items

2. **Serial or network port.** A second transport for stdin and stdout; low priority, may be deferred. PR 12 (D6).
3. **Prebuilt ROM images.** Embed assembled kernal, monitor, shell and monext images, built by `asm`, instead of assembling at start. Last: it freezes the ROM layout. PR 13 (row 14).
