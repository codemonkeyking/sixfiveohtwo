# Design

- The generator makes a tree and works out its value as it goes, so it can leave out what C does not define: a divisor of 0, and a shift by the width or more. Overflow of signed types wraps, as on the machine.
- The values are held as `i64` and cut to the type after each step, with the 16-bit `int` rules of C89.
- The seed is fixed, so a failure repeats. A failure prints the expression, the value and what came out. `RANDOM_SEED` in the environment looks further.
- Each program has a machine of its own, and the programs run on several threads, to keep the test to seconds.
