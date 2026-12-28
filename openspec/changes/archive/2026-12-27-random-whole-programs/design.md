# Design

Each program is a tree, which is written as C and also run in Rust. The rules that keep its result defined are in the generator:

- An expression has no effect. It calls only functions that write nothing but their own locals; other calls stand alone, in an assignment to a local.
- An index and a count are masked, and a divisor is `| 1`. Integers wrap, as they do in `mcc`.
- Loops count with a variable that nothing else writes. A program that takes over 4,000 steps is dropped for the next one.

24 programs take about as long as the 40 programs of the expressions. `RANDOM_SEED=n` looks further, as before. To see that the test finds something, four routines of `crt.asm` were broken by hand, one at a time; each made it fail.
