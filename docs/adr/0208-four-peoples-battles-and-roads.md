# 208. Four peoples, battles to watch, and roads in `ages`

Date: 2027-01-01

## Status

Accepted

## Context

A person played more than 50 turns of `ages` ([ADR 0207](0207-a-game-of-cities-and-discoveries.md)). They hardly met the other people, did not find the fighting exciting, and missed roads. In 12 games of the machine the first rival came in sight in turns 52 to 85. 538 bytes of main memory were free, and the slowest keys took nearly all of their tenth of a second. After the first half of this step they played nearly 60 turns more: battles are good, the rivals are quite prolific, and units should get their health back.

## Decision

- **Three rivals and barbarians**, on places 16 sectors apart instead of 20. A people has at most 12 cities and 24 units, instead of 16 and 32, as three rivals with the old limits would take about 15 million cycles in a turn. Barbarians have no mind of their own: some stand guard inland, and others land from turn 20 on and plunder.
- **One function gives the strength of both sides**, with kind, ground, walls, support and experience, for the battle, for the word about the chances and for the machine, so that they cannot differ. An attack of the person is shown round by round. Those of the machine are told in the news and cost no time.
- **Moves are counted in thirds**, so that a step on a road costs one. Roads are a plane of bits in main memory, as the byte of a sector has no room, and fields and mines are the last free bit of that byte.
- **Orders that last**: work of settlers, rest, and going far. Who goes far walks straight ahead when that leads there, else searches the land that the person knows, and follows roads when they lead all the way. Weighing roads against steps would need a longer search and more memory.
- **Rest is an order.** Units that stayed always got health back, but the game did not say so, and the person did not notice. Now the panel says it, and a city gives twice as much.
- **Names are in a file** and then in bank 3, as the sentences were before. Rules that only segments call are in segments. The map, the choice of land, and the search for neighbors, roads and ways are in assembly.
- **`<sixpage.h>`**, a header with the twelve functions of `six.h` that the game uses. `mcc` takes 254 functions in a program, declared ones included, and `six.h` declares 55. The code behind it is made from the same source, as for `<sixsys.h>`. Raising the limit would need more than a byte for the number of a function.

## Consequences

- 1,480 bytes are free below `$7800`. The next step has to make room first.
- The end of a turn with four full peoples, eight barbarians and roads everywhere takes 8.4 million cycles of the 10.23 that the spec allows. Before the search for neighbors and roads went to assembly it was 12.2. 24 units that are sent far add 1.6 million.
- The slowest cursor key takes 75,374 cycles and the slowest step of a unit 92,845, of 102,300, with a road in every sector. In the first version it was 95,380 and 101,334 without roads.
- A new game begins after 12.6 million cycles, 12 seconds.
- In 16 of 20 games of the machine the peoples have met and fought by turn 30, which is exactly what the spec asks for. A change of the rules can bring it below that.
- The rivals make 49 to 62 sectors of road and 20 to 36 of fields and mines by turn 100, in four games. At first they made hardly any, as soldiers took all 24 places; now two stay free for settlers.
- Most rivals have all 12 cities and 24 units by about turn 60. Whole games were not counted in this step, so how fast rivals grow, and whether support and veterans help who is ahead too much, is open. The change `discoveries-game-boats-and-trade` does that, with boats, gold and trade.
- Games saved by the first version are refused.
