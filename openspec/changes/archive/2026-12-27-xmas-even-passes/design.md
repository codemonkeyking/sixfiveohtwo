# Design

Measured over 3,600 passes from the 4,200th on, by kind of pass (its place in a round of 12):

| | Before | After |
|---|---|---|
| Passes that turn the sky | 18,000 cycles | 13,000 to 14,400 |
| Passes that move the train | 10,300 and 12,800 | 14,900 and 12,900 |
| Passes that move the smoke | 15,200 | 15,100 |
| Passes over a tick | 1,263 | 1,036 |
| Ticks lost | 45 | 36 |

Tried and dropped, because each was slower: static variables in place of locals, a test that a star stays in its pixel before the call, and stars that wait for a pass without a new note. What is left over a tick is mostly a new note in one or more parts, 5,000 to 12,000 cycles.
