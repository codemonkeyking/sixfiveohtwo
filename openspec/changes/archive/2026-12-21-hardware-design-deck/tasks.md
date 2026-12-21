# Tasks

## 1. Read the current design

- [x] 1.1 Read `docs/memory-map.md`, ADRs 0064, 0067, 0099 and the `aux-banks`, `memory-manager` and `firmware-rom` specs; list every decoded range and soft switch.

## 2. Hardware doc

- [x] 2.1 Write `docs/hardware.md`: address decoding (RAM, I/O page, ROM) with a Mermaid diagram.
- [x] 2.2 Add the `BANKSEL`/RAMRD/RAMWRT window logic and bank RAM selection with a diagram.
- [x] 2.3 Add the memory manager as a bus-master engine, noting where zero-cycle behavior differs from hardware.
- [x] 2.4 Add video RAM for banks 1–3, the display read path and alpha blend.
- [x] 2.5 Add the chip list and rough parts count.
- [x] 2.6 List findings: ranges that should move, with the effect on backlog items (prebuilt ROM images, `/dev` and I/O-page devices).

## 3. Deck and records

- [x] 3.1 Add slides under `docs/deck/slides/` and a `deck.json` section and order; use `deck.css` classes and US spelling.
- [x] 3.2 Update `glance` (ADR count) and `next`; link `docs/hardware.md` from `docs/memory-map.md`.
- [x] 3.3 Write the next ADR (Date, Status, Context, Decision, Consequences); update `docs/adr/README.md` and the `AGENTS.md` record list.
- [x] 3.4 Republish the deck artifact (slug `93255b8f-9a4f-44eb-a92a-46e8f1d3c6ed`) with only the changed files.

## 4. Check

- [x] 4.1 Run `make lint` and `make test`; confirm no Go or ROM files changed.
